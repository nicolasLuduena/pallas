# Where this package differs from Pallas v1.5.2

Haskell paths are in `ouroboros-network` at `9ab0317`, or in `ouroboros-consensus` at `d4cf4c9`
where marked (oc). `P/` stands for `ouroboros-network/protocols/lib/Ouroboros/Network/Protocol/`
and `H/` for `ouroboros-network/framework/lib/Ouroboros/Network/Protocol/Handshake/`.

"vectors" is "messages are read and written as the reference and Rust Pallas do": 41,470 mutations
judged by Rust Pallas and by `oracle/network/model.py`, a separate reading of the Haskell codecs.
Running `oracle/network/run.sh` lists every kind of disagreement with its count.

## Codecs

| Item | Pallas | Reference | Here | Test |
|---|---|---|---|---|
| Length of a message's array | ignored | must fit the label, e.g. `P/ChainSync/Codec.hs:146`, `P/BlockFetch/Codec.hs:112` | must fit | vectors |
| Indefinite arrays, byte strings and text for messages and their fields | arrays accepted | `decodeListLen`, `decodeBytes`, `decodeString` take definite ones only | refused | vectors |
| Wrapped blocks, headers and transactions | any tag | tag 24, `unwrapCBORinCBOR` | tag 24 | vectors |
| Hash of a point | any length | the block hash's size, `decodeRawHash`, `ouroboros-consensus/src/ouroboros-consensus/Ouroboros/Consensus/Block/Abstract.hs:307` (oc) | 32 bytes | vectors |
| Transaction id | any length | `TxId` is a 32-byte hash | 32 bytes | vectors |
| Era index | 16 bits (transactions), 8 (headers) | `decodeWord8`, `Ouroboros/Consensus/HardFork/Combinator/Serialisation/Common.hs:424` (oc); an index past the known eras fails | 8 bits. An era we have no name for is passed on | vectors |
| Byron header | kind and size of any value | kind 0 or 1 and a `Word32`, `Ouroboros/Consensus/Byron/Node/Serialisation.hs:248` (oc) | the same | vectors |
| Byron transaction | wrapped in tag 24 | the bare mempool payload `[kind, ..]`, same file, line 143 (oc) | bare | vectors |
| Byron transaction id | `[0, id]` | `[0, [kind, id]]`, `Ouroboros/Consensus/Byron/Ledger/Mempool.hs:362` (oc) | `[0, [kind, id]]` | vectors |
| Lists of ids and transactions in tx-submission | either form | indefinite only, `P/TxSubmission2/Codec.hs:408` to 433 | indefinite only | vectors |
| Empty blocking reply to a request for ids | accepted | refused, same file, line 425 | refused, and not sent | "txsubmission server and client happy path n2n" |
| Peer's IPv4 address | big-endian word | the `HostAddress` word as it lies in memory, `encodeRemoteAddress`, `ouroboros-network/api/lib/Ouroboros/Network/PeerSelection/PeerSharing/Codec.hs:29`; little-endian on every machine nodes run on | little-endian | only our own bytes in `cddl_samples.txt`; no outside vector |
| Empty list of peers | written as `9f ff` | definite when empty | `80`; both are read | vectors |
| More peers than asked for | accepted | a violation, `ouroboros-network/lib/Ouroboros/Network/PeerSharing.hs:118` | refused | "peer sharing server and client happy path" |
| Tx monitor: acquiring while acquired | label 4 | label 1 again, `P/LocalTxMonitor/Codec.hs:69` | label 1 | vectors, "tx monitor server and client" |
| Tx monitor: has-tx | a text id | `[era, id]`, same file, line 75, and `SerialiseNodeToClient .. GenTxId` (oc) | `[era, id]` | vectors |
| Tx monitor: measures (11 and 12) | missing | same file, lines 80 and 105 | added | samples, vectors |
| Tx monitor: `Client::release` | always fails | allowed | works | "tx monitor server and client" |
| Local state: acquiring the immutable tip (10 and 11) | missing | `P/LocalStateQuery/Codec.hs:89` | added | vectors |
| Rejection of a local transaction that is not an array | turned into text | a decoding error | any one CBOR item; anything else is refused | vectors |
| DMQ ids, keys and signatures | any length | sizes fixed by the CDDL of CIP-137 | checked on reading | "every field of a fixed size is checked" |

Two places where we are stricter than the reference and follow its CDDL: it ignores the array length
of peer-sharing messages (`P/PeerSharing/Codec.hs:63`) and of the monitor's sizes
(`P/LocalTxMonitor/Codec.hs:158`, `:212`).

## Handshake

| Item | Pallas | Reference | Here | Test |
|---|---|---|---|---|
| Versions we don't know | parameters must still have a known shape | skipped, `H/Codec.hs:217` `decodeVersions` | skipped | "known versions must ascend, unknown ones don't matter" |
| Known versions out of order or repeated | accepted | refused, same place, line 240 | refused | same |
| Parameters of the chosen version that can't be read | connection fails | refusal `HandshakeDecodeError`, `H/Client.hs:210` | the refusal | "a server refuses what it can't agree to, and says why" |
| Query flag in a proposal | ignored by the server | answered with the server's table, `H/Server.hs:38` | answered | "a query is answered with the server's own table" |
| Proposal instead of an answer | unexpected message | simultaneous open: both sides choose, `H/Client.hs` | the same | "two nodes that dial each other at once settle on the same version" |
| Version accepted by the server | trusted | must be one we proposed | checked | "a client holds the server to its proposal" |
| Network magic | 64 bits | at most `0xffffffff`, `cardano-diffusion/api/lib/Cardano/Network/NodeToNode/Version.hs:213` | the same | vectors |
| Peer sharing | any `u8` | 0 or 1; versions 11 and 12 knew 2 | by version | vectors |
| Version 17, `perasSupport` | missing | same file, line 163 | read; not proposed | "Peras only if both sides support it" |
| Local queries | propose version 15 only; none for DMQ nodes | nodes drop old versions | propose 15 to 23, and the DMQ version with the flag | "local servers answer queries, .." |

## Multiplexer and limits

| Item | Pallas | Reference | Here | Test |
|---|---|---|---|---|
| Unread bytes of a protocol | counted in segments, not bytes: 100 per protocol, up to 6.5 MB each, and then the whole connection stalls until that agent reads | `IngressQueueOverRun`, `network-mux/src/Network/Mux/Ingress.hs:161`, headers counted | the same limits, per protocol and direction | "unread segments queue up to the ingress limit, headers included", "ingress limits match the reference node's" |
| Node-to-client messages | no limit | `0xffffffff` bytes, `cardano-diffusion/lib/Cardano/Network/NodeToClient.hs:197` | the same: a local peer is trusted as the node trusts it | "limits match the network specification" |
| Empty segments | accepted | `short SDU`, `network-mux/src/Network/Mux/Codec.hs:81` | refused | "an empty segment is refused" |
| Segments for unknown protocols | dropped with a warning | `UnknownMiniProtocol`, `Ingress.hs:130` | end the connection once somebody waits for what follows. One that comes right after the handshake waits for its protocol | "a hostile segment ends the connection from any wait", "a peer may speak on a protocol before we have set it up" |
| Segments we send | up to 65,535 bytes | 12,288, `network-mux/src/Network/Mux/Bearer.hs:87` | 12,288 | "a long payload goes out in full segments and a rest" |
| Time for a segment | no limit | 30 s, 10 s in the handshake, `ouroboros-network/framework/lib/Ouroboros/Network/Socket.hs:243`, `:249` | the same, in both directions | "a segment must be complete within the segment time limit", "a peer that never reads does not hold us for ever" |
| Time for a message | none, but for the whole handshake in servers | by state, e.g. 601 to 911 s at random for the next block, `P/ChainSync/Codec.hs:57` | the same; `disable_time_limits` turns them off | "every reply that is overdue ends its conversation", "limits match the network specification" |
| Peer-sharing messages | 5,760 bytes | 5,752, `P/PeerSharing/Codec.hs:130` | 5,752 | "every state refuses messages past its limit and nothing before" |
| Where a message ends | where its decoder stops, so `83 02 9f ff` is a message | where its CBOR item ends | where its item ends, and the decoder must agree | "a message is one item, whatever its decoder thinks" |
| Nesting | by decoder | no limit | 65,536 levels | "a message nested too deep is refused" |

## Forced by Blood, or by its style

- One task owns a connection and passes its `Plexer` to every call. Pallas runs a muxer, a demuxer
  and a keep-alive task per connection. Hence no `spawn`, no agents that outlive their connection,
  and a server learns which protocol spoke first from `next`.
- Every protocol fails with the one `pallas.network.Error`.
- `std.sys.Net` offers no `SO_LINGER`, no TCP keep-alive, no peer address on accept, and no named pipes.
- An empty table, wrong shape or unknown version is an `Error`, never a trap.

## Historical behaviour

None of this decides which blocks are valid, so nothing here depends on a slot or block.
What changed over time is gated by the version agreed on:

- Node-to-node 7 to 10 have two parameters, 11 to 16 four, 17 five. 11 and 12 allowed peer sharing
  2 (private). Today's node speaks 14 to 17 only.
- Node-to-client 1 to 14 have a bare magic, 15 and later a query flag. The immutable tip needs 16 and
  the monitor's measures 20; **we do not refuse to send either on an older version**, the caller must
  look at `version`.
- `HardForkNodeToNodeDisabled` and `ByronNodeToNodeVersion1` (oc), the wire forms before the hard-fork
  combinator, belong to versions no handshake here offers. Not ported.
- The size check on point hashes is new in the source we read. Our own messages have always passed it.
