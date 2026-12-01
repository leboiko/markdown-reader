# Lean CI workflow implementation

Routine CI retains four jobs: Rustfmt, workspace Clippy on Linux and macOS, and cargo-deny. Full workspace tests must run locally before every push and merge. The nonblocking documentation and redundant cargo-audit jobs are removed. Clippy now explicitly selects all workspace members and uses the lockfile.

Nix validation still builds and tests the complete package on Linux and macOS, including flake evaluation and the binary smoke test. Automatic PR/master runs are restricted to flake inputs, Cargo manifests/lockfiles, Cargo configuration, and the Nix workflow. A weekly Wednesday 06:17 UTC schedule validates source changes accumulated on the default branch; manual dispatch supports release preparation and immediate diagnosis.

Source-only PRs no longer prove Nix sandbox compatibility or Rust 1.92 behavior. Local tests remain required, and Nix-specific source failures can surface on the next scheduled/manual run. Dependency and packaging PRs intentionally retain the slower Nix checks. Both read-only validation workflows cancel superseded runs, including master; publishing workflows are unchanged.

Scope ceiling: at most 180 changed workflow lines; no application changes or new dependencies. Validation: `actionlint .github/workflows/ci.yml .github/workflows/nix.yml` and `git diff --check` both exited 0. Workflow diff totals 73 changed lines (13 additions, 60 deletions).
