import { createHash } from "node:crypto";

const officialHub = "https://huggingface.co/";
const maxWeights = 4 * 1024 ** 3;

function familyForName(catalog, declaration) {
  const name = declaration.startsWith(officialHub) ? declaration.slice(officialHub.length) : declaration;
  const families = catalog.model_families.filter(({ base_repository, base_repository_aliases, base_subdirectory }) =>
    [base_repository, ...base_repository_aliases].some(repository =>
      repository && name === [repository, base_subdirectory].filter(Boolean).join("/")));
  if (families.length) return families.length === 1 ? families[0].id : null;
  // Some reviewed configurations use a publisher's legacy name for the exact checkpoint.
  const aliases = new Set(catalog.entries.filter(entry => entry.compatibility.declared_base_repository === name)
    .map(entry => entry.compatibility.family));
  return aliases.size === 1 ? [...aliases][0] : null;
}

export function reportedFamily(catalog, declaration) {
  const names = Array.isArray(declaration) ? declaration : [declaration];
  const families = new Set(names.filter(name => typeof name === "string")
    .map(name => familyForName(catalog, name)).filter(Boolean));
  return families.size === 1 ? [...families][0] : null;
}

export function declaredLicense(model) {
  const license = model.cardData?.license;
  const tags = Array.isArray(model.tags) ? model.tags : [];
  const values = Array.isArray(license) ? license : typeof license === "string" ? [license]
    : tags.filter(tag => typeof tag === "string" && tag.startsWith("license:")).map(tag => tag.slice(8));
  const unique = [...new Set(values.filter(value => typeof value === "string" && value.length <= 128 && value.trim())
    .map(value => value.toLowerCase().trim()))].sort();
  return unique.length > 1 ? unique : unique[0] ?? null;
}

export function weightPin(file) {
  const size = file?.size;
  const hash = file?.lfs?.sha256;
  return Number.isSafeInteger(size) && size > 0 && size <= maxWeights && size === file.lfs?.size
    && typeof hash === "string" && /^[a-f0-9]{64}$/.test(hash) ? { sizeBytes: size, sha256: hash } : null;
}

export function configurationPin(bytes) {
  return { sizeBytes: bytes.length, sha256: createHash("sha256").update(bytes).digest("hex") };
}
