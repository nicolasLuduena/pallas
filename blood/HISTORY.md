# What really happened

The written rules (CDDL, specs, today's Haskell) are not a full description of the chain. This is the
catalogue of the places where they differ from what nodes did, with a source for each. Behaviour the
port needs is in `pkg/quirks` (`pallas.quirks`); a comment there points back here by number.

How to read an entry:

- **Status** is `confirmed` (read in the source, or seen in chain data in `test_data/`), `unconfirmed`
  (a lead; must not change behaviour), or `out of scope` (real, but Pallas does not model it).
- **PV** is the major protocol version in the ledger's current parameters.
- Sources: `ledger` = cardano-ledger 03f4706, `consensus` = ouroboros-consensus d4cf4c9, `plutus` =
  ec30ff5, `base` = cardano-base f871acf, `dolos` = 95e947f, `gouroboros` = 70b3269. A bare 9-digit
  hash is a cardano-ledger commit. Haskell paths are shortened to `Era/Module.hs`.
- **Pallas** says what the Rust 1.5.2 does.

"Safe to remove" below always means the same thing: the Haskell team replayed the public chains
without the old code path and got the same ledger state. That proves no block on those chains needs
it. It says nothing about private networks.

## 1. Which version applies

### H-01 The header's version is not the ledger's version
- Rule as often written: "the block's protocol version".
- Really: the version in a header is what the producer's node supports. It runs ahead of a fork.
  Mainnet, slot 39469314 (epoch 288, a Mary block) says 5.0, two epochs before Alonzo; slot 71853908
  (Alonzo) says 7.2; `alonzo16.block` (slot 16233605, Shelley) says 3.0; `conway5.block` is a Conway
  block that says 12.0. Rules take the version from the ledger's parameters.
- Affects: validate, traverse, uplc. Do not derive PV from a header. `mainnet_major_at(slot)` gives it
  for mainnet.
- Pallas: `MultiEraHeader`/`MultiEraBlock` expose no PV; `pallas-validate` takes it from the
  parameters it is given. Correct.
- Status: confirmed (chain data; dolos `test_data/mainnet/update_proposal_blocks`).

### H-02 Decoders run at the first version of the era
- Rule: `ifDecoderVersionAtLeast n` looks like a protocol version gate.
- Really: consensus decodes blocks and transactions with `eraDecoder @era`, that is `eraProtVerLow`:
  Byron 1, Shelley 2, Allegra 3, Mary 4, Alonzo 5, Babbage 7, Conway 9, Dijkstra 12. A gate at 10 or
  11 would never fire on a block; a gate at 9 covers all of Conway.
- One consequence: nested values follow the block. Reference scripts and inline datums in an output
  are decoded with the version of the block that holds them.
- Source: consensus `Shelley/Ledger/Block.hs:357`, `:384`, `Mempool.hs:327`; ledger
  `Internal/Definition/Era.hs:87-141`.
- Port: `decoder_version`. Decoders take an era, validators take a PV.
- Status: confirmed.

### H-03 When versions changed
- Mainnet: PV 0 at slot 0, 1 at 3801600 (epoch 176), 2 at 4492800 (208), 3 at 16588800 (236), 4 at
  23068800 (251), 5 at 39916800 (290), 6 at 43372800 (298), 7 at 72316800 (365), 8 at 84844800 (394),
  9 at 133660800 (507), 10 at 146620800 (537), 11 at 192844800 (644, 18 July 2026).
- Byron spans PV 0 and 1 (786d0863c).
- Source: cardano-ledger wiki "First Block of Each Era"; PV 11 from
  <https://intersectmbo.org/news/cardano-upgrade-van-rossem-hard-fork> and
  <https://cardano.org/hardforks/>. Update proposals in mainnet blocks confirm 5 to 8: targets 289,
  297, 364 and 393, each in force one epoch later.
- Preprod: Byron to epoch 4 (slot 86400), Shelley, Allegra (5), Mary (6), Alonzo (7, slot 1382400),
  Babbage (12, slot 3542400), Conway (163, slot 68774400). Preview: Alonzo from slot 0, Babbage at
  epoch 3 (slot 259200), Conway at epoch 646 (slot 55814400). From amaru `era_history.rs`, not checked
  against a Haskell source: **unconfirmed**, not in `quirks`. The announcement dates PV 11 to 8 May
  2026 on preview and 10 June 2026 on preprod (computed: epochs 1291 and 294). The slots of PV 6, 8
  and 10 on the testnets are not known to us.
- Port: `MAINNET_HARD_FORKS`, `mainnet_major_at`. Pallas has none of this.
- Status: mainnet confirmed.

### H-04 Networks that did not start in Byron
- Preview's Shelley genesis starts at 6.0 and its first block is Alonzo with no previous hash
  (`alonzo26.header`, Pallas #164). A null previous hash is legal in any Shelley-based header.
- Status: confirmed (`preview-shelley-genesis.json`, fixture).

### H-05 Headers from the future
- Rule at PV 9 and up (`BBODY`): the header's major may be at most the next major.
- Really: added in February 2026 (e828c781a) and applied on mainnet only since 146fe56d0, because
  testnets produce blocks from much newer nodes. Before that release no node checked it.
- The older "obsolete node" check (consensus `EnvelopeChecks.hs`) depends on the node's release.
- Source: ledger `Conway/Rules/Bbody.hs:278-300`. Affects: nothing in Pallas (no block rules).
- Status: confirmed, out of scope.

## 2. Addresses

### H-10 Bytes after an address
- Rule: an address is exactly its header, hashes and pointer.
- Really: before Babbage anything after it was dropped, and the output is stored without it. The
  transaction hash still covers the original bytes. From Babbage on it is refused in every output,
  the old array form included, though outputs created earlier can still be spent. Byron addresses
  never had this: they are decoded to the end.
- Seen: `015bad08...7516`, 78 bytes instead of 57 (fixture in `pallas-addresses`, Pallas #420).
- Source: ledger `Address.hs:467-509`, 8bcc6144e.
- Port: `address_may_have_trailing_bytes`. Affects addresses, traverse, validate (size of the address
  as stored).
- Pallas: accepts trailing bytes in every era and drops them.
- Status: confirmed.

### H-11 Pointers that overflow
- Rule: a pointer is a slot, a transaction index and a certificate index.
- Really: before Conway each part was read as a 64-bit number of unlimited length: bits above 64 are
  shifted out and reading goes on to the byte without the high bit. A slot above 32 bits, or an index
  above 16, turns the *whole* pointer into 0, 0, 0. From Conway such an address is refused in new
  outputs; the ones in the ledger state were rewritten at the fork (5fe9e9e02).
- Seen: `alonzo27.block`, slot 48844559, a 230-byte pointer address (Pallas #178).
- Source: ledger `Address.hs:795-808`, `:893-902`, `Credential.hs:262-279`, e9a8eab79.
- Port: `read_legacy_pointer_part`, `normalize_pointer`, `pointer_may_overflow`.
- Pallas: **wrong**. `varuint::read` returns `u64::MAX` as soon as the value passes 64 bits, in the
  middle of the number, and reads the next part from there. Its comment says the node does this; the
  node does not. Dolos needs a hard-coded pointer because of it (section 9).
- Status: confirmed, except for what a 2021 node showed to a Plutus script for such a pointer. Today's
  code normalises during decoding, and the chains replay.

### H-12 Unused header bits
- Bits 1 to 3 of a Shelley address header must be 0, so network ids other than 0 and 1 are refused in
  every era. Source: ledger `Address.hs:540`, `:694`. Reward accounts likewise (`:935`).
- Pallas: accepts them as `Network::Other`. Affects addresses.
- Status: confirmed.

### H-14 Pointer addresses lost their stake at Conway
- Rule: a pointer address delegates to the account registered by the certificate it names.
- Really: only below PV 9. From Conway a pointer output counts for no stake at all.
- Source: ledger `Conway/State/Stake.hs:98-125`, 10aa2441a. Port: `pointer_addresses_carry_stake`.
- Pallas has no stake calculation. Status: confirmed.

### H-15 Byron address attributes
- Attribute 1 is the derivation path and 2 the network magic; both are CBOR inside a byte string. Other
  keys are kept as unparsed bytes and allowed below 128 bytes in all. The CDDL lacks the last case
  (Pallas #69, `byron7.block`). Shelley to Conway limit the attributes of a Byron address in an output
  to 64 bytes. Mainnet addresses carry no magic.
- Source: ledger byron `Common/AddrAttributes.hs`, `UTxO/Validation.hs:247-296`.
- Status: confirmed.

## 3. Decoding

Gates are per era (H-02). "Seen" lists fixtures that exercise the lenient side.

### H-20 Sets
- Byron: tag 258 required, elements strictly ascending. Shelley to Babbage: no tag allowed, duplicates
  dropped silently. Conway on: tag optional, duplicates refused.
- So before Conway a body can list an input twice and spend it once: seen in `duplicateinput.tx`
  (Pallas #257). Counting inputs, collateral or signers has to use the set.
- Conway certificates and proposals are ordered sets and refuse duplicates too; earlier certificates
  are a plain list where repeats are legal.
- Source: ledger `Decoder.hs:938-958`, a342b74f5. Port: `set_tag_is_allowed`, `set_refuses_duplicates`.
- Pallas: accepts the tag and duplicates everywhere. Status: confirmed.

### H-21 Maps
- Shelley to Babbage: a repeated key in a withdrawal, multi-asset, update or metadata map means the
  last value. Conway on: refused. Byron: ascending order required.
- A *record* written as a map (transaction body, witness set, parameter update, Babbage output)
  refuses repeated and unknown keys in every era.
- Source: ledger `Decoder.hs:801-815`, `Coders.hs:565-571`, 69f3ab9d3. Port:
  `map_refuses_duplicate_keys`. Status: confirmed.

### H-22 Duplicate witnesses
- Rule from the Conway CDDL: witness fields are non-empty sets.
- Really: key witnesses, native scripts, bootstrap witnesses and datums drop duplicates until Dijkstra.
  Only Plutus scripts refuse them from Conway.
- Seen on mainnet in every era: `shelley1`, `alonzo11`, `alonzo13`, `mary1`, `alonzo9`, `alonzo21`,
  `babbage9` and, at PV 11, `conway-v11.block` (transaction 1 has three copies of one witness).
- Source: ledger `Alonzo/TxWits.hs:339-353, :632-647, :676-697, :758-783`. Port:
  `witnesses_refuse_duplicates`. gouroboros #1853 is the same finding.
- Status: confirmed. A strict decoder here breaks on real blocks.

### H-23 Empty witness fields
- Empty lists were legal before Conway and refused from it. Seen: `alonzo9`, `alonzo21` (native
  scripts), `babbage7`, `u5c1` (datums), `babbage13.tx`.
- In November 2025 the ledger's development branch refused them for old eras as well, until 184d8d2a1
  ("Allow empty lists pre PV9 again"): a warning against tidying this.
- Port: `witness_fields_must_not_be_empty`. Status: confirmed.

### H-24 Redeemers
- Alonzo and Babbage: a list. Conway: a map or the old list, both non-empty. Dijkstra: map only.
- Before Dijkstra a repeated pointer keeps the last entry, in either form. gouroboros #1860 reports a
  preview block with a duplicate spending redeemer.
- Seen: `conway8.block`, `conway1.tx`, `conway2.tx`, `hydra-init.tx` (Conway, list form).
- The wire form matters: the script data hash covers the original bytes.
- Source: ledger `Alonzo/TxWits.hs:558-625`, b57d92c5a. Port: `redeemers_*`. Status: confirmed.

### H-25 Zero quantities and empty multi-assets
- Before Conway a zero quantity and a policy without assets were pruned from the value. No rule and no
  script sees them. Conway refuses them. `[coin, {}]` is legal until Dijkstra.
- Seen: `alonzo14`, `alonzo23`, `alonzo24`, `alonzo27`, `babbage7` (all `[coin, {}]`).
- Source: ledger `Mary/Value.hs:340-369`. Port: `multi_asset_*`.
- Pallas: keeps the zeros and compensates in value equality (#698, #733). **Panics** when such an
  output reaches a script context: `from_alonzo_value` does `expect("0 Ada in output value?")`
  (`script_context.rs:960`).
- Status: confirmed.

### H-26 Metadata strings
- The 64-byte limit starts at Allegra. Shelley accepted any length. The matching soft-fork predicate
  (`validMetadata`, above 2.0) was removed as redundant in 0322bf598.
- Integers must be CBOR major type 0 or 1; bignums are refused in every era.
- Source: ledger `Metadata.hs:155-200`. Port: `metadatum_size_is_limited`. Status: confirmed.

### H-27 Pool URLs, DNS names, metadata hashes and relays
- URL and DNS limit: 64 bytes before Conway, 128 from it (`BaseTypes.hs:677-699`).
- Pool metadata hash: any length up to 4.0, at most 32 bytes above (H-43). It is a byte string, not a
  hash type; `alonzo2` and `babbage10` show four-byte fields in pool certificates, which are IPv4
  addresses.
- Extra bytes after an IPv4 or IPv6 address were accepted before Conway until 613a76a2e (April 2026)
  dropped that for all eras. The commit does not say the chain was replayed.
- Status: limits confirmed. Whether any relay with extra bytes is on chain: **unconfirmed**. Decode
  leniently.

### H-28 Cost models
- Before Conway a cost model decodes only with exactly 166 (V1) or 175 (V2) values. From Conway any
  length and any language number decodes; `conway4.block` holds a V1 model of two values.
- When fewer values are in force than the evaluator knows, each missing one is `maxBound :: Int64`.
  Extra ones are ignored. So a builtin whose costs were never voted in exists but cannot be paid for:
  `integerToByteString` in V2 at PV 10 is the known case (note at `batch4b` in plutus `Versions.hs`).
- V3 had 251 values at Chang; mainnet, preprod and preview moved to 297 through governance, on mainnet
  at epoch 526.
- PV 7 began without a V2 cost model on mainnet: the update that added it was submitted in epoch 365
  (slots 72356855 and 72380857) and applied from 366. In between V2 scripts could not run.
- Source: ledger `Plutus/CostModels.hs:380-446`, plutus `Common/ParamName.hs:88-112`. Port:
  `cost_model_length_is_exact`, `legacy_cost_model_length`, `cost_model_parameter_count`,
  `MISSING_COST_MODEL_PARAMETER`. Affects uplc, validate.
- Status: confirmed.

### H-29 Things every era accepted
- Integers and lengths with longer heads than needed (`alonzo21.block` has one; Pallas #92), and
  indefinite arrays and maps, except where Byron asks for one form.
- Byte strings and text must be definite: hashes, addresses, asset names. The exceptions are Plutus
  data and metadata strings, which may be chunked. Pallas 1.5.2 accepts chunked hashes (#831), the
  ledger does not (`Decoder.hs:356-361`, `PackedBytes.hs`).
- Rationals: `UnitInterval` and its relatives need tag 30 in every era (`BaseTypes.hs:397`).
- Plutus data: every byte string chunk and bignum chunk is at most 64 bytes; tag 102 takes either array
  form and a 64-bit constructor (`PlutusCore/Data.hs:209-300`).
- Status: confirmed.

## 4. Plutus

### H-30 Builtins and languages
- A script that contains a builtin its language does not have yet fails to decode (phase 1), even if it
  would never run it. The table is in `builtin_introduced_in`. Not monotone across languages: V2 got
  `integerToByteString` at PV 10 but BLS only at 11, and secp256k1 came to V2 at 8 and to V1 at 11.
- Two facts were changed retroactively and are safe: `writeBits` was withdrawn (9eba5de59) and
  restored (ec8b99ac3) before PV 10 went live, and the size limits on type headers (32) and `constr`
  fields (1024) now apply at every version because no script on chain exceeds them (bf6917633).
- Source: plutus `Common/Versions.hs`. Status: confirmed.

### H-31 The Plutus Core version is checked late
- A script whose `1.x.0` is not available in its language passes phase 1 and fails phase 2, on purpose
  ("Since long ago this check has been in `mkTermToEvaluate`, which makes it a phase 2 failure").
- 1.1.0 needs PV 11 in V1 and V2. V3 lists 1.0.0 as available only since October 2025 (856319cc2);
  nodes before that failed such scripts in phase 2. If one is on chain with `isValid = false`, today's
  table would disagree: **unconfirmed**, and the chains are replayed with it.
- Source: plutus `Common/Eval.hs:122-128, :329`. Port: `plutus_core_introduced_in`. Status: confirmed.

### H-32 Bytes after a script
- V1 and V2 scripts may be followed by junk inside their byte string; V3 refuses it. The hash covers
  the junk. Source: plutus `SerialisedScript.hs:258-262`. Port: `script_may_have_trailing_bytes`.
- The 64-byte limit on constants was never enforced: broken in V1, and dropped for V2 before Vasil
  (027966819). The comment in the source that says otherwise is stale.
- Status: confirmed.

### H-33 The upper bound of a validity interval
- Rule: the upper bound is exclusive.
- Really: in Alonzo and Babbage an interval with only an upper bound reaches scripts as *closed*
  (`PV1.to`). With both bounds it was always open. From Conway it is open in both cases.
- Source: ledger `Alonzo/Plutus/TxInfo.hs:326-344`, 59fcbea49, 69dbfcdbe. Port:
  `plutus_upper_only_interval_is_closed`.
- Pallas: **wrong**, always open (`to_plutus_data.rs:885`). Status: confirmed.

### H-34 Free variables, and `case` on builtins
- Below PV 12 the scope check ignores what is inside `constr` and `case` (e25e32341). `case` on
  builtin constants needs PV 11, on `Data` PV 12 and Plutus Core 1.2.0.
- Source: plutus `Common/Eval.hs:131-151`, `Check/Scope.hs`. Port:
  `scope_check_skips_constr_and_case`, `case_on_builtin_is_available`, `case_on_data_is_available`.
- Status: confirmed.

### H-35 Semantics variants
- Which variant applies depends on language and PV: table in `semantics_variant`. What differs:
  `consByteString` wraps modulo 256 in V1 and V2 and fails in V3; from PV 11 string builtins are
  charged by bytes; costing shapes differ between A and B (at PV 9).
- Status: confirmed for the table and the first two. The costing differences between variants are the
  uplc package's to port from `ExBudgetingDefaults.hs`.

### H-36 Script contexts
- Alonzo dropped Byron-addressed inputs and outputs from the context; from Babbage they are an error
  (79fb48d14). Kept on purpose (`Alonzo/Plutus/TxInfo.hs:152`).
- V1 and V2 see a zero ada entry in `txInfoMint`, in every era ("Hysterical raisins", `:405`). V3 does
  not.
- V1 and V2 withdrawals are ordered key credentials first, V3 script credentials first. Redeemer
  indexes always use the ledger's order, script first (`Credential.hs:98`, `TxInfo.hs:361`).
- Datums and redeemers reach scripts as rebuilt values, so `serialiseData` gives the canonical form
  and never the bytes on the wire. gouroboros names mainnet transaction `deab9ef3...de8a56`.
- Alonzo at PV 5 translated times to seconds instead of milliseconds. The switch was removed in
  7b125cebd: safe.
- Status: confirmed.

### H-37 The script data hash is not canonical
- The language view of V1 is encoded with its key as a byte string holding CBOR and its value as a byte
  string holding an *indefinite* list. V2 and later use a plain key and a definite list. It is a bug
  from Alonzo that has to stay (b471d655b records it being fixed by accident and restored).
- Keys sort shorter first, which puts V1 last. A language without a cost model is `null`.
- Redeemers and datums are hashed as they appeared on the wire. Without any of redeemers, datums and
  languages there is no hash.
- Source: ledger `Alonzo/PParams.hs:538-598`, `Alonzo/Tx.hs:471-490`. Affects txbuilder, validate.
- Status: confirmed.

### H-38 Forecast of the upper bound
- A transaction with redeemers must have an upper bound the node can turn into a time. Alonzo had to
  accept bounds outside the window (04e535fa1), and today's code extends the last known epoch length
  indefinitely, for all eras (3c602e12b: safe).
- Source: ledger `Alonzo/Rules/Utxo.hs:375-388`. Status: confirmed.

## 5. Rules, Shelley to Babbage

### H-40 to H-44 The `hardfork*` predicates
| # | Gate | Before | From |
|---|---|---|---|
| 40 | PV 3, `hardfork_allegra_aggregated_rewards` | an account got one of its rewards per epoch; 64 accounts were repaid by MIR (errata 17.4, transactions `a01b9fe1...`, `8cab8049...`) | sum of all |
| 41 | PV 5, `hardfork_alonzo_allow_mir_transfer` | a later MIR amount for a credential replaces the earlier; no negatives; no pot transfers | amounts add up |
| 42 | PV 5, `hardfork_alonzo_validate_pool_account_address_net_id` | wrong-network pool reward accounts accepted | refused |
| 43 | above 4.0, `restrict_pool_metadata_hash` | any length | at most 32 bytes |
| 44 | PV 7, `hardfork_babbage_forgo_reward_prefilter` | accounts unregistered when the calculation starts get nothing | the amount goes to the treasury if still unregistered |

Status: confirmed. 40 and 44 are out of scope (no rewards in Pallas). Pallas implements none of them.

Predicates that existed and were removed as safe: script credentials earning rewards (2592ec83a),
Plutus times (7b125cebd), forecast TTL (3c602e12b), the name of the extraneous-script error
(869117ec0), metadata sizes (0322bf598), the place of the withdrawal check (03c202e1c), zero treasury
withdrawals at PV 9 (c2c95f79b, "replayed the preview, preprod and mainnet public chains").

### H-45 AVVM funds removed at Allegra
- Unredeemed Byron vouchers (redeem addresses, type 2) could not be spent in Shelley. At the Allegra
  boundary they were deleted from the UTxO and their ada returned to the reserves.
- No transaction does this. A UTxO set built only from transactions is wrong from epoch 236 on.
  Mainnet only: the testnets have no vouchers.
- Source: errata 17.5; ledger `Shelley/LedgerState/NewEpochState.hs:128-150`; consensus
  `CanHardFork.hs:132`.
- Status: confirmed, out of scope for validation of single transactions; matters to users of configs
  (`genesis_avvm_utxos`).

### H-46 Deposits
- Refunds used to follow the current parameters. Since 546b83dd5 (2022) the amount paid is tracked and
  returned. Rewritten retroactively, because the two parameters never changed on mainnet (errata 17.7).
- Status: confirmed.

### H-47 Parameter updates before Conway
- An update names a target epoch E, needs the same content from 5 of 7 genesis keys (`updateQuorum`),
  and applies at the start of E + 1. Votes may be spread over transactions: Vasil was 5 + 2 at slot
  71853908. An update that breaks `maxTxSize + maxHeaderSize < maxBlockBodySize` is discarded, a rule
  the source itself calls incorrect (`Shelley/Rules/Ppup.hs:231`).
- The parameter for the UTxO cost is per 8-byte word in Alonzo. At Babbage it was divided by 8 and
  rounded down: 34482 became 4310 (97e566c8b).
- Status: confirmed (chain data for targets 289 to 444).

### H-48 Extra entropy
- Mainnet epoch 259 mixed `d982e06fd33e7440b43cefad529b7ecafbaa255e38178ad4189a37e4ce9bf1fa` into its
  nonce. Set by the update in `alonzo13.block` (target 258) and cleared by `alonzo17.block` (target
  259, a neutral nonce, Pallas #67). Derivable from the updates; anything computing nonces needs it.
- Status: confirmed (fixtures).

### H-49 Sizes
- The size a fee is computed from is that of `[body, witnesses, auxiliary data or null]`, without the
  validity flag Alonzo added (`Alonzo/Tx.hs:496`). A transaction taken from the mempool form is one
  byte longer than its fee size.
- The value-size limit is 4000 in Allegra and Mary, fixed in the code (`Allegra/Rules/Utxo.hs:257`),
  and a parameter later. It measures the value *re-encoded* by the ledger, not the bytes on the wire,
  and that encoding switches to indefinite maps above 23 entries (`Encoder.hs:392-440`).
- Mary's minimum output uses `coinSize = 0`, a known mistake frozen in place (`Mary/TxOut.hs:66`).
- The Alonzo limit on collateral inputs was missing from the source between December 2022 and October
  2026 (546b83dd5, da9851595). It was enforced by the nodes of PV 5 and 6. Apply it.
- Status: confirmed.

## 6. Consensus

### H-50 Epoch boundary blocks
- Byron EBBs share the slot of the epoch's first block and the block number of their predecessor, have
  no signature, and hash with the prefix `82 00` (main blocks `82 01`). Mainnet stopped making them
  before Shelley. The body limit for them is 2,000,000 bytes.
- `knownEBBs` in consensus exists for tools that start in the middle of the chain; validation does not
  use it.
- Source: consensus `Byron/EBBs.hs`, `HeaderValidation.hs`; ledger byron `Block/Header.hs:481`,
  `Block/Validation.hs:293`. Status: confirmed.

### H-51 The nonce window
- Spec: the candidate nonce freezes 4k/f slots before the epoch ends. Really 3k/f until Babbage and
  4k/f from Conway (errata 17.3; consensus `Cardano/Node.hs:703`). On mainnet 129600 and 172800 slots.
- The epoch nonce uses the hash of the second-to-last block of the epoch (errata 17.6).
- Status: confirmed, out of scope unless nonces are computed.

### H-52 VRF tie-breaking
- Equal-length chains: from Conway VRF values are compared only for slots at most 5 apart. Applying
  the old rule or the new one never changes the settled chain. Consensus `Protocol/Praos/Common.hs:104`.
- Status: confirmed, out of scope.

### H-53 Operational certificate counters
- TPraos (to Alonzo) accepts any counter not below the last. Praos (from Babbage) also refuses a jump
  of more than one. Source: consensus `PolyPraos.hs:1076-1078`, ledger `TPraos/Rules/OCert.hs:106`.
- Port: `opcert_counter_step_is_bounded`. Status: confirmed.

## 7. Conway

### H-60 Plutus V3 did not see certificate deposits at PV 9
- For certificates 7 and 8 the context says `Nothing` at PV 9 and the amount from PV 10. "Exercised on
  Mainnet, therefore this conditional translation can never be removed" (#4863).
- Source: ledger `Conway/TxInfo.hs:567-596`. Port: `plutus_v3_omits_cert_deposit`.
- Pallas: **wrong from PV 10**: it omits the amount at every version (`to_plutus_data.rs:716, :732`).
- Status: confirmed.

### H-61 Stale DRep delegations
- At PV 9 an account that moved from one DRep to another stayed in the first one's set, and the first
  one's deregistration removed the account's *current* delegation. A move to `AlwaysAbstain` or
  `AlwaysNoConfidence` was handled correctly; the source got that detail wrong until 66b2b8516.
- At the PV 10 boundary all sets are rebuilt from the accounts, and delegations to DReps that do not
  exist are dropped. Nothing on chain records it.
- Source: ledger `Conway/Rules/Deleg.hs:325-380`, `HardFork.hs:73-108`, #4772. Port:
  `preserves_stale_drep_delegations`.
- Status: confirmed, out of scope (Pallas tracks no delegations).

### H-62 Inputs that are also reference inputs
- Allowed in Babbage, refused at PV 9 and 10, allowed again at 11 unless a Plutus V3 context is built.
- Source: ledger `Babbage/Rules/Utxo.hs:204-219`, `Conway/TxInfo.hs:513`. Port:
  `requires_disjoint_reference_inputs`, `plutus_v3_context_requires_disjoint_reference_inputs`.
- Pallas checks it at no version. Status: confirmed.

### H-63 to H-71 Other gates
| # | What | Gate | Source |
|---|---|---|---|
| 63 | withdrawal from a key account needs a DRep delegation | PV 10 on | `Conway/Rules/Ledger.hs:401` |
| 64 | vote delegation needs a registered DRep | PV 10 on | `Conway/Rules/Deleg.hs:228` |
| 65 | proposals limited to parameter change, hard fork and info; DReps vote on info only; return and treasury accounts need not exist | PV 9 only | `Conway/Rules/Gov.hs:380-520` |
| 66 | `coinsPerUTxOByte = 0` proposable at PV 9 only; `nOpt = 0` below PV 11 | | `Conway/PParams.hs:950-954` |
| 67 | DRep thresholds count as 0, a too-small committee still votes, silent pools abstain | PV 9 only | `Governance/Internal.hs:473, :525`, `Ratify.hs:219` |
| 68 | DRep expiry at registration ignores dormant epochs | PV 9 only | `Conway/Rules/GovCert.hs:289` |
| 69 | votes of unelected committee members refused | PV 11 on | `Conway/Rules/Gov.hs:478` |
| 70 | clearer errors for wrong deposits, wrong script data hash | PV 11 on | `Deleg.hs:208`, `Alonzo/Rules/Utxow.hs:296` |
| 71 | a VRF key may belong to one pool only; existing ones counted at the fork | PV 11 on | `Shelley/Rules/Pool.hs:254`, `HardFork.hs:110` |

The per-block limit on reference scripts was measured against the UTxO before the block up to PV 10;
the current source uses the running UTxO for all versions (84ffad368). Pallas checks neither.
Predicates exist in `quirks` for 63, 64, 66, 69, 70 and 71. Status: confirmed; 65, 67 and 68 are out
of scope for Pallas, which has no governance rules.

## 8. Byron and incidents

### H-80 Null update proposals on staging
- An update that changes nothing is invalid, except at slots 969188 and 1915231 of the old staging
  network (magic 633343913). The only per-slot exemption in the whole ledger source.
- Source: ledger byron `Update/Validation/Registration.hs:400-447`. Status: confirmed, out of scope
  (non-public network).

### H-81 Redeem transactions pay no fee
- A transaction whose inputs are all vouchers has a minimum fee of 0. Source: byron
  `UTxO/Validation.hs:197`. Status: confirmed.

### H-90 The November 2025 partition
- What: a stake delegation certificate with a 56-byte pool id, twice the right length. Preview on 20
  November 2025 (`conway8.block`: slot 96972032, block `8c21f437fde62128...`, second transaction),
  mainnet on 21 November.
- Which bytes: node releases with cardano-base 1588e3a (November 2024) read a hash with
  `packBytesMaybe`, which only asked for *at least* the right length, so any CBOR byte string of 28 or
  more bytes (32 or more for a 32-byte hash) decoded to its first 28 (32) bytes. That held for every
  hash in a transaction. Older nodes required the exact length. Shorter strings were always refused.
- Fix: cardano-base 7803478 (20 November 2025, titled "Optimize hash construction"), cardano-crypto-class
  2.2.3.2, node 10.5.2 and 10.5.3. Affected: 10.3.1, 10.4.1, 10.5.1.
- Outcome: on mainnet the chain that refused the transaction won after about 14.5 hours. So exact
  length is the rule for every block that is on mainnet today, and **no leniency is needed**.
- On preview the sources do not say which side won. Dolos follows preview with Pallas 1.5.2 without its
  `relaxed` feature, which could not decode `conway8.block`; that points to the strict side.
- Pallas: strict by default. The `relaxed` feature copies the bug; `conway8.block` is an orphan for
  testing it.
- Sources: <https://intersectmbo.org/news/incident-report-network-partition-analysis-and-resolution-strategy>,
  <https://intersectmbo.org/news/cardano-mainnet-incident-facts-at-a-glance>,
  <https://www.314pool.com/post/cardano-post-mortem-2>, the commits above.
- Status: confirmed for mainnet; the fate of the preview block is **unconfirmed**.
