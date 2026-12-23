#!/bin/bash
# Run from a worktree with everything committed: rebase onto blood-rewrite, verify, fast-forward the branch.
set -euo pipefail
ROOT="${PALLAS_ROOT:?set PALLAS_ROOT to the folder that holds pallas/, refs/, wt/ and scratch/}"
cd "$(git rev-parse --show-toplevel)"
[ -z "$(git status --porcelain)" ] || { echo "commit first"; git status --short; exit 1; }
exec 9>"$ROOT/refs/land.lock"; flock -w 1500 9 || { echo "lock timeout"; exit 1; }
base=$(git rev-parse refs/heads/blood-rewrite)
git rebase "$base" || { echo "rebase conflict: fix it, 'git rebase --continue', rerun"; exit 1; }
[ "$(git rev-parse HEAD)" != "$base" ] || { echo "nothing to land"; exit 0; }
if git diff --name-only "$base" HEAD | grep -v '^blood/'; then echo "only blood/ may change"; exit 1; fi
cd blood
blood pkg fetch >/dev/null
out=$(blood check 2>&1) || { echo "$out" | tail -40; echo "CHECK FAILED, not landed"; exit 1; }
out=$(timeout 1200 blood test --all-reaching --skip-tag slow 2>&1) || { echo "$out" | tail -60; echo "TESTS FAILED, not landed"; exit 1; }
sum=$(echo "$out" | grep -oE 'listed=.*' | tail -1); echo "$sum"
echo "$sum" | grep -q 'failed=0 skipped=0 refused=0' || { echo "$out" | tail -60; echo "NOT CLEAN (failed, skipped or refused tests), not landed"; exit 1; }
slow=$(git diff "$base" HEAD -- . | grep -cE '^\+.*@tag\("slow"\)' || true)
[ "$slow" = 0 ] || echo "note: $slow new slow test(s); run slow.sh and put its output in your report"
git update-ref refs/heads/blood-rewrite HEAD "$base"
echo "landed $(git rev-parse --short HEAD)"
