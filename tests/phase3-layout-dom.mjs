// Real Chromium workspace DOM geometry regression for REUSE-04 P2 Phase 3 (F08).
// Serves the production Vite bundle, injects signed format-3 project.json through
// window.__TAURI_INTERNALS__, and measures actual DOM getBoundingClientRect() in logical dp.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import crypto from "node:crypto";
import fs from "node:fs";
import http from "node:http";
import path from "node:path";

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "application/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".svg": "image/svg+xml",
  ".png": "image/png",
};

function startStaticServer(distDir) {
  return new Promise((resolve) => {
    const server = http.createServer((req, res) => {
      const urlPath = (req.url || "/").split("?")[0];
      const rel = urlPath === "/" ? "index.html" : urlPath.replace(/^\/+/, "");
      const file = path.join(distDir, rel);
      if (!fs.existsSync(file) || fs.statSync(file).isDirectory()) {
        res.writeHead(404);
        res.end("not found");
        return;
      }
      const ext = path.extname(file);
      res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
      fs.createReadStream(file).pipe(res);
    });
    server.listen(0, "127.0.0.1", () => {
      const addr = server.address();
      resolve({ server, url: `http://127.0.0.1:${addr.port}` });
    });
  });
}

async function waitForDevTools(port) {
  for (let i = 0; i < 60; i++) {
    try {
      const res = await fetch(`http://127.0.0.1:${port}/json/list`);
      if (res.ok) {
        const list = await res.json();
        const page = list.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
        if (page) return page.webSocketDebuggerUrl;
      }
    } catch {}
    await new Promise((r) => setTimeout(r, 150));
  }
  throw new Error("Timed out waiting for Chromium DevTools endpoint");
}

function createCdp(wsUrl) {
  return new Promise((resolve, reject) => {
    const ws = new WebSocket(wsUrl);
    let nextId = 1;
    const pending = new Map();
    ws.addEventListener("open", () => {
      const send = (method, params = {}) =>
        new Promise((res, rej) => {
          const id = nextId++;
          pending.set(id, { res, rej });
          ws.send(JSON.stringify({ id, method, params }));
        });
      resolve({ send, close: () => ws.close() });
    });
    ws.addEventListener("message", (ev) => {
      const msg = JSON.parse(String(ev.data));
      if (msg.id && pending.has(msg.id)) {
        const { res, rej } = pending.get(msg.id);
        pending.delete(msg.id);
        if (msg.error) rej(new Error(msg.error.message));
        else res(msg.result);
      }
    });
    ws.addEventListener("error", reject);
  });
}

async function measureFixture(chromiumBin, url, fixturePath, expectedSha256, waitNodeId) {
  const bytes = fs.readFileSync(fixturePath);
  const sha = crypto.createHash("sha256").update(bytes).digest("hex");
  assert.equal(sha, expectedSha256, `SHA-256 mismatch for ${fixturePath}`);
  const projectJson = execFileSync("unzip", ["-p", fixturePath, "project.json"], { encoding: "utf8" });

  const port = 9300 + Math.floor(Math.random() * 600);
  const userDir = fs.mkdtempSync("/tmp/hmi-dom-");
  const chrome = spawn(
    chromiumBin,
    [
      "--headless=new",
      "--no-sandbox",
      "--disable-gpu",
      `--remote-debugging-port=${port}`,
      `--user-data-dir=${userDir}`,
      "--window-size=1800,1000",
      "about:blank",
    ],
    { stdio: "ignore" }
  );

  try {
    const wsUrl = await waitForDevTools(port);
    const cdp = await createCdp(wsUrl);
    await cdp.send("Page.enable");
    await cdp.send("Runtime.enable");
    await cdp.send("Emulation.setDeviceMetricsOverride", {
      width: 1800,
      height: 1000,
      deviceScaleFactor: 1,
      mobile: false,
    });
    await cdp.send("Page.addScriptToEvaluateOnNewDocument", {
      source: `
        window.__TAURI_INTERNALS__ = {
          invoke: async command => {
            if (command !== 'engineering_request') throw Error(command);
            return {
              generation: 1,
              response: { response: 'snapshot' },
              snapshot: {
                revision: 1,
                status: { dirty: false, errorCount: 0, warningCount: 0 },
                diagnostics: [],
                project: ${projectJson}
              }
            };
          }
        };
      `,
    });
    await cdp.send("Page.navigate", { url });

    // Poll until waitNodeId is rendered inside .artboard
    for (let i = 0; i < 60; i++) {
      const check = await cdp.send("Runtime.evaluate", {
        expression: `Boolean(document.querySelector('.artboard [data-node-id="${waitNodeId}"]'))`,
        returnByValue: true,
      });
      if (check.result?.value === true) break;
      await new Promise((r) => setTimeout(r, 100));
    }

    const selection = await cdp.send("Runtime.evaluate", {
      expression: `(async () => {
        const expanded = document.querySelector('.artboard [data-node-id="n-grid-span/n-def-lbl"]');
        if (!expanded) return null;
        expanded.click();
        await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
        return document.querySelector('.artboard .preview-selected')?.dataset.nodeId ?? null;
      })()`,
      awaitPromise: true,
      returnByValue: true,
    });
    assert.equal(selection.result.value, "n-grid-span", "an expanded definition selects its editable instance");
    const evalRes = await cdp.send("Runtime.evaluate", {
      expression: `(() => {
        const art = document.querySelector('.artboard');
        const root = art.querySelector('[data-node-id]').getBoundingClientRect();
        const zoom = art.getBoundingClientRect().width / art.offsetWidth;
        return Object.fromEntries([...art.querySelectorAll('[data-node-id]')].map(node => {
          const r = node.getBoundingClientRect();
          let left = r.left, top = r.top, right = r.right, bottom = r.bottom;
          for (let parent = node.parentElement; parent && art.contains(parent); parent = parent.parentElement) {
            const cs = getComputedStyle(parent);
            if (cs.overflow === "hidden" || cs.overflowY === "auto" || cs.overflowX === "auto" || cs.overflowY === "hidden" || cs.overflowX === "hidden") {
              const clip = parent.getBoundingClientRect();
              left = Math.max(left, clip.left);
              top = Math.max(top, clip.top);
              right = Math.min(right, clip.right);
              bottom = Math.min(bottom, clip.bottom);
            }
          }
          return [node.dataset.nodeId, [
            Math.round(((left - root.x) / zoom) * 1000) / 1000,
            Math.round(((top - root.y) / zoom) * 1000) / 1000,
            Math.round((Math.max(0, right - left) / zoom) * 1000) / 1000,
            Math.round((Math.max(0, bottom - top) / zoom) * 1000) / 1000
          ]];
        }));
      })()`,
      returnByValue: true,
    });
    cdp.close();
    return evalRes.result.value;
  } finally {
    chrome.kill("SIGKILL");
    fs.rmSync(userDir, { recursive: true, force: true });
  }
}

async function main() {
  const args = process.argv.slice(2);
  const layoutsFixture = args[0];
  const outJson = args[1];
  assert.ok(layoutsFixture, "usage: node tests/phase3-layout-dom.mjs <format3_phase3_layouts_full.hmipkg> [out.json]");
  const chromium =
    process.env.CHROMIUM_PATH ||
    "/home/mircea/.cache/ms-playwright/chromium-1248/chrome-linux64/chrome";
  assert.ok(fs.existsSync(chromium), `Chromium executable not found at ${chromium}`);

  const distDir = path.resolve(process.cwd(), "dist");
  assert.ok(fs.existsSync(path.join(distDir, "index.html")), "Run npm run build first to produce dist/");

  const { server, url } = await startStaticServer(distDir);
  try {
    const measured = await measureFixture(
      chromium,
      url,
      layoutsFixture,
      "19b38813c23c7950fcd0779016c48d8bd0fc95ab97b3beef268ab4fe2434d1fc",
      "n-scroll-inner"
    );
    const expectedKeys = [
      "n-full-root",
      "n-grid",
      "n-grid-a",
      "n-grid-b",
      "n-grid-span",
      "n-grid-span/n-def-root",
      "n-grid-span/n-def-lbl",
      "n-wrap-row",
      "n-wrap-1",
      "n-wrap-2",
      "n-wrap-3",
      "n-scroll",
      "n-scroll-inner",
    ];
    for (const k of expectedKeys) {
      assert.ok(k in measured, `Missing measured DOM node '${k}'; got ${Object.keys(measured).join(", ")}`);
    }
    if (outJson) {
      fs.writeFileSync(outJson, JSON.stringify({ fixture: path.basename(layoutsFixture), measuredDom: measured }, null, 2));
    }
    console.log(JSON.stringify(measured, null, 2));
  } finally {
    server.close();
  }
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
