# powerdocu-rs in the browser

This folder is a static web app. It runs powerdocu-rs as WebAssembly in the
browser. The solution file is not uploaded: it stays in the memory of the
browser tab, and the documentation is made there.

## How it works

- `cargo build --target wasm32-wasip1` compiles the normal command line program
  to WebAssembly (WASI). No code change is necessary.
- `worker.js` runs the program in a Web Worker with an in-memory file system
  ([browser_wasi_shim](https://github.com/bjorn3/browser_wasi_shim), MIT/Apache-2.0).
- `app.js` shows the HTML pages in a preview, and makes a .zip file of all
  output with [fflate](https://github.com/101arrowz/fflate) (MIT).
- Diagrams use the built-in layout (Graphviz is not available in the browser).

## Build

```sh
rustup target add wasm32-wasip1
./web/build.sh          # writes web/dist
python3 -m http.server -d web/dist 8080
```

Open http://localhost:8080. The CI also builds `web/dist` (artifact
`powerdocu-rs-web`).

## Host

Copy the files of `web/dist` to any static web host (for example a folder such
as `/powerdocu` on a web site). The server must send `.wasm` files with the
type `application/wasm`. Compression (gzip or Brotli) makes the 9 MB `.wasm`
file approximately 3 MB.

## Host on powerdocu.kaizenai.systems (GitHub Pages)

The workflow `.github/workflows/pages.yml` builds and deploys the app. It does
nothing until you switch it on:

1. Make the repository public (GitHub Pages for private repositories needs a
   paid plan).
2. Settings > Pages > Build and deployment > Source: **GitHub Actions**.
3. Settings > Pages > Custom domain: `powerdocu.kaizenai.systems`. Save.
4. At the DNS provider of kaizenai.systems, add a record:
   `CNAME  powerdocu  ->  powerdynamite.github.io`
5. Settings > Secrets and variables > Actions > Variables: add
   `PAGES_ENABLED` with the value `true`.
6. Actions > Pages > Run workflow (or push to main).
7. When the DNS check is green in Settings > Pages, select **Enforce HTTPS**.

Optional: verify the domain for your account (GitHub profile > Settings >
Pages > Add a domain) so that no other account can use it.
