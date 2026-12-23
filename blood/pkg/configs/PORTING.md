# Porting table: `pallas-configs` 1.5.2

Test files: `D` is `differential_tests.blood`, `S` `shelley_tests`, `A` `alonzo_tests`, `C`
`conway_tests`, `I` `injection_tests`.

## `src/byron.rs`

| Rust | Status | Blood |
|---|---|---|
| `GenesisFile`, `BlockVersionData`, `ProtocolConsts`, `HeavyDelegation`, `VssCert`, `SoftForkRule`, `TxFeePolicy` | ported | same names |
| `BootStakeWeight` | replaced | `u16` |
| `From<SoftForkRule> for (u64, u64, u64)` | missing | read the three fields |
| `from_file` | ported | `from_file`, and `from_json` |
| `GenesisUtxo`, `genesis_avvm_utxos`, `genesis_non_avvm_utxos`, `genesis_utxos` | missing | need `pallas_addresses`, which has not landed; `vectors/utxos.tsv` waits for them |
| `test_preview_json_loads`, `test_mainnet_json_loads` | ported | D "every field but the relays equals what Rust Pallas reads, in all 15 genesis files" |
| `test_preview_non_avvm_utxos`, `test_mainnet_avvm_utxos` | missing | with the functions above |

## `src/shelley.rs`

| Rust | Status | Blood |
|---|---|---|
| `GenDelegs`, `Pool`, `RewardAccount`, `Relay`, `Staking`, `ExtraConfig`, `GenesisFile` | ported | same names |
| `ProtocolParams` | ported | `GenesisProtocolParams`, so nobody takes it for the current ones |
| `SingleHostAddr`, `SingleHostName`, `MultiHostName` | replaced | fields of the `Relay` cases |
| `ProtocolVersion`, `NonceVariant`, `ExtraEntropy`, `Metadata`, `Credential` and their `From` impls | replaced | `pallas.primitives`: `ProtocolVersion`, `Nonce`, `PoolMetadata`, `StakeCredential` |
| `from_file` | ported | `from_file`, and `from_json` |
| `GenesisUtxo`, `shelley_utxos` | missing | need `pallas_addresses`, which has not landed |
| `calc_address_txid` | missing | with `shelley_utxos` |
| `test_preview_json_loads`, `test_mainnet_json_loads` | ported | S "every shelley genesis loads with its exact rationals", D |
| `test_musashi_json_loads` | ported | D compares the funds; the sum over UTxOs is missing with `shelley_utxos` |
| `test_partner_staking_parses` | ported | S "partner staking parses" |
| `injected_funds_reach_the_utxo_set`, `an_injection_file_reaches_the_utxo_set`, `the_parse_path_still_refuses_an_injection_file` | ported | S "injected funds become the initial funds, inline or from a file"; the UTxO half is missing |
| `injected_staking_reaches_the_accessor` | ported | S "injected staking becomes the staking" |
| `an_empty_payload_against_a_populated_top_level_is_refused`, `pools_in_both_places_are_refused`, `funds_in_both_places_are_refused`, `credentials_in_both_places_are_refused` | ported | S "one field with two sources is refused" |
| `an_unmodelled_extra_config_key_is_refused`, `a_file_arm_stops_the_whole_genesis` | ported | S "extraConfig refuses what it does not know" |
| `a_pool_parses_under_the_current_names`, `a_pool_parses_under_the_older_names`, `a_field_named_neither_way_is_refused` | ported | S "a pool parses under the current and the older names" |
| `both_spellings_prefer_the_current_name` | ported | S "a pool with both spellings follows the current one" |
| `a_genesis_without_extra_config_is_untouched` | ported | S "a genesis without extraConfig keeps its own maps" |
| `an_absent_injection_leaves_the_top_level` | ported | S same name |
| `injected_staking_needs_no_staking_section`, `no_staking_anywhere_means_none`, `an_empty_staking_section_survives` | ported | S "staking is there when either place names it" |

## `src/alonzo.rs`

| Rust | Status | Blood |
|---|---|---|
| `GenesisFile`, `from_file` | ported | same names, and `from_json` |
| `ExecutionPrices`, `ExUnits`, `Fraction` and their `From` impls | replaced | `pallas.primitives`: `ExUnitPrices`, `ExUnits`, `RationalNumber` |
| `Language`, `CostModel`, `CostModelPerLanguage` and their `From` impls | replaced | `GenesisCostModels`, one field per language; `cost_model_by_name` |
| `test_preview_json_loads`, `test_mainnet_json_loads`, `a_published_genesis_is_unaffected`, `a_genesis_mixing_the_spellings_parses`, `a_genesis_spelling_the_new_names_parses` | ported | A "each alonzo genesis holds its published values", "the fixtures spell the names the last test relies on" |
| `execution_prices_parse_under_the_current_names`, `execution_units_parse_under_the_current_names`, `the_older_names_still_parse` | ported | A "prices and units parse under the current and the older names" |
| `a_field_spelled_both_ways_prefers_the_current_name` | ported | A "a field spelled both ways follows the current name" |
| `a_field_spelled_neither_way_is_refused` | ported | A same name |
| `injected_cost_models_reach_the_cost_model_set`, `an_injected_model_overrides_the_top_level`, `a_language_only_at_the_top_level_survives` | ported | A "injected cost models replace and add languages" |
| `a_genesis_without_extra_config_is_untouched` | ported | A "each alonzo genesis holds its published values", "the fixtures spell ..." |

## `src/conway.rs`

| Rust | Status | Blood |
|---|---|---|
| `GenesisFile`, `PoolVotingThresholds`, `DRepVotingThresholds`, `Constitution`, `Anchor`, `Committee`, `from_file` | ported | same names |
| `Fraction` and its `From` impl | replaced | `pallas.primitives.RationalNumber` |
| `test_preview_json_loads`, `test_mainnet_json_loads` | ported | C "mainnet and preview conway hold their published values", D |

## `src/cost_models.rs`

| Rust | Status | Blood |
|---|---|---|
| `V1_NAMES`, `V2_NAMES`, `V3_NAMES` | ported | `cost_model_names.blood`, from Plutus |
| `get_name_for_value_index`, `get_names_for_version` | ported | same names |

## `src/injection.rs`

| Rust | Status | Blood |
|---|---|---|
| `Injection`, `resolve` | ported | same names |
| `Source` | replaced | `load_injection` reads the file first; without it `resolve` refuses |
| `an_embedded_payload_is_read`, `an_empty_object_names_no_injection`, `a_file_arm_keeps_path_and_hash` | ported | I "an injection is data, a file or nothing" |
| `a_malformed_payload_is_refused`, `both_arms_at_once_is_refused`, `an_unknown_key_is_refused`, `a_file_arm_needs_its_hash` | ported | I "a malformed injection is refused" |
| `no_injection_reads_the_top_level` | ported | I same name |
| `an_injection_beats_an_empty_top_level`, `two_empty_sources_stay_empty` | ported | I "an injection beats an empty or missing top level" |
| `an_empty_payload_against_a_populated_top_level_is_refused`, `both_sources_populated_is_refused` | ported | I "two sources are refused, even when the injection is empty" |
| `the_text_only_path_refuses_a_file_arm` | ported | I "without a file system an injection file is refused" |
| `an_injection_file_is_read` | ported | I same name |
| `a_wrong_hash_is_refused`, `a_missing_file_is_refused`, `a_hash_that_is_not_a_hash_is_refused` | ported | I "an injection file must be there and hash to what the genesis names" |
| `a_file_holding_something_else_is_refused` | ported | I "an injection file must hold the map" |
| `a_file_arm_against_a_populated_top_level_is_refused`, `..._before_the_read` | ported | I "two sources are refused before the file is read" |
| `an_empty_segment_is_refused`, `a_current_directory_segment_is_refused`, `a_parent_segment_is_refused`, `an_absolute_segment_is_refused`, `a_segment_holding_a_separator_is_refused` | ported | I "a path segment names one file or directory" |

## Added

Exact numbers, every cut of four files, repeated keys, deep nesting and long numbers in
`json_tests.blood`; 13,376 edits and 440 fields against Rust Pallas in D. The edits cover at most two
entries of a list and of a map with more than 40.

No test is tagged `slow`, and none depends on the environment.
