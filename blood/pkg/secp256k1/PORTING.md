# Porting record

Pallas has no secp256k1 code of its own. Its Plutus machine, `amaru-uplc` 0.1.0 (a dependency
of `pallas-validate` with `phase2`), calls the `secp256k1` crate. This package replaces those
calls; the ledger's behaviour is that of cardano-base.

| Rust | Item | Status |
|---|---|---|
| amaru-uplc `src/machine/runtime.rs` | `VerifyEcdsaSecp256k1Signature` | replaced by `verify_ecdsa`; see `DEVIATIONS.md` for 65-byte keys |
| amaru-uplc `src/machine/runtime.rs` | `VerifySchnorrSecp256k1Signature` | replaced by `verify_schnorr` |
| amaru-uplc | conformance tests for both builtins | ported: `vectors/conformance.txt` |
| `secp256k1` crate | signing, key generation, recovery, DER | not ported: verification only was asked for, and nothing in Pallas signs with secp256k1 |
