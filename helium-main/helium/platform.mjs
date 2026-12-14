import { spawn } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

export const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
export const binDir =
  process.env.HELIUM_BIN_DIR || join(root, "target", "local-linux");
export const exe = (name) =>
  process.platform === "win32" ? name + ".exe" : name;
export const binaryPath = (name) =>
  (name === "helium-launcher-native" && process.env.HELIUM_NATIVE_LAUNCHER) ||
  join(binDir, exe(name));

export function openExternal(target) {
  const program = { win32: "explorer.exe", darwin: "open" }[process.platform] || "xdg-open";
  return spawn(program, [target], { stdio: "ignore", windowsHide: true });
}
