# pallas_kes

Key evolving signatures: the sum composition of Malkin, Micciancio and Miner over Ed25519 and
Blake2b-256, plain (`SumSig`, in Cardano block headers) and compact (`CompactSig`, used by no era).

**Unaudited. Do not protect real keys with it.**

```blood
let seed: [u8; 32] = [7; 32]
let (sk, pk) = pallas.kes.SecretKey.keygen(pallas.kes.CARDANO_DEPTH, mut seed)?
let sig = sk.sign("message")
sig.verify(0, pk, "message")?
sk.update()?
sk.wipe()
```

- One implementation takes the depth, 0 to 7, as a value. Every constructor checks it.
- `SecretKey` is linear: the compiler makes every path end in `wipe`. `update` overwrites the leaf
  seed and zeroes the seed it grew from.
- To load a key written by cardano-base or cardano-cli, append its period as four big-endian bytes
  (zeros for a new key) and call `SecretKey.from_bytes`.
- A 32-byte seed from the system: `std.crypto.ed25519_keygen()`.

## What stays out of reach

Memory is not locked. A trap skips cleanup. Registers and spill slots are the compiler's business.
Key generation, update and signing branch on the period and depth, never on secret bytes.

## In a header

The period to verify at is `slot / slotsPerKESPeriod - c0`, with `c0` from the operational
certificate. `slotsPerKESPeriod` is 129600 on mainnet, preprod and preview. The rules are the same in
every era since Shelley (`KES StandardCrypto`, `Cardano/Protocol/Crypto.hs:47` in cardano-ledger), and so is
the signed text: the header body as it is on the wire. Header validation must also check
`c0 <= period` and `period < c0 + maxKESEvo` (62 on mainnet, so the last two of the 64 periods never count).

## Evidence

- All 14 of the Haskell keys and signatures Pallas ships, `vectors/*.bin`.
- Rust Pallas, `vectors/pallas.txt` from `oracle/kes`: 62 keys and signatures over depths 1 to 7, 604
  verifications, good and spoiled.
- libsodium's verdict on 926 Ed25519 edge cases, as leaves on either side of both constructions.
- 1845 real blocks: 63 in `test_data`, Shelley to Dijkstra, and the 1782 of its immutable chunks.
- 107 headers from the Haskell node's generator, 31 of them spoiled where KES sees it.
