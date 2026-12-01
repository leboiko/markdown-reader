# PR review: optional Gantt feature

## Executive summary

No actionable findings after reviewing the complete feature diff and public call paths. Default rendering branches are unchanged. Disabling the feature removes the model/parser/renderer modules and chrono dependency together, while diagram detection remains stable and both dispatch paths explicitly reject Gantt.

## Testing and architecture

All five public render entry points are exercised. Exact task rows cover both natural and constrained widths in Unicode/ASCII; disabled CLI verifies status, empty stdout and complete error. The disabled-feature full corpus checks Gantt rejection and retains all other snapshots. Default workspace tests preserve existing Gantt snapshots. The feature-check script asserts chrono is absent from normal dependencies and explicitly re-enables Gantt.

Validation: scripts/check-local.sh and scripts/check-mermaid-features.sh; shellcheck scripts/check-mermaid-features.sh; git diff --check. No snapshot reclassifications, no dependency version changes. Existing cargo-deny warnings/notes remain non-fatal with zero errors.

## Red-Team Checklist

- Data safety — checked: no persistence or migration changes; default public Gantt types remain available, and optional API removal is documented.
- Concurrency — checked: feature selection is compile-time; no new shared state, workers or retry paths.
- Runtime degradation — checked: disabled inputs yield typed errors in both dispatch paths and a CLI failure, not a panic or silent output; other diagrams remain tested.
- Security/config — checked: no environment sourcing, dynamic shell evaluation, secrets, networking, or unsafe code introduced. Shell script quotes captured dependency output and propagates command failures.
- Performance — checked: compile-time cfg excludes code/dependency; enabled code paths and allocation behavior are unchanged.
- Tests — checked: complete feature matrix, exact errors/rendered rows, CLI status, explicit re-enable and dependency-tree absence. Cargo feature unification caveat is documented.

## Residual risks and recommendations

Cargo features are additive, so another dependent enabling Gantt restores chrono. This does not replace chrono for users keeping Gantt; it implements the requested opt-out. Full WSL/WezTerm visual verification belongs to existing issue #48 and is unrelated to this compile-time change. No release was performed. Ready to merge after GitHub checks.
