#!/usr/bin/env bash
# A nonzero test result is expected until issue #70 is fixed.
set -euo pipefail
repo_root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
repro_dir=$(mktemp -d "${TMPDIR:-/tmp}/mermaid-issue70.XXXXXX")
trap 'rm -rf "$repro_dir"' EXIT
mkdir "$repro_dir/tests"
cp "$repo_root/docs/issues/70-reproduction.rs" "$repro_dir/tests/arrow_approaches.rs"
python3 - "$repo_root" "$repro_dir" <<'PY'
import json
from pathlib import Path
import sys
repo, output = map(Path, sys.argv[1:])
manifest = '[package]\nname = "issue70-reproduction"\nversion = "0.0.0"\nedition = "2024"\n\n[dev-dependencies]\n'
manifest += 'mermaid-text = { path = ' + json.dumps(str(repo / 'crates/mermaid-text'), ensure_ascii=False) + ' }\n'
(output / 'Cargo.toml').write_text(manifest)
PY
cargo test --manifest-path "$repro_dir/Cargo.toml" --test arrow_approaches
