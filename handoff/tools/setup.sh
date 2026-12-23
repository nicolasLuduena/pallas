#!/bin/bash
# Fetch the reference sources at the commits this port was checked against, and lay out the work folder.
# Usage: PALLAS_ROOT=/path/to/folder setup.sh        ($PALLAS_ROOT/pallas must already be the clone)
set -euo pipefail
ROOT="${PALLAS_ROOT:?set PALLAS_ROOT to the folder that holds pallas/, refs/, wt/ and scratch/}"
[ -d "$ROOT/pallas/.git" ] || { echo "clone the fork to $ROOT/pallas first"; exit 1; }
mkdir -p "$ROOT"/{refs/crates,wt,scratch}; cd "$ROOT/refs"
get() { [ -d "$1/.git" ] && return 0; echo "$1"; mkdir "$1"; git -C "$1" init -q; git -C "$1" remote add origin "$2"
  git -C "$1" fetch -q --depth 1 --filter=blob:limit=2m origin "$3" && git -C "$1" checkout -q FETCH_HEAD; }
get cardano-ledger https://github.com/IntersectMBO/cardano-ledger 03f4706cd892013701c859ac433aad9de1c017b0
get plutus https://github.com/IntersectMBO/plutus ec30ff5d83cb64ad07e9e83c2e66405887953f80
get ouroboros-network https://github.com/IntersectMBO/ouroboros-network 9ab031737294234d46656eed750c9a8159abc93a
get ouroboros-consensus https://github.com/IntersectMBO/ouroboros-consensus d4cf4c91c16f2a191c0b055f6b8a1770a266a58f
get cardano-base https://github.com/IntersectMBO/cardano-base f871acfedffd707f8cc4d14d683bf5e70140c495
get CIPs https://github.com/cardano-foundation/CIPs f5edbd86a704225b7782cf172bec9e90e385dd11
get spec https://github.com/utxorpc/spec 6971a1e23d05fb949e223d4c1030f15d2fbe1498
get dolos https://github.com/txpipe/dolos 95e947fd93ad7fe26111598e9f14c7de327ee404
get amaru https://github.com/pragma-org/amaru 2a85eab3966244aff150baa248b73ff2a4fdf29c
get gouroboros https://github.com/blinklabs-io/gouroboros 70b3269e9b8a061e9034f26c1610949008f33d7e
get formal-ledger-specifications https://github.com/IntersectMBO/formal-ledger-specifications 15b60af624de190ad6c27841377a31dd227d0ec6
get blood https://github.com/anomalyco/blood 021e3302e3bb1f4f415061eff9b15635bac7048b
[ -d crates/amaru-uplc-0.1.0 ] || curl -fsSL https://static.crates.io/crates/amaru-uplc/amaru-uplc-0.1.0.crate | tar xz -C crates
cp -n "$ROOT/pallas/handoff/external-runs.md" . 2>/dev/null || true
python3 -m venv venv && ./venv/bin/pip install -q cbor2 'websockets>=15'
echo "done. Run chain.py with $ROOT/refs/venv/bin/python"
