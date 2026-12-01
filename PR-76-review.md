# PR 76 review

## Executive summary

This PR records a confirmed rendering defect and two rejected fixes. No renderer, dependency, public API, or snapshot changes remain. The routing issue remains open because both experiments violated the declared scope and zero-regression ceiling. The final artifact is an opt-in reproduction plus durable investigation notes.

## Findings and resolution

- Minor, tests: the original reproduction looped Unicode and ASCII inside one test; a Unicode panic prevented observing the ASCII failure. Posted inline on `docs/issues/70-reproduction.rs:4`. Resolved by twelve independently named cases (three graph shapes, two directions, two character sets).
- Independent parent review: phrase path-selection changes as a proposed direction, not a proven unique solution, and remove stale future wording. Applied before the PR was opened.

No remaining actionable findings in the investigation artifact. This is not a no-findings assessment of the unresolved routing implementation.

## Testing assessment

`scripts/check-local.sh` passes all five gates: format, workspace/all-target Clippy with warnings denied, full workspace tests, cargo-deny, and actionlint. Existing duplicate dependency/license warnings are non-fatal under repository policy. Bash syntax and standalone Rust formatting also pass. No normal test was changed or ignored.

`scripts/reproduce-issue70.sh` is intentionally a failing reproduction. Its exact arrow-tail assertions and arrow counts reject deleted edges and empty renders. Each fixture runs the actual local library. No mock duplicates the renderer. LR/RL and ASCII/Unicode cases are independent. The temporary standalone crate is removed on exit.

## Architecture and design

The documentation is outside production code and the fixture is outside Cargo test discovery. A small shell runner builds a temporary crate using the local path dependency. Rejected runtime approaches are summarized with measured snapshot and crossing changes, rather than retained as a partial fix.

## Red-Team Checklist

- Data safety — checked: no user files are edited; only a newly created temporary directory is removed. TOML dependency paths are serialized with JSON string quoting rather than interpolated as code. No database, migration, cache, or persisted format changes.
- Concurrency — checked: `mktemp -d` gives independent runs separate directories; the runner does not write tests into the shared worktree or use git stash.
- Runtime degradation — checked: `set -euo pipefail` preserves build/test failures and the EXIT trap cleans temporary files. Cargo/network failures remain visible and must not be confused with an observed assertion failure. Forced process kill can leave an ordinary temporary directory.
- Security/config — checked: shell paths and positional arguments are quoted; no sourcing, credential reads, environment dumps, or unsanitized user fixtures. The fixture uses invented single-letter/sample labels only.
- Performance — checked: no product hot path changes. The standalone reproduction compiles its own tiny harness and local crate on each run; slower than a cached in-workspace test but isolated from the passing suite.
- Tests — checked: exact neighboring cell and arrow count checks guard real rendering; twelve independent cases prevent one character-set failure hiding another. Existing full corpus stays unchanged; no snapshot reclassification.

## Evidence and recommendations

Reviewed complete PR diff and files, metadata, original issue and cross-reference, failing reproduction output, discarded experiment logs, and explicit gate exits. Keep #70 open. The proposed next routing direction remains a hypothesis requiring broader acceptance review; do not merge either discarded attempt or increase snapshot allowances silently.
