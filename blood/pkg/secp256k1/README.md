# pallas_secp256k1

ECDSA and BIP-340 Schnorr verification over secp256k1 in pure Blood, with the outcomes of the
Plutus builtins `verifyEcdsaSecp256k1Signature` and `verifySchnorrSecp256k1Signature` (CIP-49).

**Unaudited.** Verification only, and variable time: it branches and indexes tables on its
inputs, which are public. It must never see a secret.

```blood
pallas.secp256k1.verify_ecdsa(key, hash, sig)?   // 33, 32 and 64 bytes
pallas.secp256k1.verify_schnorr(key, msg, sig)?  // 32, any and 64 bytes
```

Failing with `Error` (`PublicKey`, `Signature`, `MessageHash`, checked in that order) is the
builtin's evaluation failure, which a script observes as an error; `false` is a well-formed
signature that does not verify. They follow cardano-base (`EcdsaSecp256k1.hs`,
`SchnorrSecp256k1.hs`) over libsecp256k1:

| Input | ECDSA | Schnorr |
|---|---|---|
| wrong length of key, signature or hash | error | error (any message length is fine) |
| key x not below p, not on the curve, prefix not 02 or 03 | error | error |
| 65-byte key, plain or hybrid | error | error (wrong length) |
| r or s not below n | error | `false` (r must also be below p) |
| r or s zero | `false` | `false`, unless the equation holds |
| s above n / 2 | `false` | allowed |

No protocol version changes these semantics (`toBuiltinMeaning _semvar` in plutus-core's
`Default/Builtins.hs`); when the builtins are available is the Plutus machine's business.

## Tests

`vectors/` comes from `oracle/secp256k1`, which calls libsecp256k1 through the Rust `secp256k1`
crate 0.30 (the one amaru-uplc uses) the way cardano-base does, and checks each source's own
verdict. Each file's counts of true, false and error are pinned in the test:

| File | Source | true | false | error |
|---|---|---|---|---|
| `conformance.txt` | plutus-conformance, all 48 cases | 18 | 14 | 16 |
| `bip340.txt` | BIP-340 CSV, all 19 | 9 | 8 | 2 |
| `wycheproof_*.txt` | all 11 secp256k1 ECDSA files of C2SP/wycheproof `cb2308fa`, 4,654 cases | 1,317 | 1,153 | 2,184 |
| `edges.txt` | r, s and x at 0..12, n - 1..n + 1, p - 3..p + 1, n / 2, 2^256 - 1; every key prefix; sums at infinity; 65-byte keys | 4 | 949 | 580 |
| `random.txt` | 300 signatures over random and small keys, each with one mutation | 300 | 196 | 104 |
| `bitflips.txt` | every bit of key, message and signature flipped, both schemes | 0 | 1,805 | 251 |

A Wycheproof signature in DER becomes r || s when it is strict DER with halves of at most 32
bytes; otherwise it is passed as it stands and fails on length. The suite's verdict differs from
ours only where it accepts a high s outside Bitcoin's file, and the tests check that this is
the only reason. A separate test passes every wrong length from 0 to 199 bytes for each
argument and requires an error (or, for a Schnorr message, a plain `false`).

## Mutants that survive

A mutation run (`if`s and constants in all three files) left these, each with no input that
tells it apart short of a discrete logarithm or a hash preimage:

- ECDSA `r == 0` returns `false`: without it, u1 G would need x = 0 or x = n.
- ECDSA `s == 0` returns `false`: without it, 1 / s is 0 and the sum is infinity, which is `false`.
- Schnorr `r < p` and `s < n`: an out-of-range value acts as r - p or s - n, which a signer
  could only use by finding a nonce with x below 2^33 or grinding s below 2^129.
- Schnorr reduces the challenge mod n: unreduced, it differs only for a hash of n or more
  (probability 2^-128).
