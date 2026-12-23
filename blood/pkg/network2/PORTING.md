# Porting table

Source: `pallas-network2` of Pallas v1.5.2. "Same" means the Blood test carries the Rust name with
spaces for underscores. Behaviour that differs on purpose is in `DEVIATIONS.md`.

## `src/lib.rs`

| Item | State |
|---|---|
| `PeerId`, its `FromStr` and `Display` | ported, `peer.blood`: `PeerId.parse`, `.text()` |
| `InterfaceError`, `InterfaceCommand`, `InterfaceEvent`, `BehaviorOutput`, `Message` | ported, `core.blood` |
| `Interface`, `Behavior` | ported as polled traits, `core.blood` |
| `Manager` with `new`, `poll_next`, `execute` | ported, `core.blood`: a struct literal, `poll_next(now_ns)`, and `manager.behavior.execute(cmd, now_ns)` |
| `OutboundQueue` with `new`, `push_ready`, `poll_next` | ported, `core.blood`: `push`, `send`, `connect`, `disconnect`, `event`, `next` |
| `Channel`, `Payload` | replaced by `u16`, `Vec<u8>`: Blood has no type aliases |
| `MAX_SEGMENT_PAYLOAD_LENGTH` | ported, `common.blood` |

| Rust test | Blood test |
|---|---|
| `parses_hostname`, `parses_ipv4`, `parses_bracketed_ipv6`, `rejects_unbracketed_ipv6` | "PeerId ..." with the same words |
| `rejects_invalid_input_without_panicking` | "PeerId rejects invalid input" |
| `display_roundtrips` | "PeerId text roundtrips" |

## `src/bearer.rs`

| Item | State |
|---|---|
| `Header`, `Segment` | ported, `framing.blood` |
| `Timestamp` | replaced by `u32` |
| `ChannelBuffers` with `new`, `disable_size_limits` | ported, `framing.blood`; the incremental scanner is `pallas.codec.scan` |
| `Bearer` with `connect_tcp`, `accept_tcp`, `connect_unix`, `accept_unix`; `read_segment`, `read_messages`, `write_segment`, `write_message`, `shutdown` | ported, `tcp/bearer.blood`, blocking |
| `Bearer::connect_tcp_timeout` | ported: the `timeout_ns` argument of `Bearer.connect_tcp` |
| `Bearer::connect_named_pipe` | missing: Windows only |
| `Bearer::into_split`, `BearerReadHalf`, `BearerWriteHalf` | missing: a `Bearer` is linear and has one owner. `TcpInterface` reads and writes at once without splitting |
| `BearerReadHalf::read_full_msgs` | replaced by `read_messages`, which returns every whole message |

| Rust test | Blood test |
|---|---|
| all 16 | same, `framing_tests.blood` |

## `src/interface.rs`

| Item | State |
|---|---|
| `TcpInterface<M>`, `TcpListenerInterface<M>`, `new`, `with_connect_timeout`, `disable_size_limits` | ported for `AnyMessage`, `tcp/interface.blood`; the settings are fields of `TcpOptions` |
| `DEFAULT_CONNECT_TIMEOUT` | ported, `DEFAULT_CONNECT_TIMEOUT_NS` |
| `ChunkBuffer`, `SharedWriter` | replaced by the reactor of `tcp/pool.blood` |

| Rust test | Blood test |
|---|---|
| `connect_gives_up_after_the_timeout` | "tcp: connect gives up after the timeout" |

## `src/protocol/`

| File | Item | State |
|---|---|---|
| `mod.rs` | `Error` | ported, `common.blood` |
| | `Error::other` | missing: errors are a closed enum, nothing boxed |
| | re-export of `AnyCbor` | replaced by `Vec<u8>` holding one item |
| `common.rs` | the magics, `PROTOCOL_*`, `Point`, `Point::new`, `slot_or_default` | ported, `common.blood` |
| | `EbId` | replaced by `Point`, which it is an alias of |
| `blockfetch.rs` | `CHANNEL_ID`, `MESSAGE_SIZE_LIMIT`, `Message`, `State`, `apply`, `drain_block` | ported |
| | `Body`, `Range` | replaced by `Vec<u8>`, `BlockRange` |
| `chainsync.rs` | the constants, `Tip`, `Message`, `HeaderContent`, `BlockContent`, `SkippedContent`, `Data`, `State`, `is_new`, `is_drained`, `is_idle`, `drain`, `apply` | ported |
| | `IntersectResponse` | replaced by the cases of `Data` |
| `handshake/mod.rs` | the constants, `VersionTable`, `Message`, `DoneState`, `State`, `apply`, `RefuseReason` | ported, `handshake.blood` |
| | `NetworkMagic`, `VersionNumber` | replaced by `u64` |
| `handshake/n2c.rs` | `VersionData`, `v1_and_above`, `only_v10`, `v10_and_above`, `v15_with_query` | ported, `handshake_n2c.blood` |
| `handshake/n2n.rs` | `LEIOS_MIN_VERSION`, `VersionData`, `v4_and_above`, `v6_and_above`, `v7_to_v10`, `v7_and_above`, `v7_and_above_with_query`, `v11_and_above`, `v11_and_above_with_query` | ported, `handshake_n2n.blood`; added `default_table`, `agree`, version 17 data |
| `keepalive.rs` | the constants, `ClientState`, `Message`, `State`, `apply` | ported; `Cookie` is `u16` |
| `peersharing.rs` | the constants, `Message`, `IdleState`, `State`, `PeerAddress`, `apply` | ported; `Port` is `u16`, `Amount` is `u8` |
| `txsubmission.rs` | the constants, `EraTxId`, `EraTxBody`, `TxIdAndSize`, `Message`, `State`, `apply` | ported; `Blocking`, `TxCount`, `TxSizeInBytes` are plain types |
| `leiosfetch.rs` | the constants, `Bitmaps`, `all`, `from_indices`, `Message`, `Response`, `State`, `apply`, `drain` | ported; `EndorserBlockCbor`, `TxCbor` are `Vec<u8>` |
| `leiosnotify.rs` | the constants, `Message`, `Notification`, `State`, `apply`, `drain` | ported; `VoteCbor` is `Vec<u8>` |
| `cddl.rs` | `conforms!` | missing: Blood has no CDDL validator. See the tests below |

| Rust test | Blood test |
|---|---|
| `handshake::message_roundtrip` | "Rust messages decode and re-encode byte for byte" (59 messages of all nine codecs), "blueprint messages roundtrip" |
| `leiosfetch`: 13 tests | same, but `illegal_transition_errors` is "every message out of its state is refused" |
| `leiosnotify`: 5 tests | same, but `illegal_transitions_error` is "every message out of its state is refused" |
| 13 `conforms!` tests | replaced: the Rust test shows that Rust's bytes follow the CDDL, and ours equal Rust's in "Rust messages decode and re-encode byte for byte" |

## `src/behavior/`

| File | Item | State |
|---|---|---|
| `mod.rs` | `AnyMessage`, `ConnectionState` | ported, `any_message.blood`, `states.blood` |
| | `LastSeen`, `BlockRange`, `AcceptedVersion` | replaced by `u64`, `BlockRange` in `common.blood`, the arguments of `PeerInitialized` |
| `unsent.rs` | the module | ported, `UnsentRequests` in `states.blood` |
| `initiator/mod.rs` | `PeerVisitor`, `PromotionTag`, `InitiatorState` and its methods, `InitiatorBehavior`, `on_inbound_msg`, `on_outbound_msg`, `InitiatorEvent` | ported, `initiator/initiator.blood` |
| | `InitiatorCommand` | ported, except `SendTx`; Rust answers it with a warning, "not yet implemented" |
| | `InitiatorEvent::TxRequested` | missing: Rust never emits it |
| `initiator/blockfetch.rs` | `BlockFetchBehavior`, `enqueue`, `request_block_batch`, `dispatch_block` | ported; `Request` is `BlockRange`, `BlockFetchConfig` is empty in Rust and dropped |
| `initiator/chainsync.rs` | `ChainSyncBehavior`, `start`, `request_intersection`, `request_next`, `drain_data` | ported; `ChainSyncConfig` is empty in Rust and dropped |
| `initiator/connection.rs` | `ConnectionBehavior` | ported; `ConnectionConfig` is empty in Rust and dropped |
| `initiator/discovery.rs` | `DiscoveryConfig`, `DiscoveryBehavior`, `try_take_peers`, `drain_new_peers` | ported |
| `initiator/handshake.rs` | `HandshakeBehavior`, `DEFAULT_HANDSHAKE_TIMEOUT` | ported; `Config` and `with_timeout` are fields |
| `initiator/keepalive.rs` | `KeepaliveBehavior`, `send_keepalive`, `DEFAULT_KEEPALIVE_TIMEOUT` | ported; `with_timeout` is a field |
| `initiator/leiosfetch.rs` | `FetchRequest`, `LeiosFetchBehavior`, `enqueue` | ported |
| `initiator/leiosnotify.rs` | `LeiosNotifyBehavior` | ported |
| `initiator/promotion.rs` | `PromotionConfig`, `PromotionBehavior`, `peer_deficit`, `ban_peer`, `demote_peer`, `on_peer_discovered` | ported |
| `responder/mod.rs` | `ResponderPeerVisitor`, `ResponderState` and its methods, `ResponderCommand`, `ResponderEvent`, `ResponderBehavior`, `on_inbound_msg`, `on_outbound_msg` | ported, `responder/responder.blood` |
| | `with_violations_counter` | replaced by `ResponderBehavior.violations` |
| `responder/connection.rs`, `handshake.rs`, `txsubmission.rs` | the configs and visitors | ported, same names |
| `responder/blockfetch.rs`, `chainsync.rs`, `keepalive.rs`, `leiosfetch.rs`, `leiosnotify.rs`, `peersharing.rs` | the visitors | ported, `responder/services.blood` |
| all | OpenTelemetry instruments, `tracing` | missing: plain counters where a program would read them |

| Rust tests | Blood tests |
|---|---|
| `initiator/mod.rs`, all 42 | same, prefix "initiator: ", `initiator_tests.blood`; `try_send_request_refuses_keepalive_response` is in `units_tests.blood` |
| `initiator/connection.rs`, all 9 | same, prefix "connection: " |
| `initiator/promotion.rs`, all 9 | same, prefix "promotion: " |
| `initiator/handshake.rs`, all 5 | same, prefix "handshake: " |
| `initiator/keepalive.rs`, both | same, prefix "keepalive: " |
| `initiator/discovery.rs`, all 4 | same, prefix "discovery: " |
| `initiator/leiosnotify.rs`, both | same, prefix "leiosnotify: " |
| `initiator/leiosfetch.rs`, all 4 | same, prefix "leiosfetch: " |
| `initiator/blockfetch.rs`, all 6 | same, prefix "blockfetch: "; `dispatch_block_drains_the_block` is part of "dispatch block emits event when streaming, once" |
| `initiator/chainsync.rs`, all 8 | same, prefix "chainsync: "; `no_intersection_sets_violation` is part of "drain no intersection emits not found event and sets violation" |
| `responder/mod.rs`, all 10 | same, prefix "responder: " |
| `responder/connection.rs`, `handshake.rs`, `txsubmission.rs`, 4 each | same, prefixes "responder connection: ", "responder handshake: ", "responder txsubmission: " |

## `src/emulation/`, `src/testing.rs`

| Item | State |
|---|---|
| `Rules`, `ReplyQueue` with `push`, `push_jittered_msg`, `push_jittered_disconnect`, `Emulator` | ported, `emulation/emulator.blood`; time and chance are arguments, so a run repeats |
| `HappyRules`, `HappyEmulator` | ported, `emulation/happy.blood`; `happy_emulator(seed)` |
| `MockInitiatorInterface` | ported, `emulation/initiator_mock.blood` |
| `PeerId::test`, `OutboundQueue::drain_ready` | ported as test helpers, `testing_tests.blood` |

These files have no Rust tests; `emulation/emulation_tests.blood` is new.

## `tests/`, `benches/`

| Rust | Blood |
|---|---|
| `initiator_responder.rs`: `handshake_completes`, `chainsync_receives_headers`, `blockfetch_receives_blocks`, `full_protocol_flow` | "tcp loopback: handshake, headers and blocks": one connection through all four |
| `connection_sustained_over_time`, `multiple_initiators` | "tcp loopback: ..." with the same words |
| all six, on a simulated network with faults | "tcp simulated: ..." |
| `message_size_limits.rs`, all 6 | same, prefix "tcp: ", `tcp/limits_tests.blood` |
| `harness/` | ported inside `tcp/node_tests.blood` |
| `benches/protocol.rs`, `benches/harness/` | missing: measurements, not behaviour |

## Checks against Rust

| Check | Where |
|---|---|
| 59 messages written by Rust decode, and encode to the same bytes | `vectors/messages.txt` |
| 14,660 damaged messages, accept or refuse like Rust | `vectors/mutations.txt`; the exceptions are counted in "damaged messages: agree with Rust, except where the node sides with us" and explained in `DEVIATIONS.md` |
| 7 version tables | `vectors/version_tables.txt` |
| A node of each side talking to the other over loopback | `oracle/network2/interop/run.sh`, by hand |
