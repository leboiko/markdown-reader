# Lean CI implementation

Scope ceiling: at most 180 changed workflow lines, no application changes, no snapshot changes, zero regressions accepted. Release build/publish behavior and Nix package tests stay intact; one existing checksum shell lint is fixed with an option terminator.

Routine CI retains Rustfmt, workspace Clippy on Linux/macOS, and cargo-deny. Nix still validates both platforms for package/flake input changes and weekly/manual runs. Source-only changes rely on local full workspace tests plus CI compilation/linting; Nix-specific source regressions may surface only in the weekly run. The former Rust 1.92 test matrix and nonblocking docs job are removed; this no longer continuously verifies the minimum compiler or rustdoc.

Run `./scripts/check-local.sh` before every push and merge. Requires Rust with rustfmt/clippy, cargo-deny, and actionlint installed. The script runs every gate sequentially, reports its exit status, and stops at the first failure. It always runs the full workspace test suite; ignored tests still require their specialized/manual environments. CI does not enforce that local tests ran: authors must record the result in the PR.

cargo-deny now covers the Windows release target as well as Linux/macOS. Optional local cargo-audit retains the same ignore IDs; cargo-deny owns CI advisory policy. No new actions or dependencies are introduced.

Advisory comparison found five informational unsound warnings (four unique advisory IDs) in cargo-audit that the default cargo-deny diagnostics omit for transitive crates. The retained deny gate emits audit-compatible JSON alongside its diagnostics so these signals remain visible without a second tool installation or a weaker failure policy. Ignore IDs match; Windows graph coverage is included. See https://embarkstudios.github.io/cargo-deny/checks/advisories/cfg.html for policy scope.

## Local validation

- Full `./scripts/check-local.sh`: exit 0 (formatting, workspace/all-target Clippy, workspace tests, all-feature locked deny checks, all-workflow actionlint).
- Existing cargo-audit: exit 0; zero nonignored vulnerabilities. All five unsound package/version/advisory tuples match deny's audit-compatible output; advisory ignore sets match.
- Local-check script tested with fake tools for success and failure at each of five gates: exact exit 37 preserved, no later gate executed, full workspace test command checked.
- `bash -n` and `git diff --check`: pass.
- Initial all-workflow actionlint found SC2035 in the existing release checksum command. Added `--` to sha256sum; reran all gates successfully. No runtime/snapshot changes were needed.
- Nix is not installed locally; hosted Linux/macOS packaging validation will exercise the unchanged build/check/smoke steps. Real wall-time savings remain to be measured after comparable PR runs.

