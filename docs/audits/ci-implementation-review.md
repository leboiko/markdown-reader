# CI implementation review

## Result

No actionable correctness or security findings in the final local diff. Review covers `.github/workflows/ci.yml`, `nix.yml`, the checksum change in `release.yml`, `deny.toml`, `.cargo/audit.toml`, `scripts/check-local.sh`, and the PR template. No PR existed during review, so no hosted review was posted.

The implementation follows the audit: four routine jobs remain, Clippy explicitly selects the workspace, dependency policy includes Windows, and full Nix packaging checks are restricted to packaging changes plus weekly/manual validation. Local tests are required through the documented script and PR checklist, not technically enforced by GitHub. The removed Rust 1.92 and rustdoc coverage is explicitly disclosed.

## Evidence

- `actionlint` across all workflows: exit 0.
- `bash -n scripts/check-local.sh`: exit 0.
- `git diff --check`: exit 0.
- Tested a temporary copy of the actual local-check script with fake cargo/actionlint executables. Every one of the five gates was made to fail independently with exit 42: each preserved status 42 and stopped all subsequent gates. Success invoked all five gates. No real credentials were read or printed.
- Parsed both TOML policies: advisory ignore ID sets match; deny includes the shipped Windows target.
- Read official `EmbarkStudios/cargo-deny-action@v2` action metadata through GitHub's API: Docker execution, default `--all-features`, and the separate `arguments`/`command-arguments` inputs match the invocation.
- Local `cargo deny check --help` confirms audit-compatible output requires JSON format, as supplied in both workflow and local script. The new output mode adds informational reporting without changing deny's exit policy.
- The parent implementation report records full local formatting, Clippy, workspace tests, deny, and actionlint success, and comparison of all five informational unsound tuples. This review independently checked orchestration and configuration; it did not rerun the expensive full Rust suite.

## Red-team checklist

- **Data safety — checked:** no application/schema/state changes. `--locked` prevents dependency resolution drift in retained Clippy and policy checks. Release checksum input behavior is preserved for intended archive names; `--` prevents option interpretation.
- **Concurrency — checked:** workflow-name/ref groups isolate PR refs and CI from Nix. Superseded master validation can cancel; publication concurrency is untouched. Scheduled/manual and push Nix runs on the same ref intentionally supersede one another and validate that ref's complete package.
- **Runtime degradation — checked:** local missing tools/nonzero gates stop with a visible status. GitHub action failures remain blocking for retained jobs. Nix installation/cache/network failures are not suppressed. Weekly scheduling can be delayed by GitHub; manual dispatch remains available.
- **Security/config — checked:** retained workflows have only contents-read permission; no new secrets, dynamic user-controlled shell arguments, dependencies, or remote write capabilities. The local helper quotes paths/arguments and invokes tools directly. Dependency graph now includes all six release targets.
- **Performance — checked:** removed four test jobs, docs, cargo-audit compilation, and deny's host cache/toolchain setup. Source-only changes no longer trigger Nix. Both platform lint jobs remain for compilation coverage. No speculative cache redesign or source changes.
- **Tests — checked:** negative exit propagation exercised for every gate with exact status and invocation counts, plus success path. Trigger patterns retain flake inputs, nested manifests/lockfiles, root Cargo configuration, and workflow self-validation. Full hosted Nix execution and post-change timing remain unverified locally because Nix is unavailable and no PR has run yet.

## Residual risks and intentional tradeoffs

Local macOS tests cannot establish Linux test behavior or the removed minimum-Rust guarantee. Source-only Nix failures can surface at the next weekly/manual validation. Dependency/packaging PRs still take longer by design. JSON advisory output retains information but is less convenient to read than cargo-audit's human output. Real hosted savings need comparable post-change runs; the audit's 1–3 minute expectation is not a measured result.
