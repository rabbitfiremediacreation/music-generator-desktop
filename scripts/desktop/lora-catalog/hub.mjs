const hubOrigin = "https://huggingface.co";
const maxMetadata = 4 * 1024 ** 2;
const maxConfig = 64 * 1024;

export function isRepository(value) {
  if (typeof value !== "string") return false;
  const parts = value.split("/");
  return parts.length === 2 && parts.every(part => /^[\w.-]{1,100}$/.test(part) && part !== "." && part !== "..");
}

export function isRevision(value) {
  return typeof value === "string" && /^[a-f0-9]{40}$/.test(value);
}

export function isAdapterPath(value) {
  return typeof value === "string" && value.length <= 500
    && value.split("/").every(part => /^[\w.=-]{1,150}$/.test(part) && part !== "." && part !== "..");
}

function validateRepository(repository) {
  if (!isRepository(repository)) throw new Error("Invalid Hugging Face repository");
}

function allowedUrl(url) {
  const host = url.hostname;
  return url.protocol === "https:" && !url.port && !url.username && !url.password
    && (host === "huggingface.co" || host === "cas-bridge.xethub.hf.co" || host.endsWith(".cdn.hf.co")
      || (host.startsWith("cdn-lfs") && (host.endsWith(".huggingface.co") || host.endsWith(".hf.co"))));
}

async function boundedBody(response, limit) {
  if (Number(response.headers.get("content-length")) > limit) {
    await response.body?.cancel();
    throw new Error("Hugging Face response exceeds size limit");
  }
  const chunks = [];
  let bytes = 0;
  for await (const chunk of response.body ?? []) {
    bytes += chunk.byteLength;
    if (bytes > limit) throw new Error("Hugging Face response exceeds size limit");
    chunks.push(chunk);
  }
  return Buffer.concat(chunks, bytes);
}

async function request(fetcher, endpoint, limit) {
  let url = new URL(endpoint, hubOrigin);
  const signal = AbortSignal.timeout(15_000);
  for (let redirects = 0; redirects < 5; redirects++) {
    if (!allowedUrl(url)) throw new Error("Unapproved Hugging Face redirect");
    const response = await fetcher(url, { redirect: "manual", signal });
    if (response.ok) return boundedBody(response, limit);
    await response.body?.cancel();
    const location = response.headers.get("location");
    if ([301, 302, 303, 307, 308].includes(response.status) && location) {
      url = new URL(location, url);
      continue;
    }
    throw Object.assign(new Error(`Hugging Face returned HTTP ${response.status}`), { status: response.status });
  }
  throw new Error("Too many Hugging Face redirects");
}

export function createHub(fetcher = fetch) {
  const cache = new Map();

  function read(endpoint, limit) {
    if (!cache.has(endpoint)) cache.set(endpoint, request(fetcher, endpoint, limit));
    return cache.get(endpoint);
  }

  return {
    async modelInfo(repository, revision) {
      validateRepository(repository);
      if (revision !== undefined && !isRevision(revision)) throw new Error("Invalid Hugging Face revision");
      const path = `/api/models/${repository}${revision ? `/revision/${revision}` : ""}?blobs=true`;
      const model = JSON.parse(await read(path, maxMetadata));
      if (!isRevision(model?.sha) || !Array.isArray(model.siblings)) throw new Error("Invalid Hugging Face repository metadata");
      return model;
    },
    async configuration(repository, revision, path) {
      validateRepository(repository);
      if (!isRevision(revision) || !isAdapterPath(path) || !path.endsWith(".json")) {
        throw new Error("Invalid Hugging Face configuration path or revision");
      }
      const file = path.split("/").map(encodeURIComponent).join("/");
      return read(`/${repository}/resolve/${revision}/${file}`, maxConfig);
    },
    async listAdapters(baseRepository, limit) {
      validateRepository(baseRepository);
      if (!Number.isInteger(limit) || limit < 1 || limit > 30) throw new Error("Invalid Hugging Face search limit");
      const query = new URLSearchParams({
        filter: `base_model:adapter:${baseRepository}`,
        limit: String(limit),
        sort: "lastModified",
        direction: "-1",
      });
      const models = JSON.parse(await read(`/api/models?${query}`, maxMetadata));
      if (!Array.isArray(models)) throw new Error("Invalid Hugging Face search response");
      return models.slice(0, limit);
    },
  };
}
