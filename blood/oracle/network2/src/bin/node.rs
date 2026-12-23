//! Rust Pallas on one end of a loopback connection, for `interop/`.
//!
//! `node serve`: a responder with a made-up chain; prints its port, then what it hears.
//! `node dial PORT`: an initiator that syncs three headers and fetches a range; exits 0 when done.

use std::time::Duration;

use pallas_network2::behavior::responder::{ResponderBehavior, ResponderCommand, ResponderEvent};
use pallas_network2::behavior::{AnyMessage, InitiatorBehavior, InitiatorCommand, InitiatorEvent};
use pallas_network2::interface::{TcpInterface, TcpListenerInterface};
use pallas_network2::protocol::{Point, chainsync};
use pallas_network2::{Manager, PeerId};

fn tip(slot: u64) -> chainsync::Tip {
    chainsync::Tip(Point::new(slot, vec![0xAA; 32]), slot)
}

async fn serve() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    println!("{}", listener.local_addr().unwrap().port());
    let interface = TcpListenerInterface::<AnyMessage>::new(listener);
    let mut manager = Manager::new(interface, ResponderBehavior::default());
    let mut slot = 0;
    loop {
        let Some(event) = manager.poll_next().await else {
            continue;
        };
        println!("{event:?}");
        match event {
            ResponderEvent::IntersectionRequested(pid, _) => manager.execute(
                ResponderCommand::ProvideIntersection(pid, Point::Origin, tip(slot)),
            ),
            ResponderEvent::NextHeaderRequested(pid) => {
                slot += 1;
                let header = chainsync::HeaderContent {
                    variant: if slot == 1 { 0 } else { 6 },
                    byron_prefix: (slot == 1).then_some((1, 99)),
                    cbor: vec![0xBE; 32],
                };
                manager.execute(ResponderCommand::ProvideHeader(pid, header, tip(slot)));
            }
            ResponderEvent::BlockRangeRequested(pid, _) => manager.execute(
                ResponderCommand::ProvideBlocks(pid, vec![vec![0xDE; 64], vec![0xDF; 300_000]]),
            ),
            ResponderEvent::PeersRequested(pid, _) => {
                manager.execute(ResponderCommand::ProvidePeers(pid, vec![]))
            }
            _ => {}
        }
    }
}

async fn dial(port: u16) {
    let mut manager = Manager::new(TcpInterface::<AnyMessage>::new(), InitiatorBehavior::default());
    let pid = PeerId { host: "127.0.0.1".into(), port };
    manager.execute(InitiatorCommand::StartSync(vec![Point::Origin]));
    manager.execute(InitiatorCommand::IncludePeer(pid.clone()));
    let mut tick = tokio::time::interval(Duration::from_millis(50));
    let (mut headers, mut blocks) = (0, 0);
    while headers < 3 || blocks < 2 {
        let event = tokio::select! {
            e = manager.poll_next() => e,
            _ = tick.tick() => { manager.execute(InitiatorCommand::Housekeeping); None }
        };
        let Some(event) = event else { continue };
        match &event {
            InitiatorEvent::BlockBodyReceived(_, b) => println!("block {}", b.len()),
            e => println!("{e:?}"),
        }
        match event {
            InitiatorEvent::IntersectionFound(..) => {
                manager.execute(InitiatorCommand::ContinueSync(pid.clone()));
                manager.execute(InitiatorCommand::RequestBlocks((Point::Origin, Point::new(9, vec![1; 32]))));
            }
            InitiatorEvent::BlockHeaderReceived(..) => {
                headers += 1;
                manager.execute(InitiatorCommand::ContinueSync(pid.clone()));
            }
            InitiatorEvent::BlockBodyReceived(..) => blocks += 1,
            _ => {}
        }
    }
    println!("done");
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let args: Vec<_> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("serve") => serve().await,
        Some("dial") => dial(args[2].parse().unwrap()).await,
        _ => panic!("usage: node serve | node dial PORT"),
    }
}
