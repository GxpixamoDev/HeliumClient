import { copyFile, mkdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { paths } from "./assets.mjs";

const site = dirname(fileURLToPath(import.meta.url));
const output = resolve(process.argv[2] || join(site, "dist"));
await mkdir(output, { recursive: true });
for (const [route, file] of paths) {
  const name = route === "/" ? "index.html" : route.slice(1);
  await copyFile(join(site, "public", file), join(output, name));
}
