import { readFile, readdir } from "node:fs/promises";
import path from "node:path";

const notice = /^(licen[sc]e|copying|notice)/i;
const gpl = /gpl/i;

/** Packages linked into the program, without build scripts and test helpers. */
export function linkedPackages({ packages, resolve }) {
  const nodes = new Map(resolve.nodes.map(node => [node.id, node]));
  const linked = new Set([resolve.root]);
  for (const id of linked) {
    for (const { pkg, dep_kinds } of nodes.get(id).deps) {
      if (dep_kinds.some(({ kind }) => kind === null)) linked.add(pkg);
    }
  }
  return packages.filter(({ id }) => linked.has(id));
}

/** License texts of one source folder. Where a choice is offered, the GPL is not the one taken. */
async function texts(folder) {
  const names = (await readdir(folder)).filter(name => notice.test(name) && !gpl.test(name)).sort();
  return Promise.all(names.map(name => readFile(path.join(folder, name), "utf8")));
}

/** One document with the notices of every Rust package and every C++ source folder. */
export async function collectNotices(metadata, sources) {
  const packages = linkedPackages(metadata).map(({ name, version, license, repository, manifest_path }) =>
    ({ title: `${name} ${version} (${license})`, link: repository, folder: path.dirname(manifest_path) }));
  const native = sources.map(folder => ({ title: path.basename(folder).replace(/-(src|source)$/, ""), folder }));
  const sections = await Promise.all([...packages, ...native].map(async ({ title, link, folder }) =>
    [title, link, ...await texts(folder)].filter(Boolean).join("\n\n")));
  return sections.join(`\n\n${"=".repeat(80)}\n\n`) + "\n";
}
