import { randomUUID } from "node:crypto";
import { mkdir, readFile, rename, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";

const home = process.env.HORIZON_LAUNCHER_HOME;
const file = join(home, "helium-radio.json");

function station(input) {
  const name = String(input?.name ?? "").trim();
  if (!name || name.length > 64 || /[\u0000-\u001f]/u.test(name))
    throw Error("Enter a station name of up to 64 characters.");
  const url = new URL(input.url);
  const local = ["127.0.0.1", "localhost"].includes(url.hostname);
  if (
    (url.protocol !== "https:" && !(local && url.protocol === "http:")) ||
    url.username ||
    url.password ||
    url.href.length > 2048
  )
    throw Error("Enter an HTTPS audio stream URL or a local station.");
  return { name, url: url.href };
}

export async function stations() {
  try {
    const list = JSON.parse(await readFile(file, "utf8"));
    if (!Array.isArray(list) || list.length > 24)
      throw Error("Invalid radio station list.");
    return list.map(station);
  } catch (err) {
    if (err.code === "ENOENT") return [];
    throw err;
  }
}

let pending = Promise.resolve();
export function editStation(input, remove) {
  const run = pending.then(async () => {
    const value = station(input);
    const next = (await stations()).filter((s) => s.url !== value.url);
    if (!remove) next.push(value);
    if (next.length > 24)
      throw Error("Remove a station before adding another.");
    await mkdir(home, { recursive: true, mode: 0o700 });
    const tmp = file + "." + randomUUID();
    try {
      await writeFile(tmp, JSON.stringify(next), { flag: "wx", mode: 0o600 });
      await rename(tmp, file);
    } finally {
      await rm(tmp, { force: true });
    }
    return next;
  });
  pending = run.catch(() => {});
  return run;
}
