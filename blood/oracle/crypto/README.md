# Oracles for pallas_crypto

Run everything from the `blood/` folder. Nothing here is part of the port.

| Output in `pkg/crypto/vectors/` | Made by |
|---|---|
| `curve25519.txt` | `python3 oracle/crypto/curve25519.py`, on the textbook arithmetic of `edwards.py` |
| `ed25519_verdicts.txt` | the pipeline below: cases, then two C verifiers, then Pallas |
| `ed25519_sign.txt` | `cargo run --manifest-path oracle/crypto/Cargo.toml -- sign` |
| `bip32_rust.txt` | `cargo run --manifest-path oracle/crypto/Cargo.toml -- bip32`, from the crate `ed25519-bip32` |
| `bip32_published.txt` | `python3 oracle/crypto/bip32_published.py <cardano-crypto> <CIPs>` |
| `rolling_nonce.txt` | copied from `pallas-crypto/src/nonce/mod.rs` |

```sh
python3 oracle/crypto/ed25519_cases.py ed25519_test.json \
  | ./verdicts \
  | cargo run --manifest-path oracle/crypto/Cargo.toml -- verify > pkg/crypto/vectors/ed25519_verdicts.txt
```

Sources, with the versions used:

- `ed25519_test.json`: `testvectors_v1/ed25519_test.json` of https://github.com/C2SP/wycheproof at
  `cb2308fa39a7451e03405ef4796d62dc9924d82d` (Apache-2.0). All 210 tests are used.
- C2SP CCTV and ed25519-speccheck vectors: from `pallas-crypto/tests/data/`, with their notices there.
- libsodium: https://github.com/input-output-hk/libsodium at `dbb48cce5429cb6585c9034f002568964f1ce567`,
  the revision in cardano-base's `flake.lock`. `./configure --disable-shared && make`.
- donna: `cbits/` of https://github.com/kazu-yamamoto/crypton at the tags `cryptonite-v0.27` and
  `crypton-v1.1.5`. `verdicts` stops if the two ever disagree; they do not on these cases.

- `bip32_published.py` reads https://github.com/IntersectMBO/cardano-crypto at
  `ac2e12a471b735ad80949bcbf0f6f634e5dbef77` and https://github.com/cardano-foundation/CIPs.

`verdicts` is `verdicts.c` linked with `libsodium.a` and, from each of the two trees,
`cbits/ed25519/ed25519.c` and `cbits/*_sha512.c` (include paths `cbits` and `cbits/ed25519`).
