//! Writes the vectors `pallas_network2` is tested against, from Rust Pallas.
//!
//! `messages.txt`: one line per message of every protocol: `channel hex`.
//! `mutations.txt`: damaged copies of them and what Rust makes of each:
//! `channel hex ok <re-encoded hex> <bytes read>` or `channel hex err`; `=` when the re-encoded
//! bytes are the input.
//!
//! Run from this folder: `cargo run -- ../../pkg/network2/vectors`.

use std::fmt::Write as _;
use std::net::{Ipv4Addr, Ipv6Addr};

use pallas_codec::minicbor::{self, Encoder};
use pallas_codec::utils::AnyCbor;
use pallas_network2::Message as _;
use pallas_network2::behavior::AnyMessage as A;
use pallas_network2::protocol::{
    MAINNET_MAGIC, Point, blockfetch, chainsync, handshake, keepalive, leiosfetch, leiosnotify,
    peersharing, txsubmission,
};

fn point() -> Point {
    Point::new(42, vec![0xab; 32])
}

fn cbor_bytes(len: usize) -> Vec<u8> {
    let mut out = vec![];
    Encoder::new(&mut out).bytes(&vec![7u8; len]).unwrap();
    out
}

fn header(variant: u8) -> chainsync::HeaderContent {
    chainsync::HeaderContent {
        variant,
        byron_prefix: (variant == 0).then_some((1, 2)),
        cbor: cbor_bytes(40),
    }
}

/// The samples of `bearer.rs`, one of every variant, then the shapes they leave out.
fn samples() -> Vec<A> {
    let table = handshake::n2n::VersionTable::v11_and_above(MAINNET_MAGIC);
    let full = handshake::n2n::VersionTable::v7_and_above_with_query(MAINNET_MAGIC, true);
    let data = handshake::n2n::VersionData::new(MAINNET_MAGIC, false, Some(1), Some(false));
    let tip = chainsync::Tip(point(), 7);
    let tx_id = txsubmission::EraTxId(6, vec![1; 32]);
    let refuse = |r| A::Handshake(handshake::Message::Refuse(r));

    vec![
        A::Handshake(handshake::Message::Propose(table.clone())),
        A::Handshake(handshake::Message::Accept(14, data)),
        refuse(handshake::RefuseReason::VersionMismatch(vec![13, 14])),
        refuse(handshake::RefuseReason::HandshakeDecodeError(14, "bad".into())),
        refuse(handshake::RefuseReason::Refused(14, "no".into())),
        A::Handshake(handshake::Message::QueryReply(table)),
        A::KeepAlive(keepalive::Message::KeepAlive(9)),
        A::KeepAlive(keepalive::Message::ResponseKeepAlive(9)),
        A::KeepAlive(keepalive::Message::Done),
        A::ChainSync(chainsync::Message::RequestNext),
        A::ChainSync(chainsync::Message::AwaitReply),
        A::ChainSync(chainsync::Message::RollForward(header(0), tip.clone())),
        A::ChainSync(chainsync::Message::RollForward(header(6), tip.clone())),
        A::ChainSync(chainsync::Message::RollBackward(point(), tip.clone())),
        A::ChainSync(chainsync::Message::FindIntersect(vec![Point::Origin, point()])),
        A::ChainSync(chainsync::Message::IntersectFound(point(), tip.clone())),
        A::ChainSync(chainsync::Message::IntersectNotFound(tip)),
        A::ChainSync(chainsync::Message::Done),
        A::PeerSharing(peersharing::Message::ShareRequest(10)),
        A::PeerSharing(peersharing::Message::SharePeers(vec![
            peersharing::PeerAddress::V4(Ipv4Addr::new(10, 0, 0, 1), 3001),
            peersharing::PeerAddress::V6(Ipv6Addr::LOCALHOST, 3001),
        ])),
        A::PeerSharing(peersharing::Message::Done),
        A::BlockFetch(blockfetch::Message::RequestRange((Point::Origin, point()))),
        A::BlockFetch(blockfetch::Message::ClientDone),
        A::BlockFetch(blockfetch::Message::StartBatch),
        A::BlockFetch(blockfetch::Message::NoBlocks),
        A::BlockFetch(blockfetch::Message::Block(cbor_bytes(100))),
        A::BlockFetch(blockfetch::Message::BatchDone),
        A::TxSubmission(txsubmission::Message::Init),
        A::TxSubmission(txsubmission::Message::RequestTxIds(true, 1, 2)),
        A::TxSubmission(txsubmission::Message::ReplyTxIds(vec![
            txsubmission::TxIdAndSize(tx_id.clone(), 100),
        ])),
        A::TxSubmission(txsubmission::Message::RequestTxs(vec![tx_id])),
        A::TxSubmission(txsubmission::Message::ReplyTxs(vec![txsubmission::EraTxBody(
            6,
            cbor_bytes(30),
        )])),
        A::TxSubmission(txsubmission::Message::Done),
        A::LeiosNotify(leiosnotify::Message::Done),
        A::LeiosNotify(leiosnotify::Message::Quit),
        A::LeiosNotify(leiosnotify::Message::Canceled),
        A::LeiosNotify(leiosnotify::Message::RequestNext),
        A::LeiosNotify(leiosnotify::Message::BlockAnnouncement(
            AnyCbor::from_raw_bytes(cbor_bytes(20)),
        )),
        A::LeiosNotify(leiosnotify::Message::BlockOffer(point(), 3665)),
        A::LeiosNotify(leiosnotify::Message::BlockTxsOffer(point())),
        A::LeiosNotify(leiosnotify::Message::Votes(vec![AnyCbor::from_raw_bytes(
            cbor_bytes(48),
        )])),
        A::LeiosFetch(leiosfetch::Message::Done),
        A::LeiosFetch(leiosfetch::Message::BlockRequest(point())),
        A::LeiosFetch(leiosfetch::Message::Block(AnyCbor::from_raw_bytes(cbor_bytes(64)))),
        A::LeiosFetch(leiosfetch::Message::BlockTxsRequest(
            point(),
            leiosfetch::Bitmaps::all(70),
        )),
        A::LeiosFetch(leiosfetch::Message::BlockTxs {
            txs: vec![AnyCbor::from_raw_bytes(cbor_bytes(30))],
        }),
        // Not in `bearer.rs`.
        A::Handshake(handshake::Message::Propose(full)),
        A::KeepAlive(keepalive::Message::KeepAlive(u16::MAX)),
        A::ChainSync(chainsync::Message::FindIntersect(vec![])),
        A::ChainSync(chainsync::Message::RollBackward(
            Point::Origin,
            chainsync::Tip(Point::Origin, 0),
        )),
        A::PeerSharing(peersharing::Message::SharePeers(vec![])),
        A::PeerSharing(peersharing::Message::ShareRequest(255)),
        A::TxSubmission(txsubmission::Message::RequestTxIds(false, u16::MAX, 0)),
        A::TxSubmission(txsubmission::Message::ReplyTxIds(vec![])),
        A::TxSubmission(txsubmission::Message::RequestTxs(vec![])),
        A::TxSubmission(txsubmission::Message::ReplyTxs(vec![])),
        A::LeiosFetch(leiosfetch::Message::BlockTxsRequest(
            point(),
            leiosfetch::Bitmaps::from_indices([0usize, 65, 5000]),
        )),
        A::LeiosFetch(leiosfetch::Message::BlockTxs { txs: vec![] }),
        A::LeiosNotify(leiosnotify::Message::Votes(vec![])),
    ]
}

fn hex(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "-".into();
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// xorshift64*, so the file is the same on every run.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) % n as u64) as usize
    }
}

fn mutations(bytes: &[u8], rng: &mut Rng) -> Vec<Vec<u8>> {
    // Bytes that change the CBOR type or length form.
    const HEADS: [u8; 24] = [
        0x00, 0x01, 0x17, 0x18, 0x19, 0x1a, 0x1b, 0x20, 0x40, 0x5f, 0x60, 0x7f, 0x80, 0x81, 0x82,
        0x83, 0x84, 0x9f, 0xa0, 0xbf, 0xd8, 0xf4, 0xf6, 0xff,
    ];
    let mut out = vec![];
    // Every head in each of the first 16 bytes, where the structure is.
    for at in 0..bytes.len().min(16) {
        for head in HEADS {
            let mut b = bytes.to_vec();
            b[at] = head;
            out.push(b);
        }
    }
    for _ in 0..60 {
        let mut b = bytes.to_vec();
        for _ in 0..1 + rng.below(3) {
            let at = rng.below(b.len());
            match rng.below(4) {
                0 => b[at] = HEADS[rng.below(HEADS.len())],
                1 => b[at] ^= 1 << rng.below(8),
                2 if b.len() > 1 => {
                    b.remove(at);
                }
                _ => b.insert(at, HEADS[rng.below(HEADS.len())]),
            }
        }
        out.push(b);
    }
    out
}

fn main() {
    let dir = std::env::args().nth(1).expect("output folder");
    let mut messages = String::new();
    let mut damaged = String::new();
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut seen = std::collections::HashSet::new();

    for msg in samples() {
        let channel = msg.channel();
        let bytes = msg.payload();
        writeln!(messages, "{channel} {}", hex(&bytes)).unwrap();

        for b in mutations(&bytes, &mut rng) {
            if b.is_empty() || !seen.insert((channel, b.clone())) {
                continue;
            }
            let mut rest = b.clone();
            match A::from_payload(channel, &mut rest) {
                // A map in a Rust version table is unordered; `payload` sorts it.
                Some(m) => writeln!(
                    damaged,
                    "{channel} {} ok {} {}",
                    hex(&b),
                    if m.payload() == b { "=".into() } else { hex(&m.payload()) },
                    b.len() - rest.len()
                ),
                None => writeln!(damaged, "{channel} {} err", hex(&b)),
            }
            .unwrap();
        }
    }

    // Node-to-client version data has no `AnyMessage`: check its tables directly.
    let mut n2c = String::new();
    for (name, table) in [
        ("v1", handshake::n2c::VersionTable::v1_and_above(MAINNET_MAGIC)),
        ("v10", handshake::n2c::VersionTable::v10_and_above(2)),
        ("only10", handshake::n2c::VersionTable::only_v10(1)),
        ("query15", handshake::n2c::VersionTable::v15_with_query(1)),
    ] {
        let msg = handshake::Message::Propose(table);
        writeln!(n2c, "{name} {}", hex(&minicbor::to_vec(msg).unwrap())).unwrap();
    }
    for (name, table) in [
        ("n7to10", handshake::n2n::VersionTable::v7_to_v10(2)),
        ("n7", handshake::n2n::VersionTable::v7_and_above(2)),
        ("n11q", handshake::n2n::VersionTable::v11_and_above_with_query(2, true)),
    ] {
        let msg = handshake::Message::Propose(table);
        writeln!(n2c, "{name} {}", hex(&minicbor::to_vec(msg).unwrap())).unwrap();
    }

    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(format!("{dir}/messages.txt"), messages).unwrap();
    std::fs::write(format!("{dir}/mutations.txt"), damaged).unwrap();
    std::fs::write(format!("{dir}/version_tables.txt"), n2c).unwrap();
}
