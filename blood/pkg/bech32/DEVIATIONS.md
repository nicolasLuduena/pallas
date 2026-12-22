# Differences from Pallas v1.5.2

Pallas encodes with crate `bech32` 0.9 in `pallas-bech32` and 0.11.1 in `pallas-addresses`.

| Pallas | Here | Source | Test |
|---|---|---|---|
| `bech32` 0.11.1 `decode` drops the last 5-bit group's spare bits without looking at them, so many strings decode to one value | `InvalidPadding` when spare bits are not zero or number five or more | BIP-173, "Bech32 address decoding": more than 4 padding bits or non-zero padding must be refused | `decode agrees with the bech32 crate`, rows marked `padding` |
| `bech32` 0.11.1 refuses strings over 1023 characters (`primitives/mod.rs`, `CODE_LENGTH`) | No limit in `decode` | CIP-19, "User-facing Encoding": Cardano sets no length limit | same test, rows marked `length` |
| `KEYS`, `HASHES` and `MISCELLANEOUS` are structs with private fields, unreadable outside the crate | One public constant per prefix, plus `all()` | Blood API | `cip5_tests.blood` |
| Lists 53 prefixes | Lists the 88 distinct prefixes CIP-5 has now, deprecated ones included | CIP-5 | `prefixes match the CIP-5 tables` |
| `AssetFingerprint::from_parts` hashes the hex of both parts joined, so an odd split between them is accepted | Each part must be whole bytes | CIP-14: the message is `policyId \| assetName`, two byte strings | `CIP-14 vectors` |
