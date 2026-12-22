# pallas_secp256k1

ECDSA and BIP-340 Schnorr verification over secp256k1 in pure Blood, with the outcomes of the
Plutus builtins `verifyEcdsaSecp256k1Signature` and `verifySchnorrSecp256k1Signature` (CIP-49).

**Unaudited.** Verification only, and variable time: it must never see a secret.

```blood
pallas.secp256k1.verify_ecdsa(key, hash, sig)?   // 33, 32 and 64 bytes
pallas.secp256k1.verify_schnorr(key, msg, sig)?  // 32, any and 64 bytes
```

Failing with `Error` is the builtin's evaluation failure; `false` is a well-formed signature that
does not verify. They follow cardano-base and libsecp256k1:

| Input | ECDSA | Schnorr |
|---|---|---|
| wrong length of key, signature or hash | error | error |
| key not on the curve, x not below p, prefix not 02 or 03 | error | error |
| r or s out of range | error | `false` |
| r or s zero | `false` | `false`, unless the equation holds |
| s above n / 2 | `false` | allowed |

`vectors/` comes from `oracle/secp256k1`: the Plutus conformance cases, BIP-340's CSV, Wycheproof
(raw signatures, and Bitcoin's DER ones), and 600 random and mutated signatures. Outcomes are those
of libsecp256k1 through the Rust `secp256k1` crate, checked against each source's own verdict.
