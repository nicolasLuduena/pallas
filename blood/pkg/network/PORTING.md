# Porting table

Source: `pallas-network` of Pallas v1.5.2. "Session" means that every agent has a public `session`
field, a `Session<State>`, which replaces a method.

Tests in this package: 41,470 mutations of 113 messages (`vectors_tests.blood`), 158 messages
validated against their CDDL (`samples_tests.blood`), and the tests named below. None is tagged slow.

## `src/lib.rs`, `src/miniprotocols/mod.rs`, `src/miniprotocols/common.rs`

| Item | State |
|---|---|
| `facades`, `multiplexer`, `miniprotocols` | namespaces `pallas.network.facades`, `.multiplexer` and one per protocol |
| `*_MAGIC`, `PROTOCOL_*` | ported, `common.blood` |
| `Point`, `new`, `slot_or_default`, codec, `Debug` | ported, `common.blood`; `Debug` is `Show` |

## `src/multiplexer.rs`

| Item | State |
|---|---|
| `Header`, `Segment` | ported, `Header`; a segment is a header and the bytes after it |
| `Timestamp`, `Payload`, `Protocol` | replaced: `u32`, `Vec<u8>`, `u16` (Blood has no type aliases) |
| `Bearer::{connect_tcp, connect_tcp_timeout, accept_tcp, connect_unix, accept_unix}` | ported, `plexer.blood`; `connect_tcp` takes the timeout, `connect_host` resolves a name |
| `Bearer::connect_named_pipe` | missing: Blood's `std.sys` has no named pipes |
| `Bearer::into_split`, `BearerReadHalf`, `BearerWriteHalf` | replaced by `Plexer`, which reads and writes from one task |
| `Error` | ported, with a case per violation instead of text |
| `Demuxer::{new, subscribe, read_segment, tick, run}` | replaced by the pure `Demuxer` (`subscribe`, `push`, `expect`, `take`) |
| `Muxer::{new, clone_sender, mux, tick, run}` | replaced by the pure `push_segments` and `Plexer.send` |
| `AgentChannel::{enqueue_chunk, dequeue_chunk}` | replaced by `Plexer.send` and `Plexer.recv`, whole messages at a time |
| `RunningPlexer`, `Plexer::spawn`, `RunningPlexer::abort` | replaced by `Plexer.close`: there are no tasks to run or stop |
| `Plexer::{new, subscribe_client, subscribe_server}` | ported; subscribing takes the ingress limit |
| `MAX_SEGMENT_PAYLOAD_LENGTH` | ported; what we send is cut at `SEGMENT_PAYLOAD_LENGTH`, 12,288 |
| `ChannelBuffer::{new, send_msg_chunks, recv_full_msg, recv_full_msg_with_limit, unwrap}` | replaced by `Plexer.expect` (with the limit), `send`, `recv` |

| Rust test | Blood test |
|---|---|
| `multiple_messages_in_same_payload` | "multiple messages in same payload" |
| `fragmented_message_in_multiple_payloads` | "fragmented message in multiple payloads" |
| `limit_accepts_a_message_of_exactly_its_size` | "a message as large as the limit is taken, one byte more is not" |
| `limit_stops_a_never_ending_message_within_one_segment` | "a message that never ends is held to its limit" |
| `one_item_message_decodes_however_it_is_split` | "the stream may break anywhere" |
| `message_stopping_inside_an_unfinished_item_waits_for_it` | "a proposal split before a field nobody reads waits for it" |
| `message_stopping_inside_its_item_takes_the_rest_of_it`, `message_declaring_more_items_than_it_holds_still_decodes`, `consecutive_count_short_messages_each_decode`, `count_short_message_after_one_decoded_early_still_decodes`, `message_declaring_more_items_than_it_holds_may_wait_on_other_splits`, `message_the_scanner_finds_malformed_still_decodes`, `message_stopping_inside_a_later_item_is_refused` | "a message is one item, whatever its decoder thinks", with the opposite outcome: see DEVIATIONS |
| `count_short_message_over_several_segments_still_decodes`, `message_of_several_items_over_full_segments_decodes`, `message_of_several_items_decodes_in_one_segment`, `message_of_several_items_may_wait_on_other_splits`, `limit_counts_the_bytes_the_decoder_reads` | missing: they pin when a decoder that ignores CBOR item bounds is run again. Ours runs once, on one whole item |
| `stopped_muxer_writes_the_queue_and_lets_the_os_deliver_it` | "peers meet over TCP": a refusal reaches the client although the server closes right after it. `std.sys.Net` has no `SO_LINGER`, so its value is not checked |

## `src/facades.rs`

| Item | State |
|---|---|
| `Error`, `DEFAULT_KEEP_ALIVE_INTERVAL_SEC`, `DEFAULT_HANDSHAKE_TIMEOUT` | ported, in nanoseconds |
| `KeepAliveLoop`, `KeepAliveHandle` | replaced by `Plexer.start_keepalive` and `Plexer.answer_keepalive`, which act inside other waits |
| `PeerClient`, `NodeClient`, `DmqClient`: `connect`, `handshake_query`, accessors | ported; the agents are public fields |
| `PeerServer`, `NodeServer`, `DmqServer`: `accept`, `accept_with_timeout`, accessors | ported as one `accept`, which requires the deadline Pallas deprecates `accept` for lacking |
| `new`, `handshake` on each | replaced by `over`, which does both over a connected `Bearer` |
| `abort` on each | ported as `close`; the types are linear, so forgetting it does not compile |
| `PeerClient::with_chainsync` | missing: agents cannot be moved away from their connection's plexer |
| `accepted_version` | ported as the field `version` |
| `accepted_address` | missing: `std.sys.Net.accept` does not return it |
| `NodeClient::connect` for Windows | missing, as named pipes are |

## `src/miniprotocols/handshake`

| Item | State |
|---|---|
| `VersionTable`, `NegotiateVersionData`, `Message`, `State`, `RefuseReason`, `MESSAGE_SIZE_LIMIT` | ported, `handshake.blood`; the trait is `VersionData` |
| `Error` | replaced by the shared `pallas.network.Error` |
| `NetworkMagic`, `VersionNumber` | replaced by `u64` |
| `Client`, `Confirmation`, `Server` and all their methods | ported; `send_message` and `recv_message` are the session's, and `unwrap` is not needed. `Server.handshake*` returns an `Outcome` |
| `N2NClient`, `N2CClient`, `N2NServer`, `N2CServer` | replaced by `Client<n2n.VersionData>` and so on |
| `n2n::{VersionData, VersionTable::*}` | ported, `handshake_n2n.blood` |
| `n2c::{VersionData, VersionTable::*}` | ported, `handshake_n2c.blood` |

| Rust test | Blood test |
|---|---|
| `n2n`: `accepts_a_duplex_peer_sharing_node_as_initiator_only`, `keeps_duplex_and_peer_sharing_when_both_sides_offer_them`, `initiator_only_if_either_side_asks`, `query_if_either_side_asks`, `refuses_a_different_network_magic` | same names, `handshake_tests.blood` |
| `n2n`: `versions_before_11_carry_no_peer_sharing_or_query`, `n2c`: `versions_without_query_stay_without_query` | "versions without flags stay without them" |
| `n2n`: `refuses_a_legacy_payload_for_a_modern_entry`, `refuses_a_partial_payload`, `n2c`: `refuses_a_payload_of_another_shape` | "refuses parameters of another shape" |
| `n2c`: `query_if_either_side_asks`, `refuses_a_different_network_magic` | same tests as for `n2n` |
| `protocol`: `message_roundtrip` (blueprint examples) | "blueprint handshake messages round-trip" |

## `src/miniprotocols/{chainsync,blockfetch,txsubmission,keepalive,peersharing}`

| Item | State |
|---|---|
| every `State`, `Message`, codec and `*_SIZE_LIMIT` | ported, one file per protocol |
| every `Client` and `Server` method | ported under its name, except `send_message` and `recv_message` (session) and keep-alive's `disable_size_limits` (session) |
| every `ClientError`, `ServerError`, `Error` | replaced by the shared `pallas.network.Error` |
| `chainsync::{N2NClient, N2CClient, N2NServer, N2CServer}` | replaced by the constructors `n2n` and `n2c` |
| `chainsync::{Tip, NextResponse, ClientRequest, BlockContent, SkippedContent}` | ported |
| `chainsync::IntersectResponse` | replaced by a tuple |
| `chainsync::HeaderContent` | ported as an enum, Byron or later |
| `chainsync::{RollbackBuffer, RollbackEffect}` | ported, `chainsync_buffer.blood` |
| `blockfetch::{Body, Range, HasBlocks, BlockRequest}` | `Range` ported; the others are plain types |
| `txsubmission::{GenericClient, GenericServer}` | ported as `Client<TxId, TxBody>` and `Server<TxId, TxBody>` |
| `txsubmission::{Blocking, TxCount, TxSizeInBytes}`, `keepalive::Cookie`, `peersharing::Amount` | replaced by `bool`, `u16`, `u32`, `u16`, `u8` |

| Rust test | Blood test |
|---|---|
| `chainsync/buffer.rs`, 5 tests | same names, `ported_tests.blood` |

## `src/miniprotocols/txmonitor`

| Item | State |
|---|---|
| `State`, `Message`, `MempoolSizeAndCapacity`, `Client` and its methods | ported, `txmonitor.blood` |
| `Slot`, `TxId`, `Era`, `TxBody`, `Tx`, `Error` | `Tx` ported; the others are plain types and the shared error |
| not in Pallas: `query_measures`, `send_done`, a `Server` | added from the reference |

| Rust test | Blood test |
|---|---|
| `test_next_tx_response`, `test_empty_next_tx_response` | "next tx response", "empty next tx response", `ported_tests.blood` |

## `src/miniprotocols/localstate`

| Item | State |
|---|---|
| `State`, `AcquireFailure`, `Message`, `GenericClient`, `GenericServer`, `ClientAcquireRequest`, `ClientQueryRequest` | ported, `localstate.blood`; the acquired point is a `Target` |
| `ClientError`, `Error` | replaced by the shared error |
| `queries_v16/**` (113 public items; tests `test_api_example_roundtrip`, `test_post_v16_block_queries_roundtrip`, `test_post_v16_block_queries_wire_shape`) | **deferred** to the pass with ledger types. `Client.query<Q, R>` and `query_any` take any `Cbor` meanwhile |

| Rust test | Blood test |
|---|---|
| `test_api_example_roundtrip` | "blueprint local state examples round-trip" |

## `src/miniprotocols/localtxsubmission`

| Item | State |
|---|---|
| `State`, `Message`, `EraTx`, `Response`, `Request`, `GenericClient`, `GenericServer` and methods | ported, `localtxsubmission.blood` |
| `Client`, `Server` for `TxValidationError` | replaced by `Client<EraTx, AnyCbor>`: a rejection keeps its bytes |
| the rejection types in `protocol.rs`, their codecs in `codec.rs`, all of `primitives.rs` and `native_script.rs` | **deferred** to the pass with ledger types |
| 221 tests of `codec.rs` | **deferred** with them |

## `src/miniprotocols/{localmsgsubmission,localmsgnotification}`

| Item | State |
|---|---|
| `DmqMsg`, `DmqMsgPayload`, `bytes_to_sign`, `DmqMsgOperationalCertificate`, `DmqMsgRejectReason` | ported, `localmsgsubmission.blood` |
| `DmqMsgValidationError` | replaced by `DmqMsgRejectReason`, which it wraps |
| `localmsgsubmission::{Client, Server}` | ported as the functions `client` and `server` |
| `localmsgnotification`: `State`, `Message`, `Reply`, `Request`, `Client`, `Server` | ported; `Server::recv_done` is the `Done` case of `recv_next_request` |

| Rust test | Blood test |
|---|---|
| `dmq_msg_payload_bytes_to_sign_golden` | "dmq msg payload bytes to sign golden" |
| `dmq_msg_encode_decode_simple_bytes` | "dmq msg encodes to the expected bytes"; decoding refuses it, see DEVIATIONS |
| `dmq_msg_encode_decode_real_bytes` | same name, `ported_tests.blood`; its three-byte id is refused, and accepted with 32 bytes |
| `dmq_msg_reject_reason_*` (4), `dmq_msg_validation_error` | "reject reasons round-trip and read as Pallas prints them" |

## `tests/`

| Rust test | Blood test |
|---|---|
| `plexer.rs` | "sequences of payloads arrive in order" |
| `protocols.rs`: `chainsync_history_happy_path`, `chainsync_tip_happy_path`, `blockfetch_happy_path`, `txsubmission_submit_to_mainnet_peer_n2n` | missing: they need live nodes, and are ignored in Rust too |
| `blockfetch_server_and_client_happy_path` (needs a TCP port, ignored) | "blockfetch server and client happy path" |
| `chainsync_server_and_client_happy_path_n2n`, `txsubmission_server_and_client_happy_path_n2n`, `peer_sharing_server_and_client_happy_path` | same names, `conversation_tests.blood`. The ids Rust sends have one byte; ours have 32 |
| `local_state_query_server_and_client_happy_path`, `..path2` | "local state query server and client" covers the conversation; the typed queries in them are **deferred** |
| `local_message_notification_..`, `local_message_submission_..` | "local message notification and submission happy path" |
| `peer_server_accepts_a_duplex_peer_sharing_node`, `..on_a_legacy_version` | "accepts a duplex peer sharing node as initiator only", "the highest common version is negotiated" |
| `handshake_server_legacy_method_accepts_equality_only_data` | missing: here a server reads parameters by their version, so their type must implement `VersionData` for the legacy method too |
| `handshake_server_legacy_method_refuses_differing_version_data`, `handshake_server_negotiated_method_accepts_differing_version_data` | "the legacy method refuses differing version data, the negotiated one combines it" |
| `handshake_server_refuses_*` (3) | "a server refuses what it can't agree to, and says why" |
| `peer_server_delivers_*`, `node_server_delivers_*`, `dmq_server_delivers_*` (5) | "peers meet over TCP", "local servers answer queries, refuse other networks and give up on silence" |
| `peer_server_delivers_refusal_without_timers` | missing: it runs Tokio without its timer driver, which has no counterpart |
| `handshake_errors.rs` (6) | "a connection closes after a malformed message or the peer's leaving", "a server closes on whoever can't shake hands" |
| `handshake_timeout.rs`: `*_times_out_a_silent_initiator` (3) | "a silent peer is given up on in time, and its connection closed" |
| `*_deadline_starts_once_the_peer_connects` (2) | "a server's deadline starts once the peer connects" |
| `peer_server_accepts_a_handshake_within_the_deadline` | "peers meet over TCP" |
| `*_accept_has_no_handshake_deadline` (3) | missing: the deprecated `accept` without a deadline is not ported |
| `client_handshake_errors.rs` (9) | "a client hangs up on whoever can't shake hands", "a connection closes after a malformed message..", "a client closes after a refusal" |
| `client_handshake_cancel.rs` (6) | "cancelling a client in its handshake closes its connection" |
| `client_lifetime.rs`: `dropped_*_closes_its_connection` (3), `peer_client_abort_leaves_no_task` | "a client closes when told, and so does its connection" |
| `peer_client_in_use_keeps_its_keepalive_running` | "a peer client keeps its connection alive while it waits" |
| `peer_client_agent_moved_out_keeps_the_connection_open`, `any_peer_client_agent_keeps_the_keepalive_running` | missing: agents hold no share of the connection |
| `message_size_limits.rs`: `*_bounds_*` (15), `node_to_client_*_unbounded` (2), `limits_match_the_network_specification` | "every state refuses messages past its limit and nothing before", "the agents let go of their limits when told", "limits match the network specification" |
| `handshake_server_stops_buffering_a_never_ending_proposal`, `peer_server_refuses_an_oversized_proposal` | "a server stops buffering a proposal that never ends", "a server closes on whoever can't shake hands" |
| `*_is_linear_*` (3) | "receiving is linear in the message size" |
| `handshake_accepts_version_data_with_extra_fields` | same name, `handshake_tests.blood` |
| `decode_depth_cap.rs`, `deep_recursive.rs` | **deferred**: they are about Plutus data, native scripts and queries. "nesting never traps, wherever a message has room for any CBOR" covers the envelopes |
