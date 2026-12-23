#!/bin/bash
# Slow suite in release mode, from any worktree. Every result is appended to slow.log with its commit.
# Usage: slow.sh [NAME-FILTER]
set -uo pipefail
ROOT="${PALLAS_ROOT:?set PALLAS_ROOT to the folder that holds pallas/, refs/, wt/ and scratch/}"
cd "$(git rev-parse --show-toplevel)/blood"
exec 8>"$ROOT/refs/slow.lock"; flock 8
start=$(date +%s)
dirty=$([ -z "$(git status --porcelain)" ] || echo "+dirty")
args=(--all-reaching --tag slow --release --timeout 3600); [ $# -gt 0 ] && args+=(-k "$1")
out=$(blood test "${args[@]}" 2>&1); rc=$?
echo "$out" | tail -30
echo "$(date -u +%FT%TZ) $(git rev-parse --short HEAD)$dirty filter='${1:-}' exit=$rc secs=$(( $(date +%s) - start )) $(echo "$out" | grep -oE 'listed=.*' | tail -1)" | tee -a "$ROOT/refs/slow.log"
exit $rc
