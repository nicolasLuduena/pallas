# pallas_network2

A port of `pallas-network2`: Ouroboros mini-protocols, peer-to-peer behaviours and a TCP
transport. Experimental, like the Rust crate. Namespace `pallas.network2`.

## Design

Everything except the TCP files is pure: values in, values out, no sockets and no clock.
Time comes in as an argument (`now_ns`, a monotonic reading), so tests move it freely.

```text
              commands                    InterfaceCommand
  application ────────▶  Behavior (pure) ──────────────────▶  Interface  ──▶ sockets
              ◀────────                  ◀──────────────────
                events                      InterfaceEvent
```

Rust joins the two sides with async streams. Blood closures cannot be stored and its traits
cannot do I/O, so both sides are polled queues instead:

| Rust | Blood |
| --- | --- |
| `trait Message` | `trait Message`: channel, payload, `from_payload` |
| `trait Behavior: Stream<BehaviorOutput>` | `trait Behavior<M, E, C>`: `handle_io`, `execute`, `next_output` |
| `trait Interface: Stream<InterfaceEvent>` | `trait Interface<M>`: `dispatch` queues a command, `next_event` takes a ready event |
| `OutboundQueue` of futures | `OutboundQueue<M, E>`, a FIFO |
| `Manager::poll_next().await` | `Manager.poll_next(now_ns)`, `.None` when nothing is ready |
| tokio tasks per read, write, connect | one non-blocking reactor, `TcpInterface.turn(timeout_ns)` |
| `PeerVisitor` trait objects by macro | `trait PeerVisitor` with default no-ops, called in a fixed order |

A TCP program alternates the two halves:

```blood
loop {
    while manager.poll_next(std.sys.Clock.now()) is .Some(event) { /* use it */ }
    manager.interface.turn(.Some(50_000_000))?
}
```

`turn` runs queued commands, waits for readiness at most that long, and queues the events it
produced. It holds no locks and starts no tasks; run it inside a `fork` to give it a thread. The
behaviours act on time only through their `Housekeeping` command: send it a few times a second.

Pieces that need chance (`emulation`) take a seed, so a run repeats.

## Who connected

`TcpListenerInterface.turn` needs the service `PeerAddress`, which names the other end of an
accepted socket. Blood tells that only through C, which this package does not use. The default
layer calls peers `unknown-1`, `unknown-2` and so on; then `max_connections_per_ip` and bans by
address have no effect, and only `TcpOptions.max_connections` bounds one host. A program that may
use C provides its own layer over `std.os.peer_addr`.

## What a hostile peer can cost

- Each inbound byte is scanned once; a message is decoded only when whole. A message over its
  channel's `MESSAGE_SIZE_LIMIT` ends the connection. Channels without a limit share 65,535 bytes.
- Decoders fail, never trap; no length header reserves memory. Decoding a 16 MB Leios message can
  take several times its size for a moment, about 15 times at worst.
- A message out of its protocol's state, or one that only we may send, is a violation: the peer is
  banned and the message is not passed on.
- Requests sent ahead of our answers wait, up to 65,535 bytes a peer.
- A connection whose peer does not read is dropped once `max_outbound_bytes` wait for it, or when
  it takes none of them for `write_timeout_ns`.
- `turn` reads a bounded number of bytes per connection, so one busy peer cannot starve the rest.
- The listener drops clients that say nothing for 97 seconds, or that do not finish the handshake.
- Discovered, known and banned peers are held in bounded sets.

## Limits of this port

- `turn` resolves host names itself, one a turn, and waits for the answer.
- Size limits are per channel, as in Pallas. The node's are per state, so it would refuse some
  large messages in small states that pass here.
- Submitting transactions as an initiator (`SendTx`) is missing; Pallas only logs a warning.
- `TcpInterface` and `Emulator` speak `AnyMessage` only.

What is ported and what is not, item by item: `PORTING.md`. Where behaviour differs from Pallas:
`DEVIATIONS.md`.

## Leios

`leiosnotify` and `leiosfetch` follow Pallas v1.5.2, which targets the `ouroboros-leios`
prototype release `rc-2026w42` (channels 18 and 19, negotiated as node-to-node version 15). The
upstream network code uses version 15 for something else; see `DEVIATIONS.md`.

## Raw CBOR

Payloads Pallas keeps as `AnyCbor` (endorser blocks, votes, transactions, announced headers) are
`Vec<u8>` holding exactly the bytes of one CBOR item.

## Checked against Rust

`oracle/network2` writes the vectors, and `oracle/network2/interop/run.sh` lets a node of each
language dial the other over loopback. See the end of `PORTING.md`.
