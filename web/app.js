// powerdocu-rs browser app: UI, preview and download.
import { zipSync } from "./vendor/fflate/fflate.js";

const $ = (id) => document.getElementById(id);
const worker = new Worker(new URL("./worker.js", import.meta.url), { type: "module" });

let input = null; // { name, bytes }
let output = null; // Map<path, Uint8Array>
let outputRoot = "";
const blobUrls = new Map();
const history = [];
let current = null;

const MIME = {
  html: "text/html",
  css: "text/css",
  svg: "image/svg+xml",
  png: "image/png",
  jpg: "image/jpeg",
  jpeg: "image/jpeg",
  gif: "image/gif",
  bmp: "image/bmp",
  md: "text/markdown",
  json: "application/json",
  js: "text/javascript",
  docx: "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
  docm: "application/vnd.ms-word.document.macroEnabled.12",
};
const ext = (p) => (p.match(/\.([^./]+)$/) || [, ""])[1].toLowerCase();

// ---------- worker ----------
worker.postMessage({ type: "preload" });
worker.onmessage = (e) => {
  const m = e.data;
  if (m.type === "ready") {
    setStatus("");
    updateRun();
  } else if (m.type === "log") {
    $("log").textContent += (m.stream === "err" ? "! " : "") + m.line + "\n";
  } else if (m.type === "error") {
    running = false;
    updateRun();
    setStatus(m.message, "err");
    $("log-box").open = true;
  } else if (m.type === "done") {
    running = false;
    updateRun();
    showResult(m);
  }
};
worker.onerror = (e) => setStatus("The worker stopped: " + e.message, "err");

// ---------- input ----------
let running = false;
function setStatus(text, kind = "") {
  const s = $("status");
  s.textContent = text;
  s.className = "status " + kind;
}
function updateRun() {
  const anyFormat = ["fmt-html", "fmt-md", "fmt-word"].some((id) => $(id).checked);
  $("run").disabled = running || !input || !anyFormat;
}
function setInput(name, bytes) {
  input = { name, bytes };
  $("file-name").textContent = `${name} (${(bytes.byteLength / 1024).toFixed(0)} KB)`;
  updateRun();
}
async function readFile(f) {
  if (!/\.(zip|msapp)$/i.test(f.name)) {
    setStatus("Select a solution .zip file or a canvas app .msapp file.", "err");
    return;
  }
  setInput(f.name, new Uint8Array(await f.arrayBuffer()));
  setStatus("");
}
$("file").addEventListener("change", (e) => e.target.files[0] && readFile(e.target.files[0]));
const drop = $("drop");
drop.addEventListener("dragover", (e) => {
  e.preventDefault();
  drop.classList.add("over");
});
drop.addEventListener("dragleave", () => drop.classList.remove("over"));
drop.addEventListener("drop", (e) => {
  e.preventDefault();
  drop.classList.remove("over");
  const f = e.dataTransfer.files[0];
  if (f) readFile(f);
});
drop.addEventListener("keydown", (e) => {
  if (e.key === "Enter" || e.key === " ") {
    e.preventDefault();
    $("file").click();
  }
});
$("sample").addEventListener("click", async () => {
  setStatus("Loading the sample...");
  try {
    const r = await fetch("samples/ContosoSchool.zip");
    if (!r.ok) throw new Error("HTTP " + r.status);
    setInput("ContosoSchool.zip", new Uint8Array(await r.arrayBuffer()));
    setStatus("");
  } catch (err) {
    setStatus("Cannot load the sample: " + err.message, "err");
  }
});
for (const id of ["fmt-html", "fmt-md", "fmt-word"]) $(id).addEventListener("change", updateRun);

$("run").addEventListener("click", () => {
  if (!input) return;
  const args = ["-f"];
  if ($("fmt-md").checked) args.push("-m");
  if ($("fmt-html").checked) args.push("-h");
  if ($("fmt-word").checked) args.push("-w");
  if ($("opt-toc").checked) args.push("-n");
  if ($("opt-default-columns").checked) args.push("-j");
  if ($("opt-default-values").checked) args.push("-d");
  if ($("opt-sort-flows").checked) args.push("-s");
  if ($("opt-no-contact").checked) args.push("--noPublisherContact");
  running = true;
  updateRun();
  $("log").textContent = "";
  setStatus("Making the documentation...");
  // Send a copy: the worker takes ownership of the buffer.
  const copy = input.bytes.slice();
  worker.postMessage({ type: "run", name: input.name, bytes: copy.buffer, args }, [copy.buffer]);
});

// ---------- result ----------
function showResult(m) {
  for (const u of blobUrls.values()) URL.revokeObjectURL(u);
  blobUrls.clear();
  history.length = 0;
  output = new Map(m.files.map((f) => [f.path, f.data]));
  outputRoot = commonRoot([...output.keys()]);
  if (m.code !== 0 || output.size === 0) {
    setStatus(
      m.code !== 0
        ? `powerdocu-rs stopped with an error (code ${m.code}). See the log.`
        : "No documentation was made. See the log.",
      "err",
    );
    $("log-box").open = true;
    if (output.size === 0) return;
  } else {
    setStatus(`Done in ${(m.ms / 1000).toFixed(1)} s.`, "ok");
  }
  const counts = {};
  let bytes = 0;
  for (const [p, d] of output) {
    const e = ext(p);
    counts[e] = (counts[e] || 0) + 1;
    bytes += d.byteLength;
  }
  const parts = [];
  if (counts.html) parts.push(`${counts.html} HTML pages`);
  if (counts.md) parts.push(`${counts.md} Markdown pages`);
  if (counts.docx || counts.docm) parts.push(`${(counts.docx || 0) + (counts.docm || 0)} Word documents`);
  const images = (counts.svg || 0) + (counts.png || 0) + (counts.jpg || 0) + (counts.gif || 0);
  if (images) parts.push(`${images} images`);
  $("summary").textContent =
    `${output.size} files (${(bytes / 1048576).toFixed(1)} MB): ${parts.join(", ")}.`;
  buildFileList();
  $("result").hidden = false;
  const start =
    [...output.keys()].find((p) => /(^|\/)solution-[^/]*\.html$/.test(p)) ||
    [...output.keys()].find((p) => /(^|\/)index-[^/]*\.html$/.test(p)) ||
    [...output.keys()].find((p) => p.endsWith(".html")) ||
    [...output.keys()].find((p) => p.endsWith(".md"));
  if (start) openFile(start, false);
  $("result").scrollIntoView({ behavior: "smooth", block: "start" });
}

function commonRoot(paths) {
  if (!paths.length) return "";
  const first = paths[0].split("/")[0];
  return paths.every((p) => p.startsWith(first + "/")) ? first + "/" : "";
}

function buildFileList() {
  const groups = [
    ["HTML pages", (p) => p.endsWith(".html"), true],
    ["Word documents", (p) => /\.(docx|docm)$/.test(p), true],
    ["Markdown pages", (p) => p.endsWith(".md"), false],
    ["Diagrams and images", (p) => /\.(svg|png|jpe?g|gif|bmp)$/.test(p), false],
    ["Other files", (p) => !/\.(html|docx|docm|md|svg|png|jpe?g|gif|bmp)$/.test(p), false],
  ];
  const root = $("file-groups");
  root.textContent = "";
  for (const [title, test, open] of groups) {
    const paths = [...output.keys()].filter(test).sort(sortPaths);
    if (!paths.length) continue;
    const det = document.createElement("details");
    det.open = open;
    const sum = document.createElement("summary");
    sum.textContent = `${title} (${paths.length})`;
    det.append(sum);
    const ul = document.createElement("ul");
    let lastDir = null;
    for (const p of paths) {
      const rel = p.slice(outputRoot.length);
      const i = rel.lastIndexOf("/");
      const dir = i >= 0 ? rel.slice(0, i) : "";
      if (dir !== lastDir) {
        lastDir = dir;
        if (dir) {
          const li = document.createElement("li");
          li.className = "dir";
          li.textContent = dir + "/";
          ul.append(li);
        }
      }
      const li = document.createElement("li");
      const b = document.createElement("button");
      b.type = "button";
      b.textContent = rel.slice(i + 1);
      b.title = rel;
      b.dataset.path = p;
      b.addEventListener("click", () => openFile(p, true));
      li.append(b);
      ul.append(li);
    }
    det.append(ul);
    root.append(det);
  }
}
function sortPaths(a, b) {
  const da = a.split("/").length;
  const db = b.split("/").length;
  const ra = a.slice(0, a.lastIndexOf("/"));
  const rb = b.slice(0, b.lastIndexOf("/"));
  if (ra !== rb) return da !== db ? da - db : ra.localeCompare(rb);
  return a.localeCompare(b);
}

function blobUrl(path) {
  let u = blobUrls.get(path);
  if (!u) {
    const data = output.get(path);
    if (!data) return null;
    u = URL.createObjectURL(new Blob([data], { type: MIME[ext(path)] || "application/octet-stream" }));
    blobUrls.set(path, u);
  }
  return u;
}

/** Resolve a relative link from a page path to an output path. */
function resolve(fromPath, href) {
  try {
    const base = new URL("https://out.invalid/" + fromPath.split("/").map(encodeURIComponent).join("/"));
    const u = new URL(href, base);
    if (u.origin !== base.origin) return null;
    return { path: decodeURIComponent(u.pathname.slice(1)), hash: u.hash };
  } catch {
    return null;
  }
}

function download(path) {
  const a = document.createElement("a");
  a.href = blobUrl(path);
  a.download = path.split("/").pop();
  document.body.append(a);
  a.click();
  a.remove();
}

function openFile(path, pushHistory, hash = "") {
  const e = ext(path);
  if (e === "docx" || e === "docm") {
    download(path);
    return;
  }
  if (pushHistory && current) history.push(current);
  current = path;
  $("back").disabled = history.length === 0;
  $("viewer-path").textContent = path.slice(outputRoot.length) + (hash || "");
  for (const b of document.querySelectorAll(".files li button")) {
    b.classList.toggle("active", b.dataset.path === path);
  }
  const frame = $("preview");
  const text = $("text-preview");
  if (e === "html") {
    text.hidden = true;
    frame.hidden = false;
    frame.onload = () => wireFrame(frame, path, hash);
    frame.srcdoc = rewriteHtml(path);
  } else if (["svg", "png", "jpg", "jpeg", "gif", "bmp"].includes(e)) {
    text.hidden = true;
    frame.hidden = false;
    frame.onload = null;
    const u = blobUrl(path);
    frame.srcdoc = `<!DOCTYPE html><html><body style="margin:0;padding:12px;background:#fff"><img src="${u}" style="max-width:100%" alt=""></body></html>`;
  } else {
    frame.hidden = true;
    text.hidden = false;
    text.textContent = new TextDecoder().decode(output.get(path));
  }
}

function rewriteHtml(path) {
  const html = new TextDecoder().decode(output.get(path));
  const doc = new DOMParser().parseFromString(html, "text/html");
  doc.querySelectorAll("script").forEach((s) => s.remove());
  const fix = (el, attr) => {
    const v = el.getAttribute(attr);
    if (!v || v.startsWith("#") || /^[a-z]+:/i.test(v)) return;
    const r = resolve(path, v);
    if (!r) return;
    if (attr === "href" && el.tagName === "A") {
      if (output.has(r.path)) {
        el.setAttribute("href", "#");
        el.setAttribute("data-pd-path", r.path);
        el.setAttribute("data-pd-hash", r.hash);
      }
      return;
    }
    const u = blobUrl(r.path);
    if (u) el.setAttribute(attr, u);
  };
  doc.querySelectorAll("img[src], source[src]").forEach((el) => fix(el, "src"));
  doc.querySelectorAll("link[href]").forEach((el) => fix(el, "href"));
  doc.querySelectorAll("object[data]").forEach((el) => fix(el, "data"));
  doc.querySelectorAll("a[href]").forEach((el) => fix(el, "href"));
  return "<!DOCTYPE html>\n" + doc.documentElement.outerHTML;
}

function wireFrame(frame, path, hash) {
  const doc = frame.contentDocument;
  if (!doc) return;
  doc.addEventListener("click", (e) => {
    const a = e.target.closest("a");
    if (!a) return;
    const target = a.getAttribute("data-pd-path");
    if (target) {
      e.preventDefault();
      if (target === path) {
        scrollToHash(doc, a.getAttribute("data-pd-hash"));
      } else {
        openFile(target, true, a.getAttribute("data-pd-hash") || "");
      }
      return;
    }
    const href = a.getAttribute("href") || "";
    if (href.startsWith("#")) {
      e.preventDefault();
      scrollToHash(doc, href);
    } else if (/^https?:/i.test(href)) {
      e.preventDefault();
      window.open(href, "_blank", "noopener");
    }
  });
  // The navigation toggles of the PowerDocu HTML pages (their own script is removed).
  doc.querySelectorAll(".nav-toggle").forEach((btn) =>
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      btn.closest(".nav-parent")?.classList.toggle("collapsed");
    }),
  );
  if (hash) scrollToHash(doc, hash);
}
function scrollToHash(doc, hash) {
  if (!hash || hash === "#") return;
  const id = decodeURIComponent(hash.slice(1));
  const el = doc.getElementById(id) || doc.getElementsByName(id)[0];
  if (el) el.scrollIntoView();
}

$("back").addEventListener("click", () => {
  const prev = history.pop();
  if (prev) openFile(prev, false);
});
$("open-tab").addEventListener("click", () => {
  if (!current) return;
  if (ext(current) === "html") {
    const u = URL.createObjectURL(new Blob([rewriteHtml(current)], { type: "text/html" }));
    window.open(u, "_blank", "noopener");
  } else {
    window.open(blobUrl(current), "_blank", "noopener");
  }
});
$("download").addEventListener("click", () => {
  if (!output) return;
  const files = {};
  for (const [p, d] of output) files[p] = [d, { level: /\.(png|jpe?g|gif|docx|docm|zip)$/.test(p) ? 0 : 6 }];
  const zipped = zipSync(files);
  const name = (outputRoot.replace(/\/$/, "") || "powerdocu") + "-documentation.zip";
  const a = document.createElement("a");
  a.href = URL.createObjectURL(new Blob([zipped], { type: "application/zip" }));
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 10000);
});

fetch("version.txt")
  .then((r) => (r.ok ? r.text() : ""))
  .then((v) => v && ($("version").textContent = "Version " + v.trim() + "."))
  .catch(() => {});
setStatus("Loading powerdocu-rs...");
