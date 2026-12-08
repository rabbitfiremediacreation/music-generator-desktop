import { configurationPin, declaredLicense, reportedFamily, weightPin } from "./evidence.mjs";

const unavailable = error => error.status === 404 || error.status === 410;
const fileMatches = (expected, observed) => expected.sizeBytes === observed.sizeBytes && expected.sha256 === observed.sha256;
const catalogPin = file => ({ sizeBytes: file.size_bytes, sha256: file.sha256 });

async function inspectModel(hub, repository, revision, changes, errors) {
  try {
    const model = await hub.modelInfo(repository, revision);
    if (revision && model.sha !== revision) {
      changes.push({ kind: "pinned_revision_mismatch", expected: revision, observed: model.sha });
      return null;
    }
    return model;
  } catch (error) {
    if (unavailable(error)) {
      changes.push({ kind: revision ? "pinned_source_unavailable" : "head_source_unavailable", revision, observed: error.status });
    } else {
      errors.push({ repository, revision, message: error.message });
    }
    return null;
  }
}

async function inspectFile(hub, repository, model, file) {
  const sibling = model.siblings.find(remote => remote?.rfilename === file.path);
  if (!sibling) return null;
  if (file.role === "weights") {
    const pin = weightPin(sibling);
    if (!pin) throw new Error("Missing or inconsistent LFS file metadata");
    return { pin };
  }

  const bytes = await hub.configuration(repository, model.sha, file.path);
  const pin = configurationPin(bytes);
  let config;
  if (Number.isSafeInteger(sibling.size) && sibling.size !== pin.sizeBytes) {
    throw new Error("Configuration bytes disagree with repository metadata");
  }
  try {
    config = JSON.parse(bytes);
    if (!config || typeof config !== "object" || Array.isArray(config)) throw new Error();
  } catch {
    return { pin, diagnostic: "Invalid adapter configuration JSON" };
  }
  return { pin, config };
}

function configPath(entry) {
  const file = entry.compatibility.provider === "stable-audio-3" && entry.source.weights ? "config.json" : "adapter_config.json";
  return [entry.source.directory, file].filter(Boolean).join("/");
}

async function inspectFiles(hub, entry, model, scope, changes, errors) {
  const repository = entry.source.repository;
  const additionalConfig = configPath(entry);
  const files = entry.files.some(file => file.path === additionalConfig)
    ? entry.files : [...entry.files, { path: additionalConfig }];
  let configuration;
  for (const file of files) {
    const common = { revision: model.sha, path: file.path };
    const diagnose = message => errors.push({ repository, entryId: entry.entry_id, ...common, message });
    let observation;
    try {
      observation = await inspectFile(hub, repository, model, file);
    } catch (error) {
      if (!unavailable(error)) {
        diagnose(error.message);
        continue;
      }
    }
    if (!file.role) {
      if (observation) {
        changes.push({ kind: "configuration_added", ...common, expected: null, observed: observation.pin });
      }
    } else {
      const expected = catalogPin(file);
      if (!observation || !fileMatches(expected, observation.pin)) {
        const kind = observation ? (scope === "head" ? "head_file_changed" : "pinned_file_mismatch")
          : (scope === "head" ? "head_file_missing" : "pinned_file_missing");
        changes.push({ kind, ...common, expected, observed: observation?.pin ?? null });
      }
    }
    if (observation?.diagnostic) diagnose(observation.diagnostic);
    if (observation?.config) configuration = observation.config;
  }
  return configuration;
}

function inspectDeclarations(catalog, entry, model, config, changes) {
  const compare = (kind, expected, observed) => {
    if (JSON.stringify(expected) !== JSON.stringify(observed)) changes.push({ kind, revision: model.sha, expected, observed });
  };
  compare("license_changed", entry.license.declared_identifier?.toLowerCase() ?? null, declaredLicense(model));
  const { family, training_base_revision: expectedRevision } = entry.compatibility;
  // A model card can describe several variants. Prefer the declaration at the exact adapter path.
  const reported = config?.base_model_name_or_path ?? config?.base_model
    ?? (!entry.files.some(file => file.role !== "weights") ? model.cardData?.base_model : null);
  const bases = (Array.isArray(reported) ? reported : [reported]).filter(value => typeof value === "string" && value.length <= 300);
  if (bases.length && reportedFamily(catalog, bases) !== family) {
    compare("base_family_changed", family, bases.length === 1 ? bases[0] : bases.slice(0, 10));
  }
  if (config) {
    const revision = config.revision ?? config.base_model_revision;
    compare("base_revision_changed", expectedRevision, typeof revision === "string" && revision.length <= 128 ? revision : null);
  }

  if (entry.access === "public_ungated" && (model.private || model.disabled || model.gated)) {
    const observed = model.private ? "private" : model.disabled ? "disabled" : "gated";
    compare("access_changed", entry.access, observed);
  }
}

async function auditEntry(catalog, hub, entry) {
  const { repository, revision } = entry.source;
  const changes = [];
  const errors = [];
  const pinned = await inspectModel(hub, repository, revision, changes, errors);
  const head = await inspectModel(hub, repository, undefined, changes, errors);
  const pinnedConfig = pinned ? await inspectFiles(hub, entry, pinned, "pinned", changes, errors) : null;
  if (pinned && pinned.sha !== head?.sha) inspectDeclarations(catalog, entry, pinned, pinnedConfig, changes);
  if (head) {
    const config = head.sha === pinned?.sha ? pinnedConfig : await inspectFiles(hub, entry, head, "head", changes, errors);
    inspectDeclarations(catalog, entry, head, config, changes);
  }
  const review = changes.length ? {
    entryId: entry.entry_id, repository, pinnedRevision: revision, observedRevision: head?.sha ?? null,
    status: entry.recommendation.status, family: entry.compatibility.family, changes,
  } : null;
  return { review, errors };
}

/** Compare the saved pins and the current published adapter files independently. */
export async function auditEntries(catalog, hub) {
  const results = await Promise.all(catalog.entries.map(entry => auditEntry(catalog, hub, entry)));
  const reviews = results.flatMap(({ review }) => review ? [review] : []);
  const errors = new Map(results.flatMap(result => result.errors.map(error => [JSON.stringify(error), error])));
  const completeEntries = results.filter(result => result.errors.length === 0).length;
  return { reviews, errors: [...errors.values()], completeEntries };
}
