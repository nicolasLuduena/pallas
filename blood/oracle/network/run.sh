#!/bin/sh
# Regenerates ../../pkg/network/vectors/messages.txt, and lists on stderr where Rust Pallas and the
# reference codecs disagree. Then validates ../../pkg/network/vectors/cddl_samples.txt, which holds
# what `samples_tests.blood` writes, against the CDDL of the three repositories given.
# Needs CARGO_TARGET_DIR set to a folder outside the repository.
#
#   run.sh OUROBOROS_NETWORK CARDANO_BLUEPRINT CIPS
set -eu
here="$(cd "$(dirname "$0")" && pwd)"
vectors="$here/../../pkg/network/vectors"
schemas="$CARGO_TARGET_DIR/network-schemas"
cd "$here"
cargo run -q | python3 -I model.py > "$vectors/messages.txt"
python3 -I schemas.py "$1" "$2" "$3" "$schemas"
cd ../network_cddl
cargo run -q -- "$schemas" < "$vectors/cddl_samples.txt"
