import { defineConfig, loadEnv, type Connect } from "vite";
import react from "@vitejs/plugin-react";
import tailwind from "@tailwindcss/vite";
import { request } from "node:http";

// Translate only this read operation. Browser fetch cannot send JSON on GET.
function sections(target: string): Connect.NextHandleFunction {
  return (req, res, next) => {
    const url = new URL(req.url || "/", "http://localhost");
    if (url.pathname != "/api/sections" || req.method !== "GET") return next();
    const enrollment_id = Number(url.searchParams.get("enrollment_id"));
    const semester = Number(url.searchParams.get("semester"));
    if (
      ![enrollment_id, semester].every((n) => Number.isSafeInteger(n) && n > 0)
    ) {
      res.writeHead(400).end();
      return;
    }
    const body = JSON.stringify({ enrollment_id, semester });
    const upstream = request(
      new URL("/sections", target),
      {
        method: "GET",
        headers: {
          authorization: req.headers.authorization || "",
          "content-type": "application/json",
          "content-length": Buffer.byteLength(body),
        },
      },
      (reply) => {
        res.writeHead(reply.statusCode || 502, {
          "content-type": reply.headers["content-type"] || "application/json",
          "cache-control": "no-store",
        });
        reply.pipe(res);
      },
    );
    upstream.on("error", () => {
      if (!res.headersSent) res.writeHead(502);
      res.end();
    });
    res.on("close", () => upstream.destroy());
    upstream.end(body);
  };
}
export default defineConfig(({ mode }) => {
  const target =
    loadEnv(mode, process.cwd(), "BUZZ_").BUZZ_BACKEND ||
    "http://127.0.0.1:3000";
  return {
    plugins: [
      react(),
      tailwind(),
      {
        name: "sections-adapter",
        configureServer(server) {
          server.middlewares.use((req, _res, next) => {
            if (/^\/(login|register)(\.html)?(\?|$)/.test(req.url || ""))
              req.url = "/index.html";
            next();
          });
          server.middlewares.use(sections(target));
        },
        configurePreviewServer(server) {
          server.middlewares.use(sections(target));
        },
      },
    ],
    server: {
      proxy: {
        "/api/": {
          target,
          changeOrigin: true,
          rewrite: (path) => path.slice(4),
        },
      },
    },
  };
});
