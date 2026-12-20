import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import type { APIRoute } from "astro";

const pictures = path.resolve("../../static/themes/cybertek");

/** Publishes the pictures of the CyberTek scenes where the renderer of the app looks for them. */
export async function getStaticPaths() {
  return (await readdir(pictures)).map(file => ({ params: { picture: path.parse(file).name } }));
}

export const GET: APIRoute = async ({ params }) =>
  new Response(new Uint8Array(await readFile(path.join(pictures, `${params.picture}.webp`))), { headers: { "Content-Type": "image/webp" } });
