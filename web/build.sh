#!/bin/sh
# Build the browser app into web/dist (static files, no server code).
# Needs: rustup target add wasm32-wasip1
set -eu
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-wasip1
rm -rf web/dist
mkdir -p web/dist/samples
cp web/index.html web/app.js web/worker.js web/style.css web/dist/
cp -r web/vendor web/dist/
cp target/wasm32-wasip1/release/powerdocu-rs.wasm web/dist/
cp tests/fixtures/ContosoSchool.zip web/dist/samples/
grep -m1 '^version' Cargo.toml | cut -d'"' -f2 > web/dist/version.txt
echo "web/dist is ready. Test it with: python3 -m http.server -d web/dist 8080"
