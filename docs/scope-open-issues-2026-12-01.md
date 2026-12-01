# Open issue triage — 2026-12-01

Source of truth: GitHub open issues inspected against master c681ab1.

## Decisions

- #70: actionable LR/RL arrow routing defect. Isolated branch fix/70-lr-arrow-routing; exact failing render reproduction before investigation. Ceiling: 250 runtime lines, 12 intentional snapshots, zero regressions.
- #69: actionable flowchart label emphasis request. Isolated branch feat/69-label-emphasis. Ceiling: 700 runtime lines, 12 snapshots, zero regressions. Preserve unknown tags and unmatched delimiters; test plain text and ANSI styling.
- #66: actionable dependency isolation request. Isolated branch feat/66-optional-gantt. Default-on feature preserves existing consumers; disabled feature must remove chrono from the mermaid-text dependency graph and return an explicit unsupported diagram error. Ceiling: 250 runtime lines, no snapshot reclassification, zero regressions.
- #48: original WSL/WezTerm GUI symptom requires verification in that environment. PR #53 already merged the equation-tag correction and protocol mitigation. Its merge commit 83bc806 is an ancestor of v1.36.0. GitHub release v1.36.0 has uploaded Linux, Windows and macOS binaries (published November 23). This host has neither WSL nor WezTerm installed. Do not close this issue based solely on raster or protocol unit tests.

## Existing contributions and boundaries

No open implementation PR is linked to #66, #69 or #70. #70 has an external downstream release cross-reference, not an implementation PR here. Existing open PRs #62, #71, #72 and #73 are Dependabot dependency updates; they are outside this issue implementation pass. They remain untouched. The original working directory contains untracked user documents; all work occurs in isolated worktrees.

## Review and validation

Each implementation must run scripts/check-local.sh (format, workspace Clippy, full workspace tests, cargo-deny, actionlint), plus feature-specific tests, and receive a documented adversarial review before merge. Integrating branches must preserve all earlier changes and rerun checks after conflict resolution. No release is requested or triggered by this pass.
