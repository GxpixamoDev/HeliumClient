import http from "node:http";
import { createReadStream } from "node:fs";
import { stat } from "node:fs/promises";
import { pipeline } from "node:stream/promises";
import { fileURLToPath } from "node:url";
import { dirname, join, extname } from "node:path";
import { paths } from "./assets.mjs";

const site = dirname(fileURLToPath(import.meta.url)),
  root = join(site, "../..");
const archive = join(root, "target/local-linux/helium-linux-x86_64.tar.gz");
const types = {
  ".css": "text/css",
  ".txt": "text/plain",
  ".js": "text/javascript",
  ".png": "image/png",
  ".ico": "image/x-icon",
  ".svg": "image/svg+xml",
  ".jpg": "image/jpeg",
  ".webp": "image/webp",
  ".woff2": "font/woff2",
  ".ttf": "font/ttf",
  ".html": "text/html",
  ".gz": "application/gzip",
};
const server = http.createServer(async (req, res) => {
  try {
    if (!["GET", "HEAD"].includes(req.method)) {
      res.writeHead(405, { Allow: "GET, HEAD" });
      return res.end();
    }
    const path = new URL(req.url, "http://localhost").pathname;
    const download = path === "/download/linux";
    const relative = paths.get(path);
    if (!relative && !download) {
      res.writeHead(404);
      return res.end("Page not found");
    }
    const file = download ? archive : join(site, "public", relative);
    const { size } = await stat(file);
    res.writeHead(200, {
      "Content-Type": types[extname(file)],
      "Content-Length": size,
      "X-Content-Type-Options": "nosniff",
      ...(download
        ? {
            "Content-Disposition":
              'attachment; filename="helium-linux-x86_64.tar.gz"',
          }
        : {}),
    });
    if (req.method === "HEAD") return res.end();
    await pipeline(createReadStream(file), res);
  } catch (e) {
    if (!res.headersSent) {
      res.writeHead(503);
      res.end("Local build unavailable.");
    } else res.destroy();
  }
});
server.listen(
  Number(process.env.PORT || 4173),
  process.env.HOST || "127.0.0.1",
  () =>
    console.log(
      "Helium site listening at http://" +
        server.address().address +
        ":" +
        server.address().port,
    ),
);
