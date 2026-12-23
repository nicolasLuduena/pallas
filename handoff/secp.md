# Handoff: secp (pallas_secp256k1, pallas_digest, pallas_wallet)

## State
- Last commit: see `git log -1` on `wip/secp` (this file's commit). Before it: `b1e4020` (wallet),
  then a commit adding `blood/oracle/secp256k1/mutate.py`.
- `blood check` passes (run just before this handoff).
- `blood test pkg/secp256k1 pkg/digest pkg/wallet`: 34 picked, 34 passed, 0 failed (run just now).
  The full `land.sh` run with `--all-reaching` was **not** run on the last two commits.
- Already on `blood-rewrite`: `18d9379` secp256k1, `257787e` digest, `1a1c7f6` the stronger
  secp tests (all three went through `land.sh`).

## Ready to land
- `b1e4020` feat(blood/wallet), plus the mutate.py commit and this handoff (which sits outside
  `blood/`, so land.sh's "only blood/ may change" check will refuse it: land the two blood
  commits without it, or drop the file first). The wallet run was killed at the land lock,
  never at a test.

## Broken or half done
Nothing is broken. Not done, by design, with the reasons in `blood/pkg/wallet/PORTING.md`:
- wallet: bech32 `xprv`/`xpub` (`examples/wallet/src/hd.rs` `to_bech32`/`from_bech32`), the
  `PrivateKey` enum, `wrapper.rs` (Argon2d + ChaCha20-Poly1305 key encryption), the BIP-39 seed
  (`to_seed`, needs full NFKD), other languages, Byron/Ledger/Trezor master keys.
- secp256k1: signing, recovery and DER (only verification was asked for).

## Next steps
1. Land `b1e4020` and the mutate.py commit (`/home/claude/refs/land.sh` or its local equivalent).
2. If wanted: `pallas.wallet` bech32 of `XPrv`/`XPub` with `pallas_bech32` (HRP `xprv`, `xpub`),
   porting `bech32_roundtrip`.
3. If wanted: `wrapper.rs` with `std.crypto.argon2` (check that std has Argon2d; Pallas uses
   cryptoxide's argon2d, 2500 iterations) and `std.crypto.chacha20_poly1305_*`; take vectors from a
   Rust oracle with cryptoxide 0.4.4.
4. The audit: `python3 oracle/secp256k1/mutate.py [secp256k1|digest|wallet]` from `blood/`.

## Decisions and why
- `verify_ecdsa`/`verify_schnorr` return `bool fails { Error }`: a failure is the builtin's
  evaluation error, `false` is a script-visible false. The error order is key, signature, hash, as
  in plutus-core `Crypto/Secp256k1.hs`. ECDSA r or s at or above n is an error (libsecp256k1
  `signature_parse_compact`), a Schnorr one is `false`. High s is `false`.
- 65-byte keys are an error, though amaru-uplc (Pallas' Plutus machine) accepts them:
  `pkg/secp256k1/DEVIATIONS.md` gives the sources.
- Montgomery arithmetic over 4×u64 for p and n, Jacobian points, a 4-bit window double
  multiplication, variable time (verification only; documented). The ECDSA check compares
  X with r·Z² and (r+n)·Z² to avoid an inversion. The point at infinity has x = 0, so a missing
  infinity check would be caught by the "sums at infinity" vectors.
- Keccak-256 is `std.crypto.keccak256` (public, 0x01 padding). RIPEMD-160 is written here.
- Wallet: the master key is `pallas.crypto.bip32.XPrv.from_icarus` (agent crypto), so the wallet
  has no PBKDF2 of its own. Phrases are read exactly as the Rust `bip39` 2.2.2 crate reads them:
  NFKD, then Unicode white space, then the count, words and checksum. Rather than a full NFKD,
  `nfkd.blood` lists the 578 code points whose NFKD form is all a–z or contains white space; every
  other non-ASCII code point gives an unknown word either way. Words are packed into u64 and found
  by a full constant-time scan, without heap copies.

## Traps
- `try f()` refuses a call with two failure types; `catch` arms must name the type
  (`Error.WordCount(n)`), not `.WordCount`; catch arms must all give the call's type, so use a
  helper that `return`s from inside the arms.
- A linear value (`XPrv`) inside `try`/`Result` is `linear_not_consumed`: catch and `wipe()`.
- `std.text.split_whitespace` is ASCII only; `std.num.parse_u64` takes no `0x`.
- `[u64; N]` is not `std.crypto.Wipe`: use `std.mem.volatile_zero_slice`.
- Removing `Copy` from the 96-byte `Point` breaks `[INFINITY; 16]`; the lint is only advice.
- land.sh waits up to 25 minutes on a shared lock; give a background run more than an hour.
- The Wycheproof DER files need strict DER parsing to r‖s (in the oracle); the suite allows high s
  outside `sha256_bitcoin`, and the tests check that this is the only place verdicts differ.

## Unverified
- Behaviour against libsecp256k1 is established by vectors (about 9,000 cases, counts pinned
  per file in `secp256k1_tests.blood`), not by proof. The surviving mutants are argued
  equivalent in each README (no input short of a discrete log or a hash preimage), not proven.
- Whether any protocol version changes these builtins: plutus-core uses `_semvar` for both, so
  no change was found; when the builtins are available is up to the Plutus machine.
- Timing claims (constant-time word scan) were not measured.
