#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd -- "$SCRIPT_DIR/.." && pwd)"
WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/rust-axum-clean-architecture.XXXXXX")"
PROJECT_DIR="$WORK_DIR/stable-template-check"
TARGET_DIR="$WORK_DIR/target"

cleanup() {
  rm -rf "$WORK_DIR"
}
trap cleanup EXIT

cargo generate \
  --path "$REPO_ROOT" \
  template \
  --name stable-template-check \
  --destination "$WORK_DIR"

cd "$PROJECT_DIR"
CARGO_TARGET_DIR="$TARGET_DIR" rustup run stable cargo build
CARGO_TARGET_DIR="$TARGET_DIR" rustup run stable cargo test
