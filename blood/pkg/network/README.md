# pallas_network

The Ouroboros mini-protocols, a port of `pallas-network`: the multiplexer over TCP and Unix-domain
sockets, the node-to-node and node-to-client protocols, and the local protocols of DMQ nodes
(CIP-137). Queries and rejection reasons are still raw CBOR: see [PORTING.md](PORTING.md).
Differences from Pallas and their sources are in [DEVIATIONS.md](DEVIATIONS.md).

```blood
fn tip(host: str) -> pallas.network.chainsync.Tip
    needs { pallas.network.Io, std.sys.Dns, std.sys.Random } fails { pallas.network.facades.Error, pallas.network.Error } {
    let peer = pallas.network.facades.PeerClient.connect(host, 3001, pallas.network.MAINNET_MAGIC)?
    defer peer.close()
    let (_, tip) = peer.chainsync.find_intersect(mut peer.plexer, [.Origin])?
    tip
}
```

## How it is put together

| Layer | Files | IO |
|---|---|---|
| Messages, states, limits | one file per protocol, `session.blood` | none |
| Segments and queues | `multiplexer.blood` | none |
| A connection | `plexer.blood`, and the `Client` and `Server` of each protocol | `Io` |
| All protocols of a connection | `facades.blood` | `Io`, plus DNS or Unix sockets to connect |

`Io` is `std.sys.Net`, `std.sys.Poll` and `std.sys.Clock`. Provide `std.sys.Host` to run for real, or
`std.sim`'s layers for an in-memory network on a virtual clock, as most tests here do.

One task owns a connection. Every call takes the connection's `plexer`, moves bytes both ways until
it is satisfied, queues what arrives for other protocols and keeps the connection alive meanwhile.
Nothing runs between calls, so a client that is busy elsewhere for more than about a minute and a
half will be dropped by its peer: call `plexer.ready(.Some(0))` now and then.

## Serving many peers

```blood
fn serve(listener: std.os.Fd) needs { pallas.network.Io, std.tasks.Tasks } {
    // Each of eight workers takes one connection after the other.
    std.tasks.parallel_for(8) { _ =>
        while !std.tasks.scope_cancelled() { serve_one(listener) }
    }
}

fn serve_one(listener: std.os.Fd) needs { pallas.network.Io } {
    let r = try pallas.network.facades.PeerServer.accept(listener, 1, 10 * pallas.network.SECOND)
    match move r {
        .Err(_) => {}
        .Ok(peer) => {
            defer peer.close()
            let _ = try talk(mut peer)
        }
    }
}

fn talk(mut peer: pallas.network.facades.PeerServer) needs { pallas.network.Io } fails { pallas.network.Error } {
    while peer.next(.None)? is .Some(protocol) {
        match protocol {
            // Read the request, then answer it with one of the `send_` functions.
            .ChainSync => { let _ = peer.chainsync.recv_while_idle(mut peer.plexer)? }
            _ => return
        }
    }
}
```

## Limits

A peer can make us hold at most the ingress limit of each protocol (the reference node's, up to
23 MB for block-fetch), plus one socket read. Messages are limited in size and time by their
protocol's state, and nest at most 65,536 deep. Node-to-client connections have no limit short of
4 GiB, as in the reference node: open them to trusted processes only.
