# pallas_vrf

ECVRF-ED25519-SHA512-Elligator2, the verifiable random function of Cardano block headers. Pallas has
none; this is an addition.

- `Proof03`, 80 bytes, IETF draft-irtf-cfrg-vrf-03: cardano-base's `PraosVRF`.
- `Proof13`, 128 bytes, draft-13 in batch-compatible form (the points U and V instead of the
  challenge): cardano-base's `PraosBatchCompatVRF`. No era uses it.

**Unaudited. Do not protect real keys with it.** Verification is variable time over public data;
proving is constant time in the key.

## By era

| Eras | Protocol | Proofs in a header | Input | Leader value | Nonce contribution |
|---|---|---|---|---|---|
| Shelley, Allegra, Mary, Alonzo | TPraos | two draft-03 | `tpraos_input(.Nonce, ..)`, `tpraos_input(.Leader, ..)` | the leader proof's 64 bytes, out of 2^512 | Blake2b-256 of the nonce proof's 64 bytes |
| Babbage, Conway | Praos | one draft-03 | `praos_input(..)` | `praos_leader_value`: Blake2b-256("L" and the output), out of 2^256 | Blake2b-256 of `praos_nonce_value`, itself Blake2b-256("N" and the output) |
| Dijkstra (testnets) | Praos2 | as Praos | as Praos | as Praos | as Praos |

`praos_input` is Blake2b-256(slot as 8 bytes big endian, epoch nonce). `tpraos_input` xors that with
Blake2b-256 of the number 0 (nonce) or 1 (leader), also 8 bytes big endian. A neutral epoch nonce adds
no bytes. In all eras the output written in the header must equal the proven one: `verify_certified`.

Sources, cardano-ledger 03f4706: `Cardano/Protocol/Crypto.hs:48` (one `VRF StandardCrypto` for all eras);
`TPraos/BlockHeader.hs:408-468` (`seedEta`, `seedL`, `mkSeed`, `bnonce`); `TPraos/Rules/Overlay.hs:164` (`vrfChecks`);
`Praos/VRF.hs:64-121`. ouroboros-consensus d4cf4c9: `Shelley/HFEras.hs:48-60` (protocol of each era);
`Protocol/PolyPraos.hs:976` (`doValidateVRFSignature`).

Outside this package but tied to it: under TPraos the slots of the overlay schedule (while d > 0) skip the leader check
but not the proofs (`Overlay.hs`). For counters and the nonce window see H-51 and H-53 in `HISTORY.md`.

Confirmed on real headers with their epoch nonce:

- TPraos: mainnet Shelley slots 4563840 and 4691580 (epoch 208, whose nonce is the Shelley genesis hash) and
  16233605 (epoch 235), and Mary slot 26681693 (epoch 259, the one with extra entropy).
- Praos: mainnet Babbage slot 129124527, Conway slots 135551406 and 135747596, and four preprod Conway headers
  across an epoch boundary.

For Allegra, Alonzo and Dijkstra no nonce was at hand: there only the declared output was checked against its proof, as
on all 63 blocks of `test_data` and the 1782 Babbage blocks of its chunks.

## Where the node's C code is not the draft

This package accepts exactly what cardano-base f871acf does. Against draft-03 that means:

1. **Points with a small-order component.** The draft computes `sB - cY` and `sH - c Gamma`. The node multiplies by the
   integer L - c (`vrf03/verify.c:86`), which is not the same when Y or Gamma has a component of order 2, 4 or 8. Some such
   proofs pass here and fail under the draft, and the other way round. Only the key's owner can make one, and its output is the
   honest one, as the cofactor is cleared.
2. **s of L or more** is refused; draft-03 says nothing, draft-13 refuses it.
3. **x = 0 with the sign bit set** is read as a point in Gamma; RFC 8032 refuses it. It matters to `to_output` only: nobody
   can make a proof with such a Gamma for a key that is not of small order.
4. Small-order keys are always refused, a check the drafts leave to the application.

### Historical behaviour: the libsodium fork before 2023

cardano-node told builders to use libsodium fork 66f017f1 up to 1.35.7 and dbb48cc from 8.0.0 (`install.md` at each tag).
The first is Algorand's code, and it differs on points 1 and 2: it subtracts as the draft says, and reduces s mod L instead of
refusing it. Of our 407 draft-03 cases, built to find this, the two disagree on 75: 45 only the old one takes, 30 only the
new one.

We follow the new one for all of history. Today's node validates the whole chain with it, so a block that only the
old code accepts cannot be on a chain today's nodes sync. That is an inference: we did not scan the chain. Such a proof has to be
made on purpose, by a pool, against its own block. `vectors/verify.txt` keeps both verdicts.

## Evidence

- All 14 vectors of cardano-base, both drafts, with every check its own suite makes.
- The IETF draft-13 examples 10 to 12: challenge and response.
- cardano-base's C code, built by `oracle/vrf/build.sh` and driven by `oracle/vrf/generate.py`: 862 verifications (every byte of a
  proof and key corrupted, all small-order and non-canonical points, forged proofs for small-order keys, small-order components),
  436 proof-to-hash, 415 hashes to the curve, 42 proofs byte for byte.
- 107 headers of the Haskell node's generator, proving the 103 sound ones again.

`vectors/headers`: `haskell.json` and the preprod headers with their nonces are test data of Amaru
(github.com/pragma-org/amaru 2a85eab), the mainnet headers and nonces of gouroboros (github.com/blinklabs-io/gouroboros
70b3269), both Apache-2.0. The headers themselves are chain data.
