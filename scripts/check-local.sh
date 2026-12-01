#!/usr/bin/env bash
# Run before every push and merge; tests intentionally run locally, not in CI.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

run_gate() {
  printf '\nRunning:'
  printf ' %q' "$@"
  printf '\n'
  if "$@"; then
    printf 'PASS\n'
  else
    local status=$?
    printf 'FAIL (exit %s)\n' "$status" >&2
    exit "$status"
  fi
}

run_gate cargo fmt --all -- --check
run_gate cargo clippy --workspace --all-targets --locked -- -D warnings
run_gate cargo test --workspace --locked
run_gate cargo deny --all-features --locked --format json check bans licenses sources advisories --audit-compatible-output
run_gate actionlint
