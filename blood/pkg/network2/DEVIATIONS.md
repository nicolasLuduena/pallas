# Where this package differs from Pallas v1.5.2

Node paths are in `IntersectMBO/ouroboros-network` at `9ab0317`: `ON/` stands for
`ouroboros-network/`, `CD/` for `cardano-diffusion/`. Tests are quoted by name.

## Following the node

### Wire

| Item | Pallas | Node | Here | Test |
|---|---|---|---|---|
| IPv4 in `peersharing` | the address as a big-endian number, `protocol/peersharing.rs:92` | the `HostAddress` word, whose bytes are in network order, so little-endian on every released platform: `ON/api/lib/Ouroboros/Network/PeerSelection/PeerSharing/Codec.hs:31` | 1.2.3.4 is `0x04030201` | "an IPv4 address is one little-endian word" |
| `peersharing` size limit | 5,760 | 5,752: `ON/protocols/lib/Ouroboros/Network/Protocol/PeerSharing/Codec.hs:130` | 5,752 | "limits match the network specification" |
| Node-to-node version data 17 | read as 4 items, which fails the whole proposal | 5 items, with a Peras flag: `CD/protocols/cddl/specs/node-to-node-version-data-v17.cddl` | `Extra.Peras` | "a proposal with version 17 data is read whole" |
| Versions the reader does not know | their data must have the known shape | skipped: `decodeVersions`, `ON/framework/lib/Ouroboros/Network/Protocol/Handshake/Codec.hs:217` | listed in `VersionTable.undecoded` | "versions this port cannot read are set aside" |
| Version tables | any map, any order | a definite map whose known versions ascend, same function | as the node | "version tables the node refuses" |
| Length of a message's array | not looked at | part of the match, e.g. `(SingClient, 2, 0)` in `ON/protocols/lib/Ouroboros/Network/Protocol/KeepAlive/Codec.hs:66` | must match | "damaged messages: agree with Rust, except where the node sides with us" |
| Tag 24 of wrapped blocks, headers and transactions | any tag | checked, `decodeNestedCbor` in cardano-base | checked | same, "block content is a wrapped byte string" |
| Segments without payload | accepted | refused: `network-mux/src/Network/Mux/Codec.hs:73` | `FrameError.EmptySegment` | "segment headers" |

### Protocol states

| Item | Pallas | Node | Here | Test |
|---|---|---|---|---|
| `keepalive` response | any cookie | the one sent: `ON/protocols/lib/Ouroboros/Network/Protocol/KeepAlive/Client.hs:52` | a wrong cookie is an error | "keep-alive states follow the network specification" |
| `Done` in `keepalive` and `peersharing` | an error | ends the protocol | ends it | same, "peer-sharing: every message in every state" |
| `txsubmission` | every request moves to `TxIdsBlocking` and no reply leads back to `Idle`, so there is one exchange per connection: `protocol/txsubmission.rs:78` | replies return to `Idle`; `Done` only answers a blocking request; a blocking reply is not empty: `ON/protocols/lib/Ouroboros/Network/Protocol/TxSubmission2/Codec.hs:425` | as the node; replies longer than the request are refused | "tx-submission: every message in every state" |
| Handshake answer | any version is accepted | only a version we proposed, with data that agrees with ours: `ON/framework/lib/Ouroboros/Network/Protocol/Handshake/Client.hs:150`, `:170` | as the node | "initiator: a version we did not propose is refused" |
| Accepted version data | the responder echoes its own | merged: `acceptableVersion`, `CD/api/lib/Cardano/Network/NodeToNode/Version.hs:139` | `VersionData.agree`, on both sides | "agreement follows the node's acceptableVersion" |
| A query | accepted like a proposal | `MsgQueryReply`: `ON/framework/lib/Ouroboros/Network/Protocol/Handshake/Server.hs:39` | the versions, then a disconnect | "responder handshake: a query gets the versions and a goodbye" |
| Best common version with unreadable data | fails to decode | refused with `HandshakeDecodeError` | as the node | "responder handshake: the best common version with unreadable data is refused by its number" |
| Peer that never proposes | kept forever | dropped: `timeLimitsHandshake`, `ON/framework/lib/Ouroboros/Network/Protocol/Handshake/Codec.hs:80` | dropped after the handshake timeout | "responder handshake: a peer that never proposes is dropped" |
| Client that goes silent | kept forever | dropped after 97 s: `timeLimitsKeepAlive`, `KeepAlive/Codec.hs:108` | the same, by the listener | "tcp: a silent peer is dropped by the listener" |
| Pipelined requests | a violation, the peer is banned | allowed: node clients pipeline `chainsync` and `blockfetch` | queued, up to 65,535 bytes a peer | "responder: requests sent ahead of the answers are taken in order", "responder: a peer cannot make requests pile up" |

### Versions

`handshake.n2n.default_table` proposes 13 and 14; Pallas proposes 13 alone. The node at `9ab0317`
speaks 14 to 17 (`Version.hs:86`), so it refuses a stock Pallas initiator. Version 13 stays for
nodes from before the Plomin hard fork.

Version 15 has two meanings. The node uses it for SRV records in ledger peers (`Version.hs:89`).
Pallas, and so `LEIOS_MIN_VERSION` here, uses it for Leios as the prototype `rc-2026w42` does. We
never offer 15 unless the caller puts it in the table.

## Bugs of Pallas not carried over

| Pallas | Here | Test |
|---|---|---|
| A message only our side may send is applied when the peer sends it. `RequestRange` followed by blocks surfaces blocks nobody asked for | a violation: `Protocols.apply_inbound` | "initiator: blocks nobody asked for are not surfaced", "responder: a peer cannot answer its own requests" |
| The responder asks for transaction ids and never for the transactions | it asks, at most 2 MB a message, and acknowledges | "responder: transactions are pulled round after round", "responder: large transactions are asked for in several messages" |
| `BanPeer` is forgotten when the peer reconnects | kept | "initiator: the BanPeer command outlives the connection" |
| A disconnected peer keeps its warm or hot slot | gives it back | "initiator: a disconnected peer gives its hot slot back" |
| Demoting a warm peer about to turn hot is lost | done at once | "initiator: a warm peer about to turn hot can be demoted" |
| `max_peers - total_peers()` underflows when more peers were included by hand, `behavior/initiator/promotion.rs:126` | saturates | "promotion: more peers than the maximum leave no deficit" |
| A banned peer that connects and leaves lowers the count of its address | counts are per accepted connection | "responder connection: a banned peer coming and going frees nobody's slot" |
| Known, banned and discovered peers grow without bound | bounded, the oldest go first | "bounded peers forget the oldest", "initiator: peers named without end do not pile up" |
| Segments of both directions of a protocol are merged into one buffer, `bearer.rs:228` | those of the direction we do not run are passed over | "tcp: segments of the other direction are passed over" |
| No bound on what waits for a peer that does not read, nor on connections | `max_outbound_bytes`, `write_timeout_ns`, `max_connections` | "tcp: a peer that does not read is dropped at the cap, or when it stalls", "tcp: connections over the maximum are turned away" |
| `Bitmaps::all` and `from_indices` wrap past 4,194,304 transactions; a request may repeat bitmaps without end | `TooManyTxs`; more entries than window numbers are refused | "bitmaps reach the last window and no further", "as many bitmaps as window numbers are read, no more" |
| The emulator ignores `Rules::should_connect` | honours it | "emulation: a refused connection is an error, and twice bans the peer" |

## Interface differences Blood asks for

- Streams and futures are polled queues, see the README. `Manager.poll_next` takes the time.
- `Interface` is implemented for `AnyMessage` only: a generic implementation that stores a message
  does not pass the escape check of Blood 0.0.19.
- `HeaderContent` is `Byron { kind, size, cbor }` or `Later { era, cbor }`. In Rust a Byron header
  without its prefix can be written down and fails to encode.
- `VersionData` holds `extra`, which says which of the three lengths it has. The Rust `Option`
  fields allow combinations that have no encoding.
- Encoding cannot fail.
- `std.sys.Net` does not tell who connected, and asking the system needs C. `TcpListenerInterface`
  asks the service `PeerAddress`; its layer `Unknown` numbers the peers. With it, limits and bans
  by address have no effect.
- No keep-alive or linger options on sockets, for the same reason. The idle and write timeouts
  stand in.
- Metrics are plain fields (`violations`, `active_peers`) instead of OpenTelemetry instruments, and
  there is no tracing.
