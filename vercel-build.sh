#!/bin/sh
# Vercel's build machines come without Rust. Install the version pinned in rust-toolchain.toml.
set -eu
export PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! command -v rustup >/dev/null; then
  curl --proto '=https' --tlsv1.2 -fsS -o /tmp/rustup-init.sh https://static.rust-lang.org/rustup/rustup-init.sh
  sh /tmp/rustup-init.sh -y --no-modify-path --profile minimal --default-toolchain none
fi
# Build scripts of the dependencies need a linker for this machine.
command -v cc >/dev/null || dnf install -y gcc
rustup toolchain install
npm run build
# Only the web demo counts visits. The desktop apps are built without this step.
node scripts/add-analytics.js
