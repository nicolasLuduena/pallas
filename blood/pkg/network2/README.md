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
    while manager.poll_next(std.sys.Clock.now_ns()) is .Some(event) { /* use it */ }
    manager.interface.turn(.Some(50_000_000))?
}
```

`turn` runs queued commands, waits for readiness at most that long, and queues the events it
produced. It holds no locks and starts no tasks; run it inside a `fork` to give it a thread.

## What a hostile peer can cost

- Each inbound byte is scanned once; a message is decoded only when whole. A message over its
  channel's `MESSAGE_SIZE_LIMIT` ends the connection. Channels without a limit share 65,535 bytes.
- Decoders fail, never trap; no length header reserves memory.
- A connection whose peer does not read is dropped once `max_outbound_bytes` are queued for it.
- `turn` reads a bounded number of bytes per connection, so one busy peer cannot starve the rest.
- Discovered, known and banned peers are held in bounded sets.

## Leios

`leiosnotify` and `leiosfetch` follow Pallas v1.5.2, which targets the `ouroboros-leios`
prototype release `rc-2026w42` (channels 18 and 19, negotiated as node-to-node version 15). The
upstream network code uses version 15 for something else; see `DEVIATIONS.md`.

## Raw CBOR

Payloads Pallas keeps as `AnyCbor` (endorser blocks, votes, transactions, announced headers) are
`Vec<u8>` holding exactly the bytes of one CBOR item.
