// Runs powerdocu-rs (compiled to WebAssembly / WASI) in a Web Worker.
// The input file and all output files stay in memory in this browser.

import {
  WASI,
  File,
  OpenFile,
  ConsoleStdout,
  PreopenDirectory,
  Directory,
} from "./vendor/browser_wasi_shim/index.js";

const wasmUrl = new URL("./powerdocu-rs.wasm", import.meta.url);
let modulePromise = null;

function loadModule() {
  if (!modulePromise) {
    modulePromise = fetch(wasmUrl).then((r) => {
      if (!r.ok) throw new Error(`Cannot load powerdocu-rs.wasm (HTTP ${r.status})`);
      return WebAssembly.compileStreaming
        ? WebAssembly.compileStreaming(r).catch(() =>
            fetch(wasmUrl).then((r2) => r2.arrayBuffer()).then((b) => WebAssembly.compile(b)),
          )
        : r.arrayBuffer().then((b) => WebAssembly.compile(b));
    });
  }
  return modulePromise;
}

function collect(dir, prefix, files) {
  for (const [name, inode] of dir.contents) {
    if (inode instanceof Directory) {
      collect(inode, prefix + name + "/", files);
    } else if (inode.data) {
      files.push({ path: prefix + name, data: inode.data.slice() });
    }
  }
}

self.onmessage = async (e) => {
  const { type } = e.data;
  if (type === "preload") {
    try {
      await loadModule();
      self.postMessage({ type: "ready" });
    } catch (err) {
      self.postMessage({ type: "error", message: String(err.message || err) });
    }
    return;
  }
  if (type !== "run") return;
  const { name, bytes, args } = e.data;
  const log = (stream, line) => self.postMessage({ type: "log", stream, line });
  try {
    const module = await loadModule();
    const out = new PreopenDirectory("/out", new Map());
    const input = new PreopenDirectory(
      "/in",
      new Map([[name, new File(new Uint8Array(bytes), { readonly: true })]]),
    );
    const fds = [
      new OpenFile(new File([])),
      ConsoleStdout.lineBuffered((m) => log("out", m)),
      ConsoleStdout.lineBuffered((m) => log("err", m)),
      input,
      out,
    ];
    const argv = ["powerdocu-rs", ...args, "-o", "/out", "/in/" + name];
    const wasi = new WASI(argv, [], fds);
    const instance = await WebAssembly.instantiate(module, {
      wasi_snapshot_preview1: wasi.wasiImport,
    });
    const started = performance.now();
    let code;
    try {
      code = wasi.start(instance);
    } catch (err) {
      log("err", "The program stopped: " + (err.message || err));
      code = -1;
    }
    const ms = performance.now() - started;
    const files = [];
    collect(out.dir, "", files);
    self.postMessage(
      { type: "done", code, ms, files },
      files.map((f) => f.data.buffer),
    );
  } catch (err) {
    self.postMessage({ type: "error", message: String(err.message || err) });
  }
};
