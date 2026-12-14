// SPDX-License-Identifier: MIT
import { mkdir, readdir, writeFile, rm, readFile } from "node:fs/promises";
import { rmSync } from "node:fs";
import { randomUUID } from "node:crypto";
import { join } from "node:path";

function alive(pid) {
  if (!Number.isSafeInteger(pid) || pid <= 0) return false;
  try {
    process.kill(pid, 0);
    return true;
  } catch (e) {
    return e.code === "EPERM";
  }
}
async function lockOwner(path) {
  try {
    return Number(await readFile(path, "utf8"));
  } catch (e) {
    if (e.code === "ENOENT") return null;
    throw e;
  }
}
export async function enter(home) {
  const dir = join(home, "desktop-sessions"),
    lock = join(dir, "uninstalling");
  await mkdir(dir, { recursive: true, mode: 0o700 });
  const file = join(dir, process.pid + "-" + randomUUID());
  await writeFile(file, "", { flag: "wx", mode: 0o600 });
  const owner = await lockOwner(lock);
  if (owner !== null && alive(owner)) {
    await rm(file, { force: true });
    throw Error("Helium is being uninstalled.");
  }
  process.once("exit", () => {
    try {
      rmSync(file, { force: true });
    } catch {}
  });
  return {
    leave: () => rm(file, { force: true }),
    async exclusive() {
      try {
        await writeFile(lock, String(process.pid), { flag: "wx", mode: 0o600 });
      } catch (e) {
        if (e.code !== "EEXIST") throw e;
        const pid = await lockOwner(lock);
        if (pid !== null && !alive(pid)) {
          await rm(lock, { force: true });
          return this.exclusive();
        }
        throw Error("Another Helium uninstall is running.");
      }
      try {
        for (const item of await readdir(dir)) {
          const match = /^(\d+)-[0-9a-f-]+$/.exec(item);
          if (
            match &&
            Number(match[1]) !== process.pid &&
            alive(Number(match[1]))
          )
            throw Error(
              "Close the other Helium windows and running games before uninstalling.",
            );
        }
      } catch (e) {
        await rm(lock, { force: true });
        throw e;
      }
      return () => rm(lock, { force: true });
    },
  };
}
