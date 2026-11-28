import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { createReadStream } from "node:fs";
import { cp, mkdir, mkdtemp, readFile, rm, symlink, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { build } from "vite";

const repo = fileURLToPath(new URL("../..", import.meta.url));
const browser = process.env.STEM_BENCH_BROWSER ?? "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge";
const revisions = process.argv.slice(2);
if (!revisions.length) throw new Error("Pass one or more Git revisions, or 'worktree', to benchmark.");
const runs = Number(process.env.STEM_BENCH_RUNS ?? 3);
const work = await mkdtemp(join(tmpdir(), "stem-benchmark-"));

try {
  const harness = await readFile(new URL("./stem-transport-page.tsx", import.meta.url));
  for (const [index, revision] of revisions.entries()) {
    const root = join(work, String(index));
    if (revision === "worktree") {
      await cp(join(repo, "frontend"), join(root, "frontend"), { recursive: true });
    } else {
      await writeFile(join(work, "source.tar"), execFileSync("git", ["archive", revision, "frontend"], { cwd: repo, maxBuffer: 64 * 1024 * 1024 }));
      await mkdir(root);
      execFileSync("tar", ["-xf", join(work, "source.tar"), "-C", root]);
    }
    await symlink(join(repo, "node_modules"), join(root, "node_modules"), "dir");
    await cp(join(repo, "tsconfig.json"), join(root, "tsconfig.json"));
    await writeFile(join(root, "frontend/benchmark.html"), '<!doctype html><div id="root"></div><script type="module" src="/benchmark.tsx"></script>');
    await writeFile(join(root, "frontend/benchmark.tsx"), harness);
    await build({ configFile: false, root: join(root, "frontend"), publicDir: false, logLevel: "error",
      build: { rollupOptions: { input: join(root, "frontend/benchmark.html") }, target: "es2022" } });

    const server = createServer((request, response) => serve(join(root, "frontend/dist"), request, response));
    server.listen(0, "127.0.0.1");
    await once(server, "listening");
    try {
      for (let run = 0; run < runs; run++) {
        const result = await measure(server.address().port, join(root, "profile-" + run));
        console.log(JSON.stringify({ revision, run: run + 1, ...result }));
      }
    } finally {
      server.close();
    }
  }
} finally {
  await rm(work, { recursive: true, force: true });
}

function serve(root, request, response) {
  const path = new URL(request.url, "http://127.0.0.1").pathname;
  if (path === "/fixture.wav") {
    serveWave(response).catch(cause => response.destroy(cause));
  } else if (path === "/benchmark.html" || /^\/assets\/[\w.-]+\.js$/.test(path)) {
    response.setHeader("Content-Security-Policy", "default-src 'self'; script-src 'self'; connect-src 'self'");
    response.setHeader("Content-Type", path.endsWith(".js") ? "text/javascript" : "text/html");
    createReadStream(join(root, path)).on("error", cause => response.destroy(cause)).pipe(response);
  } else {
    response.writeHead(404).end();
  }
}

// Stream exactly 300 seconds of stereo float32 PCM, reusing one second of synthetic samples.
async function serveWave(response) {
  const rate = 44100;
  const second = Buffer.alloc(rate * 8);
  for (let frame = 0; frame < rate; frame++) {
    const sample = .05 * Math.sin(2 * Math.PI * 440 * frame / rate);
    second.writeFloatLE(sample, frame * 8);
    second.writeFloatLE(-sample, frame * 8 + 4);
  }
  const bytes = 300 * second.length;
  const header = Buffer.alloc(44);
  header.write("RIFF"); header.writeUInt32LE(bytes + 36, 4); header.write("WAVEfmt ", 8);
  header.writeUInt32LE(16, 16); header.writeUInt16LE(3, 20); header.writeUInt16LE(2, 22);
  header.writeUInt32LE(rate, 24); header.writeUInt32LE(rate * 8, 28);
  header.writeUInt16LE(8, 32); header.writeUInt16LE(32, 34);
  header.write("data", 36); header.writeUInt32LE(bytes, 40);
  response.writeHead(200, { "Content-Type": "audio/wav", "Content-Length": bytes + 44, "Cache-Control": "no-store" });
  response.write(header);
  for (let i = 0; i < 300; i++) {
    if (!response.write(second)) await once(response, "drain");
  }
  response.end();
}

async function measure(port, profile) {
  const process = spawn(browser, ["--headless", "--disable-gpu", "--no-first-run", "--disable-background-networking",
    "--autoplay-policy=no-user-gesture-required", "--remote-debugging-port=0", "--user-data-dir=" + profile,
    "http://127.0.0.1:" + port + "/benchmark.html"], { stdio: "ignore" });
  const exited = once(process, "exit").catch(() => undefined);
  let page, browserClient;
  try {
    const debugPort = (await until(() => readFile(join(profile, "DevToolsActivePort"), "utf8"))).split("\n")[0];
    const endpoint = "http://127.0.0.1:" + debugPort;
    const version = await (await fetch(endpoint + "/json/version")).json();
    browserClient = await connect(version.webSocketDebuggerUrl);
    const targets = await (await fetch(endpoint + "/json/list")).json();
    page = await connect(targets.find(target => target.type === "page").webSocketDebuggerUrl);
    const evaluate = async expression => {
      const result = await page.call("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
      if (result.exceptionDetails) throw new Error(result.exceptionDetails.exception?.description ?? result.exceptionDetails.text);
      return result.result.value;
    };
    await until(async () => await evaluate("Boolean(window.stemBenchmark)"));
    const { processInfo } = await browserClient.call("SystemInfo.getProcessInfo");
    const renderers = processInfo.filter(({ type }) => type === "renderer").map(({ id }) => id);
    if (!renderers.length) throw new Error("No Chromium renderer processes found.");
    const rssMiB = () => execFileSync("ps", ["-o", "rss=", "-p", renderers.join(",")], { encoding: "utf8" })
      .trim().split(/\s+/).reduce((sum, kb) => sum + Number(kb) / 1024, 0);
    const idleMiB = rssMiB();
    const stages = {};
    for (const stage of ["open", "replace", "remove"]) {
      const startMiB = rssMiB();
      let peakMiB = startMiB;
      const sample = setInterval(() => { peakMiB = Math.max(peakMiB, rssMiB()); }, 40);
      try {
        const timing = await evaluate("window.stemBenchmark." + stage + "()");
        const readyMiB = rssMiB();
        stages[stage] = { ...timing, startMiB, readyMiB, peakMiB: Math.max(peakMiB, readyMiB) };
      } finally {
        clearInterval(sample);
      }
    }
    return { browser: version.Browser, idleMiB, ...stages, lifecycle: await evaluate("window.stemBenchmark.lifecycle()") };
  } finally {
    page?.close();
    browserClient?.close();
    process.kill();
    await exited;
  }
}

async function until(read) {
  for (let attempt = 0; attempt < 100; attempt++) {
    const value = await read().catch(() => undefined);
    if (value) return value;
    await delay(50);
  }
  throw new Error("The benchmark page did not start.");
}

async function connect(url) {
  const socket = new WebSocket(url);
  await once(socket, "open");
  let nextId = 0;
  return {
    close: () => socket.close(),
    call(method, params) {
      const id = ++nextId;
      return new Promise((resolve, reject) => {
        const timeout = setTimeout(() => {
          socket.removeEventListener("message", receive);
          reject(new Error(method + " timed out"));
        }, 20_000);
        function receive(event) {
          const message = JSON.parse(event.data);
          if (message.id !== id) return;
          clearTimeout(timeout);
          socket.removeEventListener("message", receive);
          if (message.error) reject(new Error(message.error.message));
          else resolve(message.result);
        }
        socket.addEventListener("message", receive);
        socket.send(JSON.stringify({ id, method, params }));
      });
    },
  };
}
