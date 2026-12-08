import { createHash } from "node:crypto";
import { configurationPin, declaredLicense, reportedFamily, weightPin } from "./evidence.mjs";
import { isAdapterPath, isRepository, isRevision } from "./hub.mjs";

const providers = new Set(["ace-step", "audiocraft", "diffrhythm2", "heartmula", "stable-audio-3"]);
const configName = "adapter_config.json";
const weightsName = "adapter_model.safetensors";
const maxRepositories = 24;
const maxHitsPerBase = 4;
const maxVariantsPerRepository = 6;
const maxConfigBytes = 64 * 1024;

const sha = (bytes) => createHash("sha256").update(bytes).digest("hex");

function discoveryBases(catalog, families) {
  const selected = [...families.values()];
  const bases = [
    ...selected.map(family => family.base_repository),
    ...selected.flatMap(family => family.base_repository_aliases),
  ];
  // Include reviewed legacy names such as the ACE-Step Turbo checkpoint alias.
  for (const { compatibility, format } of catalog.entries) {
    if (format === "peft_lora" && families.has(compatibility.family)) {
      bases.push(compatibility.declared_base_repository);
    }
  }
  const unique = new Map(bases.filter(isRepository).map((base) => [base.toLowerCase(), base]));
  return [...unique.values()];
}

async function locateRepositories(catalog, families, hub, warnings) {
  const known = new Map(catalog.entries.map(({ source }) => [source.repository.toLowerCase(), source.repository]));
  const discovered = new Map();
  const resultsByBase = await Promise.all(discoveryBases(catalog, families).map(async base => {
    try {
      return await hub.listAdapters(base, maxHitsPerBase);
    } catch (error) {
      warnings.push({ repository: base, check: "discover-tag", message: error.message });
      return [];
    }
  }));
  // Give each base a chance before adding another result from the same search.
  for (let rank = 0; rank < maxHitsPerBase && discovered.size < maxRepositories; rank++) {
    for (const hits of resultsByBase) {
      const id = hits[rank]?.id;
      if (!isRepository(id)) continue;
      const normalized = id.toLowerCase();
      if (!known.has(normalized) && !discovered.has(normalized)) discovered.set(normalized, id);
      if (discovered.size === maxRepositories) break;
    }
  }
  return [...known.values(), ...discovered.values()];
}

function inspectableVariants(siblings, knownDirectories) {
  const files = new Map(siblings.map((file) => [file.rfilename, file]));
  const variants = [];
  for (const [path, sibling] of files) {
    if (!isAdapterPath(path)) continue;
    const parts = path.split("/");
    if (parts.pop() !== weightsName || parts.some((part) => part.length > 100 || part.includes("="))) continue;
    const directory = parts.join("/");
    if (knownDirectories.has(directory)) continue;
    const config = files.get(directory ? `${directory}/${configName}` : configName);
    if (!config || !Number.isSafeInteger(config.size) || config.size < 1 || config.size > maxConfigBytes) continue;
    const weights = weightPin(sibling);
    if (weights) variants.push({ directory, weightsPath: path, weights, config });
  }
  return variants.sort((left, right) => left.directory.localeCompare(right.directory)).slice(0, maxVariantsPerRepository);
}

function isPlainPeft(config) {
  return config?.peft_type === "LORA"
    && Number.isInteger(config.r) && config.r >= 1 && config.r <= 1024
    && Number.isInteger(config.lora_alpha) && config.lora_alpha >= 1 && config.lora_alpha <= 4096
    && (config.bias === undefined || config.bias === "none")
    && ["use_dora", "use_rslora", "fan_in_fan_out", "lora_bias", "use_qalora"].every((flag) => (
      config[flag] === undefined || config[flag] === false
    ))
    && ["alpha_pattern", "rank_pattern"].every((key) => (
      config[key] === undefined
      || (config[key] && !Array.isArray(config[key]) && typeof config[key] === "object" && !Object.keys(config[key]).length)
    ));
}

function compatibleFamily(catalog, families, config) {
  if (!isPlainPeft(config) || typeof config.base_model_name_or_path !== "string") return null;
  const family = families.get(reportedFamily(catalog, config.base_model_name_or_path));
  if (!family) return null;
  const baseRevision = config.revision;
  if (baseRevision != null && (!isRevision(baseRevision)
    || (family.app_base_revision && baseRevision !== family.app_base_revision))) return null;
  if (family.provider === "diffrhythm2" && (
    config.auto_mapping?.parent_library !== "diffrhythm2.backbones.dit" || config.auto_mapping?.base_model_class !== "DiT"
  )) return null;
  return family;
}

async function discoverRepository(catalog, families, hub, repository, candidates, warnings) {
  const info = await hub.modelInfo(repository);
  const { sha: revision, siblings, gated, disabled, private: privateRepository } = info;
  if (privateRepository || disabled || gated) return;
  const sourceRepository = isRepository(info.id) && info.id.toLowerCase() === repository.toLowerCase()
    ? info.id : repository;
  const knownDirectories = new Set(catalog.entries.filter(({ source }) => (
    repository.toLowerCase() === source.repository.toLowerCase() && (!source.weights || source.weights === weightsName)
  )).map(({ source }) => source.directory));
  for (const { directory, weightsPath, weights, config } of inspectableVariants(siblings, knownDirectories)) {
    try {
      const raw = await hub.configuration(sourceRepository, revision, config.rfilename);
      const configPin = configurationPin(raw);
      if (configPin.sizeBytes !== config.size || (config.lfs && (config.size !== config.lfs.size || configPin.sha256 !== config.lfs.sha256))) {
        throw new Error("configuration bytes differ from Hub metadata");
      }
      const parsed = JSON.parse(raw.toString("utf8"));
      const family = compatibleFamily(catalog, families, parsed);
      if (!family) continue;
      candidates.push({
        id: sha(`${sourceRepository}\n${revision}\n${directory}`),
        repository: sourceRepository,
        revision,
        directory,
        family: family.id,
        base_revision: parsed.revision ?? null,
        license: declaredLicense(info),
        download_bytes: config.size + weights.sizeBytes,
        files: [
          { path: config.rfilename, size_bytes: config.size, sha256: configPin.sha256, role: "peft_config" },
          { path: weightsPath, size_bytes: weights.sizeBytes, sha256: weights.sha256, role: "weights" },
        ],
      });
    } catch (error) {
      warnings.push({ repository, check: config.rfilename, message: error.message });
    }
  }
}

/** Find PEFT variants using adapter tags for discovery and pinned configuration for family checks. */
export async function discoverCandidates(catalog, hub) {
  const candidates = [];
  const warnings = [];
  const families = new Map(catalog.model_families.filter(({ provider }) => providers.has(provider)).map((family) => [family.id, family]));
  const repositories = await locateRepositories(catalog, families, hub, warnings);
  for (let offset = 0; offset < repositories.length; offset += 6) {
    await Promise.all(repositories.slice(offset, offset + 6).map(async repository => {
      try {
        await discoverRepository(catalog, families, hub, repository, candidates, warnings);
      } catch (error) {
        warnings.push({ repository, check: "discover-repository", message: error.message });
      }
    }));
  }
  const sourceKey = (candidate) => `${candidate.repository}/${candidate.directory}`;
  candidates.sort((left, right) => sourceKey(left).localeCompare(sourceKey(right)));
  warnings.sort((left, right) => left.repository.localeCompare(right.repository) || left.check.localeCompare(right.check));
  return { candidates, warnings };
}
