#!/usr/bin/env bash
# tests-pass — pipeline oracle: the full test suite must pass.
# Invoked as `tests-pass <artifact-path>`; the artifact path is advisory —
# the repo-wide suite is the real verification (narrow suite already ran
# inside the step). Exit 0 = pass, non-zero = fail (reasons on stderr).
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || pwd)"

if command -v cargo >/dev/null 2>&1 && [ -f Cargo.toml ]; then
    cargo test --all --quiet 2>&1 | tail -20
    # cargo test exit status propagates via pipefail above
else
    echo "no cargo project — nothing to test" >&2
    exit 1
fi
