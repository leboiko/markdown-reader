#!/usr/bin/env bash
# Optional-feature contract: run from any directory before publishing mermaid-text.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

cargo test -p mermaid-text --no-default-features --locked
cargo clippy -p mermaid-text --no-default-features --all-targets --locked -- -D warnings
cargo test -p mermaid-text --no-default-features --features gantt --test gantt_feature --locked

tree=$(cargo tree -p mermaid-text --no-default-features --edges normal --locked --prefix none)
if [[ "$tree" == *"chrono v"* ]]; then
  printf 'FAIL: chrono remains enabled without default features\n' >&2
  exit 1
fi
printf 'PASS: optional Gantt feature tests and chrono exclusion\n'
