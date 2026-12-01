# Issue 66: optional Gantt support

Scope ceiling: at most 250 runtime lines changed, zero snapshot reclassifications, zero regressions. Preserve default rendering and gate only Gantt implementation, its public model, and chrono. No dependency replacement or version bump.

RustSec RUSTSEC-2026-0543 confirms chrono is unmaintained with no patched versions: https://rustsec.org/advisories/RUSTSEC-2026-0543 (verified 2026-12-01). Disabling Gantt removes chrono from this crate dependency graph; downstream dependencies may independently enable it.

No existing implementation PR or linked PR was found. Open PRs at triage were dependency updates #62, #71, #72, #73.

Validation will cover default and disabled feature builds, all public rendering entry points, CLI failure, exact unsupported errors, non-Gantt rendering, dependency graph exclusion, workspace tests, formatting, Clippy and cargo-deny. Existing Gantt snapshots remain unchanged under defaults.

## Evidence

- Full no-default-feature crate suite passed, including doctests and regression corpus; disabled Gantt corpus inputs assert the exact unsupported variant instead of rewriting snapshots.
- All five public rendering entry points are tested under both configurations. Disabled CLI exits 1 with empty stdout and the exact error message.
- Normal dependency tree with defaults disabled has no chrono. Cargo.lock remains unchanged because defaults still include Gantt.
- Re-run feature checks with `scripts/check-mermaid-features.sh`; full workspace checks use `scripts/check-local.sh`.
- Parent confirmed the unmodified baseline local gates passed, and all three existing WezTerm tests passed. Issue #48 still requires original terminal verification.

- `scripts/check-local.sh`: passed formatting, workspace all-target Clippy, full workspace tests, cargo-deny and actionlint. cargo-deny reported existing non-fatal notes/warnings, zero errors.
- `scripts/check-mermaid-features.sh` and shellcheck of that script: passed.
- Runtime change: 11 added lines across the public entry points and module declarations; no snapshot changes and no dependency version changes.
- During test strengthening, a single expected bar width failed for the width-constrained entry points: these intentionally scale the bar. The assertion now pins the exact distinct Unicode/ASCII rows for constrained and natural widths. No runtime behavior was changed to satisfy that test.
