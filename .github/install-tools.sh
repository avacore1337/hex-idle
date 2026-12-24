#!/bin/bash
# Installs wasm-pack and the two tools it would otherwise download without a
# checksum, into the given folder. After an update of wasm-bindgen in
# Cargo.lock, change its version and checksum here too.
set -euo pipefail

locked=$(grep -A 1 '^name = "wasm-bindgen"$' Cargo.lock | sed -n 's/^version = "\(.*\)"$/\1/p')
wasm_bindgen=0.2.130
if [ "$locked" != "$wasm_bindgen" ]; then
  echo "Cargo.lock has wasm-bindgen $locked, but .github/install-tools.sh has $wasm_bindgen"
  exit 1
fi

mkdir -p "$1"
download=$(mktemp -d)

# install <address> <SHA-256> <files in the archive>...
install() {
  curl --fail --silent --show-error --location --retry 3 --output "$download/tool.tar.gz" "$1"
  echo "$2  $download/tool.tar.gz" | sha256sum --check --quiet
  tar --extract --gzip --file "$download/tool.tar.gz" --directory "$download"
  for file in "${@:3}"; do mv "$download/$file" "$bin"; done
}

bin=$(realpath "$1")
target=x86_64-unknown-linux-musl
install "https://github.com/wasm-bindgen/wasm-pack/releases/download/v0.13.1/wasm-pack-v0.13.1-$target.tar.gz" \
  c539d91ccab2591a7e975bcf82c82e1911b03335c80aa83d67ad25ed2ad06539 \
  "wasm-pack-v0.13.1-$target/wasm-pack"
install "https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$wasm_bindgen/wasm-bindgen-$wasm_bindgen-$target.tar.gz" \
  9687f3bb551b9f66f37ed32a40d7913a00f7962db653054e56857bc306c3227f \
  "wasm-bindgen-$wasm_bindgen-$target/wasm-bindgen" \
  "wasm-bindgen-$wasm_bindgen-$target/wasm-bindgen-test-runner"
# The version that this wasm-pack asks for.
install https://github.com/WebAssembly/binaryen/releases/download/version_117/binaryen-version_117-x86_64-linux.tar.gz \
  3dc677006555b355ea2da5e82602065a161d5e83eaefd3f759afa00b96e83212 \
  binaryen-version_117/bin/wasm-opt
