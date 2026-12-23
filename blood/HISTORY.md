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
- At all nine mainnet forks we sampled, the last blocks of the old version already say the new one, and
  the first Allegra blocks say 4.0 (`vectors/mainnet_forks.tsv`).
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
  <https://cardano.org/hardforks/>, which lists all twelve epochs. Update proposals in mainnet blocks
  confirm 5 to 8: targets 289, 297, 364 and 393, each in force one epoch later.
- A Haskell node agrees: at every fork from Allegra on, the last blocks before the slot are of the old
  era and the first after it of the new one (`vectors/mainnet_forks.tsv`). It cannot show the versions
  that change no era (6, 8, 10 and 11).
- Preprod eras, from a Haskell node's `eraSummaries` (Ogmios, December 2026): Shelley at epoch 4 (slot
  86400), Allegra 5 (518400), Mary 6 (950400), Alonzo 7 (1382400), Babbage 12 (3542400), Conway 163
  (68774400). Within them, PV 6 from epoch 9 (2246400), 8 from 51 (20390400), 10 from 181 (76550400)
  and 11 from 294 (125366400), from an indexer built on Pallas. The votes for 10 and 11 are on chain
  (`ccb27f6b...` and `79fb4bac...`, in `vectors/preprod.tsv`). We did not see the updates to 6 and 8:
  those two epochs are **unconfirmed**.
- Preview: Alonzo from slot 0, Babbage at epoch 3 (slot 259200), Conway at 646 (55814400), from amaru
  `era_history.rs`; 8.0 from epoch 22 and 10.0 from 743, from comments in Dolos and gouroboros; 11 from 8
  May 2026 (computed: epoch 1291). All **unconfirmed**.
- No testnet table is in `quirks`.
- Port: `MAINNET_HARD_FORKS`, `mainnet_major_at`. Pallas has none of this.
- Status: mainnet and the preprod eras confirmed.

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
- Seen: `015bad08...7516`, 78 bytes instead of 57 (fixture in `pallas-addresses`, Pallas #420). It is
  output 0 of mainnet transaction `369826b2...`, slot 39249764, in Mary (`vectors/mainnet.tsv`).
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
- Seen: `alonzo27.block`, slot 48844559 of the retired testnet, a 219-byte pointer address
  (Pallas #178). All three numbers are 2^64 - 1 in their low 64 bits, and they end with the address.
- Source: ledger `Address.hs:795-808`, `:893-902`, `Credential.hs:262-279`, e9a8eab79.
- Port: `read_legacy_pointer_part`, `normalize_pointer`, `pointer_may_overflow`.
- Pallas: **wrong**. `varuint::read` returns `u64::MAX` as soon as the value passes 64 bits, in the
  middle of the number, and reads the next part from there. Its comment says the node does this; the
  node does not. Dolos needs a hard-coded pointer because of it (section 9). Running 1.5.2 on an address
  with slot 2^85 + 20095460, transaction 2, certificate 0 gives exactly that pointer.
- Status: confirmed in the source and against that block, except for what a 2021 node showed to a
  Plutus script for such a pointer. Today's code normalises during decoding. The Haskell team replays
  preview, preprod and mainnet, not the retired testnet.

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
- Before Dijkstra a repeated pointer keeps the last entry, in either form, and its units count once in
  the budget and in the fee. gouroboros reports two on preview: the block at slot 12924758, and
  transaction `3ace3bc7f4c5...` at slot 12925989, with one minting pointer six times. Adding up all
  six units exceeds the transaction limit. We do not have either block.
- Pallas: **wrong**, `check_tx_ex_units` adds up every entry of a list (`conway.rs:538`, `babbage.rs:421`,
  `alonzo.rs:370`).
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
- V3 had 251 values at Chang and moved to 297 through governance: mainnet with `b2a591ac...` (slot
  139262228), in force from epoch 526 (slot 141868800), and preprod with `b52f0228...` (slot 75143783),
  from epoch 180. The two lists are identical. A node at PV 11 reports 332, 332 and 350 values.
- Pallas: phase 2 never reads the cost models. `eval_tx` takes only the version from the parameters and
  `amaru-uplc` uses its built-in costs, so CPU units are wrong whenever the chain's differ. For mainnet
  transaction `c9628b37...` (PV 7) it gives 566181866 steps against 798084752 in the transaction.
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
- The `n` of an n-of-k native script is a signed 64-bit integer. Zero and below always hold. Preprod
  has `[3, -1, [...]]` in block 5184855 (slot 133902219, `8ddb2e96...`, in gouroboros'
  `native_script_nofk_test.go`). Source: ledger `Allegra/Scripts.hs:511`. Pallas agrees.
- Nesting is limited only by the size of the transaction: 5383 levels of native script in
  `preprod-5183974.block`, 16053 levels of metadata in `preview-4821137.block`.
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
- Pallas: **wrong**, always open (`to_plutus_data.rs:885`).
- Pinned on mainnet: transaction `c9628b37...` (slot 74541081, Babbage, PV 7, `vectors/mainnet.tsv` with
  its parents) runs V1 scripts with an upper bound only. Input 1 uses 2700455 memory in the transaction.
  Pallas computes 2701557 as it is, and exactly 2700455 once the bound is closed.
- Status: confirmed.

### H-34 Free variables, and `case` on builtins
- Below PV 12 the scope check ignores what is inside `constr` and `case` (e25e32341). `case` on
  builtin constants needs PV 11, on `Data` PV 12 and Plutus Core 1.2.0.
- Source: plutus `Common/Eval.hs:131-151`, `Check/Scope.hs`. Port:
  `scope_check_skips_constr_and_case`, `case_on_builtin_is_available`, `case_on_data_is_available`.
- Status: confirmed.

### H-35 Semantics variants
- Which variant applies depends on language and PV: table in `semantics_variant`. What differs:
  `consByteString` wraps modulo 256 in V1 and V2 and fails in V3; from PV 11 the size of a string is
  its UTF-8 length divided by 4, no longer its number of characters; arguments get limits (H-39).
- The *shape* of some cost functions changes with the variant, not only the coefficients. Every other
  function keeps its shape from A to E:

  | Function | A | B | C | D | E |
  |---|---|---|---|---|---|
  | `multiplyInteger` CPU | added sizes | multiplied sizes | as B | as B | as B |
  | `divideInteger`, `modInteger` CPU, sizes above the diagonal | constant | constant | constant | a model of its own | a model of its own |
  | the four division builtins, CPU below the diagonal | multiplied sizes | multiplied sizes | quadratic in both | multiplied sizes | quadratic in both |
  | `modInteger`, `remainderInteger` memory | subtracted sizes | subtracted sizes | linear in y | `linear_in_y2` | linear in y |
  | `verifyEd25519Signature` CPU | linear in z, the signature | linear in y, the message | as B | as B | as B |

  The costs of the machine's own steps differ between A and the rest only.
- Source: plutus `plutus-core/cost-model/data/builtinCostModel{A,B,C,D,E}.json`. The uplc package has to port
  these files per variant.
- Status: confirmed.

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

### H-39 Builtins that refuse large arguments
- Rule: builtins on integers and byte strings take any size the budget can pay for.
- Really: from PV 11, in every language, evaluation fails when
  - an integer argument of the seven arithmetic builtins, `lessThanInteger` or `lessThanEqualsInteger`
    is outside -2^262143 to 2^262143 - 1. The same for the integer of `consByteString` in V1 and V2.
    `equalsInteger` has no limit;
  - a byte string argument is longer than 65536 bytes, in the 26 builtins of
    `byte_string_argument_limit`, or longer than 4096 bytes in `writeBits`;
  - the tag given to `constrData` is outside 0 to 2^64 - 1;
  - a BLS `scalarMul` scalar is wider than 512 bytes;
  - the distance for `shiftByteString` or `rotateByteString` is outside a signed 64-bit integer.
- Added in plutus 6ce5fe508 (1 May 2026, release 1.63.0.0), for variants D and E only, which are PV 11.
  b0393e61e (2 December 2026) made all but the integer ones apply at every version. It does not say
  that the chains were replayed. Below 11 we keep what the nodes did then: no limit. In the current
  source the integer limits do not reach PV 12.
- Source: plutus `Default/Builtins.hs:1102-1290, :2538`, `Default/Universe/Cardano.hs`,
  `Crypto/BLS12_381/Bounds.hs`. Port: `integer_arguments_are_bounded`, `byte_string_argument_limit`,
  `constr_data_tag_must_fit_u64`, `bls_scalar_is_bounded`, `shift_distance_must_fit_i64`.
- Pallas: `amaru-uplc` 0.1.0 has no such check. A newer amaru refuses an oversized `constrData` tag at
  every version and says so (`runtime.rs:367`).
- Status: confirmed in the source. No transaction on chain that depends on it is known.

### H-3B The cost models on chain are not the ones in the sources
- Rule: the default cost model in the Plutus sources is what scripts cost.
- Really: the models voted in for PV 11 (V1 and V2 with 332 values, V3 with 350) have the numbers of plutus
  1.63.0.0. The sources have since raised `insertCoin`, `unionValue`, `unValueData` and `scaleValue`, and the
  conformance suite expects the raised ones. Always price with the protocol parameters in force.
- Source: preprod transactions `3e1b4d54...` (PV 11) and `b52f0228...` (V3 with 297 values, PV 10), committed in
  `pkg/uplc/vectors/chain-cost-models.tsv`; plutus `cost-model/data/builtinCostModel{D,E}.json` at 1.63.0.0
  and at ec30ff5. Port: `Context.new` against `Context.with_shipped_costs`.
- Pallas: **wrong at every version**: it evaluates with numbers built into `amaru-uplc`.
- Status: confirmed on preprod. Mainnet has lists of the same lengths; their values were not compared.

### H-3A Ed25519 in scripts
- `verifyEd25519Signature` used `ed25519-donna` in V1 and V2 below PV 9 (variant A) and libsodium
  otherwise, until plutus 7cc069b3f (February 2025) moved everything to libsodium. The commit does not
  say why that is safe.
- Status: **unconfirmed** whether any signature on chain gets a different answer from the two. We use
  one verifier.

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
- A pool that registers again in or after the epoch it retired in pays the deposit again. gouroboros
  gives preview pool `864295fcb8da8782...`: registered at slot 16988057, retiring at epoch 197,
  registered again at slot 17020890. Needs the pool's retirement epoch, not only its registration.
- Status: confirmed in the source; the preview case is a lead we could not check.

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
  byte longer than its fee size. The size limit uses the same number: gouroboros gives preview
  transaction `ddd3f6b502c45d7c9f60f75c79148b70c0bae6e238aafafa1d24e9b7ed228d85` (slot 27745494), at
  exactly the limit of 16384, and 16385 with the flag.
- Pallas has two answers. `MultiEraTx::size` in traverse is right (`conway7.tx`, #692). In
  `pallas-validate`, `get_babbage_tx_size` and `get_conway_tx_size` count the flag, one byte too many,
  and `get_alonzo_comp_tx_size` leaves out the array header and the null, one or two bytes too few.
  Running the first and the second on `conway7.tx` gives 3396 and 3397.
- The value-size limit is 4000 in Allegra and Mary, fixed in the code (`Allegra/Rules/Utxo.hs:257`),
  and a parameter later. It measures the value *re-encoded* by the ledger, not the bytes on the wire,
  and that encoding switches to indefinite maps above 23 entries (`Encoder.hs:392-440`).
- Mary's minimum output uses `coinSize = 0`, a known mistake frozen in place (`Mary/TxOut.hs:66`).
- One byte matters: preprod transaction `96ae78f7...` (block `b2c00c16...`) has an output whose value
  re-encodes to exactly the limit of 5000. amaru computed 5001 and refused it.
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

### H-54 Leader election
- TPraos (Shelley to Alonzo) has two VRF proofs in the header, one for the leader check and one for the
  nonce, and while the decentralisation parameter is above 0 some slots belong to the genesis
  delegates. Praos (Babbage on) has one proof: the leader value is the hash of `"L"` and its output,
  the nonce contribution the double hash of `"N"` and its output.
- Source: ledger `cardano-protocol/.../Praos/VRF.hs:97-134`, `TPraos/BHeader.hs`, `TPraos/Rules/Overlay.hs`.
- Status: confirmed. Affects the headers of hardano and any leader check.

### H-55 Checkpoints
- A node can be configured with block hashes it must see at given heights ("lightweight
  checkpointing"). They are in configuration files, not in the source, and only refuse other chains.
- Status: confirmed that the mechanism exists; the files are not reachable from here. Not relevant to
  Pallas, which selects no chain.

## 7. Conway

The predicates for this section hold for versions 9 to 11. Dijkstra (12) is still in development: it
keeps the DELEG gates, but drops the DRep requirement on withdrawals (`Dijkstra/Rules/Ledger.hs:553`)
and lets a withdrawal take part of the balance unless an older Plutus version is involved
(`Dijkstra/Rules/Entities.hs`).

### H-60 Plutus V3 did not see certificate deposits at PV 9
- For certificates 7 and 8 the context says `Nothing` at PV 9 and the amount from PV 10. "Exercised on
  Mainnet, therefore this conditional translation can never be removed" (#4863).
- Source: ledger `Conway/TxInfo.hs:567-596`. Port: `plutus_v3_omits_cert_deposit`.
- Pallas: **wrong from PV 10**: it omits the amount at every version (`to_plutus_data.rs:716, :732`). It
  also cannot build the context for the redeemer of certificate 7 itself (`UnsupportedCertificateType`).
- Pinned on preprod at PV 10 (epoch 235, `vectors/preprod.tsv`), by running Pallas 1.5.2 as it is and
  with the deposit put in. With it, memory and steps equal the budget in the transaction:

  | Transaction | Redeemer | On chain, and with the deposit | Without |
  |---|---|---|---|
  | `3c54488c...` | cert 1 | 451146, 111405278 | 445214, 110012726 |
  | `2d29ea19...` | cert 0 | 386914, 95359905 | 378016, 93271077 |
  | `3c5a20a7...` | cert 1 | 544506, 134620809 | 538574, 133228257 |
  | `3c5a20a7...` | cert 2 | 556968, 137741205 | 551036, 136348653 |

- The PV 9 side rests on the source and on the ledger team's word that mainnet exercised it. The block
  hash in #4863, `b289955269c5e3ee...`, is neither a block nor a transaction to our indexer.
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
| 63 | withdrawal from a key account needs a DRep delegation | PV 10 and 11 | `Conway/Rules/Ledger.hs:401` |
| 64 | vote delegation needs a registered DRep | PV 10 on | `Conway/Rules/Deleg.hs:228` |
| 65 | proposals limited to parameter change, hard fork and info; DReps vote on info only; return and treasury accounts need not exist | PV 9 only | `Conway/Rules/Gov.hs:380-520` |
| 66 | `coinsPerUTxOByte = 0` proposable at PV 9 only; `nOpt = 0` below PV 11 | | `Conway/PParams.hs:950-954` |
| 67 | DRep thresholds count as 0, a too-small committee still votes, silent pools abstain | PV 9 only | `Governance/Internal.hs:473, :525`, `Ratify.hs:219` |
| 68 | DRep expiry at registration ignores dormant epochs | PV 9 only | `Conway/Rules/GovCert.hs:289` |
| 69 | votes of unelected committee members refused | PV 11 on | `Conway/Rules/Gov.hs:478` |
| 70 | clearer errors for wrong deposits, wrong script data hash | PV 11 on | `Deleg.hs:208`, `Alonzo/Rules/Utxow.hs:296` |
| 71 | a VRF key may belong to one pool only; existing ones counted at the fork | PV 11 on | `Shelley/Rules/Pool.hs:254`, `HardFork.hs:110` |

At PV 9 every parameter may be proposed, the governance ones too: preview transaction
`2841a581076167a0662f1b4f1a38bcc8eff386f9ce45c33ae33b1fe8289de210` (slot 62103362) changes the DRep
deposit. gouroboros has its bytes.

A proposal's return account may be registered by the same transaction, since GOV sees the state after
the certificates (`Conway/Rules/Ledger.hs:421`). gouroboros #2386 names preview transaction
`89e26414e949af4e2b60d422727a5e2bbf2242276345ccf14802576a20faf135`.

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

### H-82 Byron updates
- An adopted Byron update waits for enough endorsements and then 4k slots, not 2k as the spec had
  (ledger issue 1288). A delegate may sign at most 22% of any window of k blocks (consensus
  `Byron/Node.hs:179`). Preprod went through this:
  its two Byron updates apply at epochs 1 and 3 (section 9).
- Status: confirmed, out of scope (Pallas has no Byron update rules).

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

### H-91 The restarts of January 2023
- Half of the mainnet nodes restarted on 22 January 2023, near block 8300569. The cause was a bug in
  the node's structure for multi-assets that depended on the order of insertions and deletions. Node
  1.35.5 fixed it. No block was accepted or refused by mistake as far as the reports say, so there is
  nothing to reproduce.
- Source: <https://updates.cardano.intersectmbo.org/2023-04-17-ledger>. Status: confirmed, not relevant.

## 9. Dolos

Dolos follows the chain with Pallas, and hard-codes what it cannot derive. Each item is one of:
(a) an exception on the chain, (b) a value that follows from chain state, (c) a matter of its API.
**There is no (a)**: nothing in Dolos is an exception the ledger makes for one block or transaction.
So none of it is behaviour in `quirks`. Paths are under `dolos/crates/`.

| Item | Class | Where it really comes from |
|---|---|---|
| `cardano/src/hacks.rs` `pointers`, rows with a credential | b | the registration certificate at (slot, transaction, certificate) |
| the same, rows with `None` | b | no certificate there; also every slot above 2^32 or index above 2^16, which the ledger turns into 0, 0, 0 (H-11) |
| the same, `(18446744073709551615, 1221092, 2)` | b | Pallas's overflow bug (H-11). It is slot 20095460, transaction 2, certificate 0, the pointer in another row with the same credential: 1221092 is the slot's low 21 bits. Pallas turns such an address into exactly this triple; the address on chain is not at hand |
| the default for an unknown pointer | b | the same rule as the `None` rows |
| `pre_conway_updates`, Shelley and later | b | H-47: the target epoch in the update, plus a quorum of 5 of 7 |
| the same, preprod Byron (rows for epochs 1 and 3) | b | H-82 |
| the same, preview `edb991bb...` | b | 3 of 7 keys, so it never applied. Dolos moves it onto an identical update at epoch 8 |
| `pv9_drep_delegs` | b | H-61: keep the delegator set of each DRep as the ledger did |
| `cardano/src/roll/hacks`: V3 cost models | b | an enacted parameter change (H-28), and dead code: no module declares these files. The three lists are identical and equal, value for value, to the votes `b2a591ac...` on mainnet and `b52f0228...` on preprod. The mainnet slot, 141868807, is the first block of epoch 526, where the change took effect. The preprod slot, 80870419, is not: the change held from epoch 180, slot 76118400. Preview (63590427) is unconfirmed |
| `cardano/src/eras.rs` `era_table`: Byron length per network | b | the genesis files, and the hard fork that ended Byron |
| the Allegra boundary deletes vouchers (dolos 521b3e25) | b | H-45, a ledger rule |
| UTxO cost divided by 8 at Babbage | b | H-47, a ledger rule |
| `minibf/src/hacks/genesis_block.rs`, `genesis_tx.rs`, the three genesis hashes | c | Blockfrost shows the genesis funds as a block and as transactions. The chain has neither |
| `minibf/src/hacks/null_active_stake.rs` | c | Blockfrost lacks the stake of preprod epochs 13 to 28; the ledger has it |

What we checked of the (b) rows, against the blocks in `dolos/crates/cardano/test_data/mainnet` and our
fixtures: the target epoch equals the Dolos row for `51fa3779...` (289), `8230f33c...` and `3abda97c...`
(364), `a83f479c...` and `62c3c131...` (393) and `8fd8ea3d...` (242). In
the 14 other mainnet updates we have, Shelley and later, the target is the epoch of submission, which is
why Dolos needs no row for them. All
seven pointers of mainnet and preprod with a credential are plain registrations of that credential: slots
4495800, 20095460, 53004562, 78312587 and 156960568 on mainnet, 10612742 and 70549345 on preprod. The two
preprod pointers without one have no block at their slot. The remaining rows of `pre_conway_updates`, the
preview pointers and the 57 rows of
`pv9_drep_delegs` (51 mainnet and 5 preview accounts cleared, 1 preview account kept) are **not
verified by us**: the blocks are not reachable. We therefore offer no table of them.

## 10. The fixtures and why they exist

Many of the fixtures in `test_data/` are blocks Pallas once failed on. "Testnet" is the old public
testnet (magic 1097911063), which today's Haskell replays do not cover.

| Fixture | Pallas | Why |
|---|---|---|
| `alonzo9` (mainnet) | 859ba26 | Plutus data encoding |
| `alonzo10` | #17 | Shelley-era block without the list of invalid transactions |
| `alonzo11` (mainnet) | #18 | parameter update |
| `alonzo12` (testnet) | #19 | several scripts in auxiliary data |
| `alonzo13`, `alonzo17` (mainnet) | #20, #67 | extra entropy set, then neutral (H-48) |
| `alonzo14` (testnet) | #38 | execution units above 32 bits; empty multi-assets (H-25) |
| `alonzo15`, `alonzo16` (mainnet) | #64, #66 | MIR certificate, update in Shelley |
| `alonzo18` (testnet) | #70 | indefinite map in auxiliary data |
| `alonzo19`, `alonzo20`, `alonzo23` (testnet) | #73, #75, #143 | negative metadata integers, bignums, chunked bytes in data |
| `alonzo21` (mainnet) | #92 | integers with longer heads than needed (H-29) |
| `alonzo22` (testnet) | #110 | bodies must be hashed as they came |
| `alonzo26.header` (preview) | #164 | first block, no previous hash (H-04) |
| `alonzo27` (testnet) | #178 | pointer overflow (H-11) |
| `babbage4`, `babbage5` (testnet) | #167, #168 | updates with one cost model only, and with 64-bit costs |
| `babbage6` to `babbage8` | #196, #202, #216 | indefinite maps, wide integers and bignums in data |
| `babbage9` (mainnet) | #221 | an inline datum is hashed as it came |
| `babbage10` | #268 | rational with a 64-bit numerator |
| `byron5` to `byron7` | #61, #62, #69 | update payload, SSC payload, address attribute outside the CDDL (H-15) |
| `genesis.block` | #57 | a Byron boundary block (H-50) |
| `conway1`, `conway2` (early test networks) | #421, #424 | set tag, a draft of the Conway format |
| `conway3`, `conway4` (early test networks) | #462, #473 | parameters at their extremes; a cost model of two values (H-28) |
| `conway7.tx` | #692 | size without the validity flag (H-49) |
| `conway8` (preview) | #713 | the 56-byte pool id (H-90) |
| `conway9.tx`, `datum-only.tx` | #763, #712 | script data hash with several languages, and with datums only (H-37) |
| `conway-v11` (mainnet) | #853 | version 11; repeated witnesses (H-22) |
| `duplicateinput.tx` | #257 | an input listed twice (H-20) |
| `u5c1` (mainnet) | #487 | redeemers point into sorted inputs |
| `scriptwit.tx`, `v2script.plutus` | #188, #182 | script hashes |
| `preprod-5183974`, `preview-4821137` | #802, #845 | nesting depth (H-29) |

`conway5` (#799) is from a development network. The remaining fixtures came with a feature, not a
failure. None of the blocks above needs an exception by hash or slot: each follows from the rules of
its version.

## 11. Chain data we need and cannot reach

We could look up mainnet and preprod transactions, through an indexer and Ogmios, but not preview, and
no header or whole block bytes. We looked up single points only; "search" marks a case with no known
point. A dash is a value no source gave.

| Network | Slot | Hash | What it would settle |
|---|---|---|---|
| preview | 12925989 | tx `3ace3bc7f4c5...` (only this much is published) | repeated redeemers (H-24) |
| preview | 12924758 | - | the same |
| preview | 27745494 | tx `ddd3f6b502c45d7c9f60f75c79148b70c0bae6e238aafafa1d24e9b7ed228d85` | size limit (H-49) |
| preview | 96972032 | block `8c21f437fde62128f7dde93f9efc5c6ba7a19b88fe73e1d23cc5e5c6730ed78f` | whether it is on the chain today (H-90) |
| preview | 16988057, 17020890 | pool `864295fcb8da8782...` | second pool deposit (H-46) |
| preview | - | tx `89e26414e949af4e2b60d422727a5e2bbf2242276345ccf14802576a20faf135` | return account registered in the same transaction |
| mainnet | - | search: an output to the overlong pointer Dolos lists | the bytes behind it (H-11) |
| mainnet | 133660800 to 146620799 | block `b289955269c5e3eec0d8d0e0f2a59ceec0ff97856a190dced351a299f10f8663` per ledger #4863, not known to our indexer; else search for a V3 transaction with certificate 7 or 8 | deposits at PV 9 (H-60) |
| mainnet | 39916800 to 72316799 | search: a script transaction with a Byron input or output | contexts (H-36) |
| mainnet | - | tx `deab9ef3...de8a56` (only this much is published) | `serialiseData` (H-36) |
| mainnet | 133870962 and others | the 32 deregistrations in Dolos's `pv9_drep_delegs` | stale delegations (H-61) |
| mainnet | November 21, 2025 | the malformed transaction; no hash published | H-90 |
| mainnet | before 133660800 | a pool certificate with a relay address longer than 4 or 16 bytes, if any | H-27 |
| preview | - | the updates and votes for versions 7 to 11 | H-03 |
| preprod | before 2246400, before 20390400 | search: the updates to versions 6 and 8 | H-03 |

Reachable, and useful to other packages: gouroboros has preview transaction `7e329839...294081d` with
its parents (`ledger/common/script/repro_test.go`, a V3 script using secp256k1), mainnet Byron blocks at
slots 21601 to 21603, 30240 and 129601 (`ledger/byron/sscstate_real_test.go`), preprod Byron update
blocks at slots 2163 and 43211 (`update_proposal_real_test.go`), and preprod block 5184855; amaru has
mainnet transaction `74558bb6...` with its inputs.

## 12. What is still unconfirmed

Behaviour in `quirks` does not depend on any of these.

- Preview's hard forks, and the epochs of versions 6 and 8 on preprod (H-03).
- Relays with bytes to spare (H-27).
- V3 scripts with Plutus Core 1.0.0 before October 2025 (H-31).
- Whether a chain signature separates the two Ed25519 implementations (H-3A).
- The argument limits of PV 11 below that version (H-39): the two versions of the source differ, and no
  transaction is known that would tell.
- Which side won on preview in November 2025, and whether preprod saw such a transaction at all: no
  source mentions it, and we did not search for it (H-90).
- Everything specific to the retired testnet, beyond the fixtures we have.
- `cardano-sl`, the node before 2020, was not read. Byron entries rest on the later Haskell ledger, which
  replays Byron.
- Private networks: "safe to remove" says nothing about them.
