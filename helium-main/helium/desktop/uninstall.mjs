// SPDX-License-Identifier: MIT
import {
  lstat,
  readFile,
  realpath,
  readdir,
  rmdir,
  rm,
} from "node:fs/promises";
import { basename, dirname, join, resolve } from "node:path";
import { homedir, tmpdir } from "node:os";
import { execFile, spawn } from "node:child_process";
import { promisify } from "node:util";
const exec = promisify(execFile);
async function exists(path) {
  try {
    return await lstat(path);
  } catch (e) {
    if (e.code !== "ENOENT") throw e;
  }
}
async function removeChild(base, name, tree = false) {
  if (!(await exists(base))) return;
  const path = join(base, name);
  if (!(await exists(path))) return;
  // A redirected OS base is fine. Never traverse links below it.
  if (
    (await realpath(dirname(path))) !==
    resolve(await realpath(base), dirname(name))
  )
    throw Error("Redirected folder: " + dirname(path));
  await rm(path, { recursive: tree, force: true });
}
export async function eraseData({ data, config, cache, extra = [] }) {
  const roots = [
    [data, "helium-launcher"],
    [data, "helium/game"],
    [config, "helium-launcher"],
    [cache, "helium-launcher"],
    [cache, "helium-client"],
  ];
  for (const [base, name] of roots) await removeChild(base, name, true);
  for (const path of extra) {
    if (
      !path ||
      roots.some(([b, n]) => join(b, n) === resolve(path)) ||
      !(await exists(path))
    )
      continue;
    if ((await realpath(path)) !== resolve(path)) continue;
    const marker = join(path, ".helium-owned-directory");
    if (
      !(await exists(marker)) ||
      (await readFile(marker, "utf8")) !== resolve(path)
    )
      continue;
    await rm(path, { recursive: true });
  }
  for (const file of [
    "applications/helium-launcher.desktop",
    "icons/hicolor/64x64/apps/helium-launcher.png",
    "icons/hicolor/256x256/apps/helium-launcher.png",
  ])
    await removeChild(data, file);
  try {
    await rmdir(join(data, "helium"));
  } catch (e) {
    if (!["ENOENT", "ENOTEMPTY", "EEXIST"].includes(e.code)) throw e;
  }
}
function ownedFile(file) {
  return (
    typeof file === "string" &&
    file.length > 0 &&
    file
      .split("/")
      .every(
        (p) =>
          p && p !== ".." && p !== "." && !p.includes("\\") && !p.includes(":"),
      )
  );
}
export async function erasePackage(root, files) {
  const base = await realpath(root),
    dirs = new Set();
  for (const file of files) {
    if (!ownedFile(file)) throw Error("Invalid installation manifest.");
    const target = join(base, file);
    for (let dir = dirname(target); dir !== base; dir = dirname(dir))
      dirs.add(dir);
    if (await exists(target)) await removeChild(base, file);
  }
  for (const dir of [...dirs, base].sort((a, b) => b.length - a.length)) {
    try {
      await rmdir(dir);
    } catch (e) {
      if (!["ENOENT", "ENOTEMPTY", "EEXIST"].includes(e.code)) throw e;
    }
  }
}
export async function uninstall(
  root,
  launcher,
  data,
  config,
  sourceRun = false,
) {
  const manifest = sourceRun
    ? null
    : JSON.parse(
        await readFile(
          join(root, "helium/desktop/installed-files.json"),
          "utf8",
        ),
      );
  if (
    !sourceRun &&
    (manifest.product !== "click.playhelium.client" ||
      !Array.isArray(manifest.files) ||
      !manifest.files.every(ownedFile) ||
      !manifest.files.includes("helium/desktop/start.mjs"))
  )
    throw Error("No Helium installation manifest.");
  const cache =
    process.env.XDG_CACHE_HOME ||
    (process.platform === "darwin"
      ? join(homedir(), "Library/Caches")
      : process.platform === "win32"
        ? process.env.LOCALAPPDATA
        : join(homedir(), ".cache"));
  await exec(launcher, ["--helium-uninstall-preflight"], { windowsHide: true });
  const { stdout } = await exec(launcher, ["--json", "account"], {
    windowsHide: true,
  });
  for (const account of JSON.parse(stdout).accounts)
    await exec(launcher, ["account", "sign-out", account.uuid], {
      windowsHide: true,
    });
  await eraseData({
    data,
    config,
    cache,
    extra: [process.env.HORIZON_LAUNCHER_HOME, process.env.HELIUM_GAME_DIR],
  });
  if (sourceRun) return;
  if (process.platform === "darwin") {
    const lib = join(homedir(), "Library");
    for (const [key, tree] of [
      ["Caches/click.playhelium.client", true],
      ["Preferences/click.playhelium.client.plist", false],
      ["Saved Application State/click.playhelium.client.savedState", true],
    ])
      await removeChild(lib, key, tree);
  }
  if (process.platform === "win32") {
    for (const file of manifest.files) {
      const target = join(root, file);
      if (
        (await exists(target)) &&
        (await realpath(dirname(target))) !==
          resolve(await realpath(root), dirname(file))
      )
        throw Error("Redirected install path.");
    }
    const uninstaller = (await readdir(root)).find((n) =>
      /^unins\d{3}\.exe$/i.test(n),
    );
    if (uninstaller) {
      const child = spawn(join(root, uninstaller), ["/SILENT", "/NORESTART"], {
        detached: true,
        cwd: tmpdir(),
        stdio: "ignore",
      });
      child.unref();
    } else {
      // Remove the running portable wrapper and Node after Windows releases their handles.
      const { writeFile, mkdtemp } = await import("node:fs/promises");
      const dir = await mkdtemp(join(tmpdir(), "Helium-uninstall-"));
      const text = [
        "$ErrorActionPreference='Stop'",
        "Set-Location -LiteralPath $env:TEMP",
        "$root=$env:HELIUM_REMOVE_ROOT",
        "$items=(Get-Content -Raw -LiteralPath $env:HELIUM_REMOVE_FILES | ConvertFrom-Json)",
        "foreach($item in $items){$p=Join-Path $root $item; for($n=0;$n -lt 60 -and (Test-Path -LiteralPath $p);$n++){try{[IO.File]::Delete($p)}catch{Start-Sleep -Milliseconds 500}}}",
        "$dirs=@($items | ForEach-Object {$p=Split-Path (Join-Path $root $_);while($p.Length -gt $root.Length){$p;$p=Split-Path $p}} | Sort-Object -Unique | Sort-Object Length -Descending)",
        "foreach($p in @($dirs)+@($root)){try{[IO.Directory]::Delete($p)}catch{}}",
        "Remove-Item -LiteralPath $env:HELIUM_REMOVE_FILES; [IO.Directory]::Delete($env:HELIUM_REMOVE_TMP)",
      ].join("\r\n");
      const list = join(dir, "files.json");
      await writeFile(list, JSON.stringify(manifest.files));
      const child = spawn(
        "powershell.exe",
        ["-NoProfile", "-NonInteractive", "-Command", text],
        {
          detached: true,
          stdio: "ignore",
          cwd: tmpdir(),
          windowsHide: true,
          env: {
            ...process.env,
            HELIUM_REMOVE_ROOT: root,
            HELIUM_REMOVE_TMP: dir,
            HELIUM_REMOVE_FILES: list,
          },
        },
      );
      child.unref();
    }
    return;
  }
  if (process.platform === "darwin") {
    const app = resolve(root, "../..");
    if (basename(app) !== "Helium Client.app" || basename(root) !== "Resources")
      throw Error("Unrecognized macOS installation.");
    if (process.getuid() === 0) {
      await rm(app, { recursive: true });
      const receipt = await exec("/usr/sbin/pkgutil", ["--pkg-info", "click.playhelium.client"]).then(() => true, () => false);
      if (receipt) await exec("/usr/sbin/pkgutil", ["--forget", "click.playhelium.client"]);
      return;
    }
    await exec("/usr/bin/osascript", [
      "-e",
      "on run argv",
      "-e",
      'do shell script "/bin/rm -rf " & quoted form of (item 1 of argv) & " && if /usr/sbin/pkgutil --pkg-info click.playhelium.client >/dev/null 2>&1; then /usr/sbin/pkgutil --forget click.playhelium.client; fi" with administrator privileges',
      "-e",
      "end run",
      app,
    ]);
  } else await erasePackage(root, manifest.files);
}
