# pallas_crypto

Hashes, Ed25519, BIP32-Ed25519 key trees and nonces: the port of the Rust crate `pallas-crypto`.

**Unaudited, not for production.** The curve arithmetic here and the hashes in Blood's standard library
have been tested against other implementations, not reviewed by a cryptographer.

| File | Namespace | Holds |
|---|---|---|
| `hash.blood` | `pallas.crypto` | `Hash20`, `Hash28`, `Hash32`: hex, JSON, CBOR |
| `hasher.blood` | `pallas.crypto` | `Hasher160`, `Hasher224`, `Hasher256`: streaming, `hash`, `hash_tagged`, `hash_cbor` |
| `nonce.blood` | `pallas.crypto` | `generate_rolling_nonce`, `generate_epoch_nonce` |
| `memsec.blood` | `pallas.crypto` | `memeq`, `memcmp` |
| `ed25519.blood` | `pallas.crypto.ed25519` | `PublicKey`, `Signature`, `SecretKey`, `SecretKeyExtended` |
| `bip32.blood` | `pallas.crypto.bip32` | `XPrv`, `XPub`: Icarus master keys and child derivation |
| `curve25519.blood` | `pallas.crypto.curve25519` | `Fe`, `Scalar`, `Point`, for algorithms such as the VRF |

`PORTING.md` maps every Rust item, `DEVIATIONS.md` lists where we differ from Pallas and why, and
`oracle/crypto/README.md` says how each vector file was made.

## Which verification to use

| Signature | Call |
|---|---|
| Anything in a Byron block: witnesses, redeem witnesses, delegation, updates, votes, block signatures | `verify_byron` |
| Everything since Shelley: key and bootstrap witnesses, operational certificates, the Plutus builtin | `verify` |

There is no permissive default as in Pallas: its `verify_strict` is our `verify`.

## Secrets

`SecretKey`, `SecretKeyExtended` and `XPrv` are linear: every path must end in `wipe`, or the compiler
refuses the program. In the source, code that touches secrets has no secret-dependent branch or index, see
`curve25519.blood` for how. What remains:

- Nobody has inspected the machine code or measured its timing.
- Copies of field elements and points that the compiler spills to the stack are not all wiped.
- `memcmp` branches on its result.
- `mul_base` is a plain windowed multiplication, slower than the table-based one in `std`.
