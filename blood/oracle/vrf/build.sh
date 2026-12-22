#!/bin/bash
# Builds node.so (cardano-base's cbits on the libsodium it uses) and old.so (the libsodium fork
# cardano-node used before 8.0.0) for generate.py.
#
# usage: build.sh CARDANO_BASE LIBSODIUM_NEW LIBSODIUM_OLD OUT_DIR
#   CARDANO_BASE   checkout of IntersectMBO/cardano-base
#   LIBSODIUM_NEW  checkout of IntersectMBO/libsodium, branch iquerejeta/vrf_batchverify
#   LIBSODIUM_OLD  the same at 66f017f1, branch tdammers/rebased-vrf
set -euo pipefail
cbits=$1/cardano-crypto-praos/cbits
new=$2/src/libsodium
old=$3/src/libsodium
out=$4
flags=(-shared -fPIC -O2 -w -DCONFIGURED=1 -DNATIVE_LITTLE_ENDIAN=1 -DHAVE_TI_MODE=1 -DDEV_MODE=1 -DHAVE_SYS_RANDOM_H -DHAVE_GETRANDOM)
for d in "$new" "$old"; do cp "$2/builds/msvc/version.h" "$d/include/sodium/version.h"; done
sources() {
    find "$1" -name '*.c' | grep -E 'crypto_(core/ed25519|hash|sign|verify|vrf|generichash|scalarmult|core/(h?salsa|h?chacha)|stream|onetimeauth)/|randombytes|sodium/'
}
gcc "${flags[@]}" -I"$old/include" -I"$old/include/sodium" -o "$out/old.so" $(sources "$old")
gcc "${flags[@]}" -I"$new/include" -I"$new/include/sodium" -I"$cbits" -Wl,--allow-multiple-definition \
    -o "$out/node.so" $(find "$cbits" -name '*.c') $(sources "$new" | grep -v crypto_vrf/)
