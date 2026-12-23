//! Encodes every mini-protocol message with Rust Pallas, mutates it, and records what Rust makes of
//! each result.
//!
//! `> <protocol> <hex>` gives a sample. The lines after it are mutations of that sample:
//! `<mutation> <verdict> <re-encoding>`. A mutation is `K` (keep), `T<n>` (first n bytes),
//! `S<i>:<byte>` (set), `D<i>` (delete), `I<i>:<byte>` (insert), `H<i>:<major>` (a head of that
//! major type with length 2^64-1 instead of byte i) or `N<i>:<n>` (n one-element array heads before
//! byte i). The verdict is `A` for accepted
//! whole, `P` for accepted with bytes left over, `R` for refused and `!` for a panic. The
//! re-encoding is `=` when it equals the input and `-` when there is none.
//!
//! `cargo run -- samples` writes only the unmutated samples, as `<protocol> <hex>`.

use pallas_codec::{
    minicbor::{self, Decode, Decoder, Encode, Encoder, decode, encode},
    utils::AnyCbor,
};
use pallas_network::miniprotocols::{
    Point, blockfetch, chainsync,
    chainsync::{BlockContent, HeaderContent, Tip},
    handshake::{self, RefuseReason, n2c, n2n},
    keepalive, localmsgnotification, localmsgsubmission as dmq, localstate, localtxsubmission,
    peersharing::{self, PeerAddress},
    txmonitor,
    txsubmission::{self, EraTxBody, EraTxId, TxIdAndSize},
};
use std::panic::{AssertUnwindSafe, catch_unwind};

/// A rejection reason of any shape. Pallas asks for `From<String>`, for a node that answers with
/// bare text.
#[derive(Debug, Clone)]
struct Reason(Vec<u8>);

impl From<String> for Reason {
    fn from(s: String) -> Self {
        Self(s.into_bytes())
    }
}

impl<C> Encode<C> for Reason {
    fn encode<W: encode::Write>(&self, e: &mut Encoder<W>, _: &mut C) -> Result<(), encode::Error<W::Error>> {
        e.writer_mut().write_all(&self.0).map_err(encode::Error::write)
    }
}

impl<'b, C> Decode<'b, C> for Reason {
    fn decode(d: &mut Decoder<'b>, _: &mut C) -> Result<Self, decode::Error> {
        let from = d.position();
        d.skip()?;
        Ok(Self(d.input()[from..d.position()].to_vec()))
    }
}

type TxSub = txsubmission::Message<EraTxId, EraTxBody>;
type LocalTx = localtxsubmission::Message<localtxsubmission::EraTx, Reason>;
type LocalMsg = localtxsubmission::Message<dmq::DmqMsg, dmq::DmqMsgValidationError>;

/// Splitmix64, so that runs repeat.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
}

fn enc<T: Encode<()>>(x: T) -> Vec<u8> {
    minicbor::to_vec(x).unwrap()
}

fn verdict<T>(bytes: &[u8]) -> (char, Option<Vec<u8>>)
where
    T: for<'b> Decode<'b, ()> + Encode<()>,
{
    let run = catch_unwind(AssertUnwindSafe(|| {
        let mut d = Decoder::new(bytes);
        let x: T = d.decode().ok()?;
        let whole = d.position() == bytes.len();
        Some((if whole { 'A' } else { 'P' }, minicbor::to_vec(&x).ok()))
    }));
    match run {
        Ok(Some((v, again))) => (v, again),
        Ok(None) => ('R', None),
        Err(_) => ('!', None),
    }
}

const NESTING: usize = 200;

fn mutations(sample: &[u8], rng: &mut Rng) -> Vec<(String, Vec<u8>)> {
    let mut out = vec![("K".to_string(), sample.to_vec())];
    // Every truncation.
    for n in 0..sample.len() {
        out.push((format!("T{n}"), sample[..n].to_vec()));
    }
    // Long samples are mostly string payload, so their bytes are sampled.
    let step = 1 + sample.len() / 100;
    for i in (0..sample.len()).step_by(step) {
        let b = sample[i];
        let set = [b ^ 0x20, b ^ 0x40, b ^ 0x80, b.wrapping_add(1), b.wrapping_sub(1), 0x00, 0x18, 0x9f, 0xff, 0xf6, rng.next() as u8];
        for (k, c) in set.iter().enumerate() {
            if *c != b && !set[..k].contains(c) {
                let mut m = sample.to_vec();
                m[i] = *c;
                out.push((format!("S{i}:{c}"), m));
            }
        }
        let mut m = sample.to_vec();
        m.remove(i);
        out.push((format!("D{i}"), m));
        let c = rng.next() as u8;
        let mut m = sample.to_vec();
        m.insert(i, c);
        out.push((format!("I{i}:{c}"), m));
        for major in 2..6u8 {
            let mut m = sample[..i].to_vec();
            m.push(major << 5 | 27);
            m.extend([0xff; 8]);
            m.extend(&sample[i + 1..]);
            out.push((format!("H{i}:{major}"), m));
        }
        let mut m = sample[..i].to_vec();
        m.extend([0x81; NESTING]);
        m.extend(&sample[i..]);
        out.push((format!("N{i}:{NESTING}"), m));
    }
    // One item too many.
    let mut m = sample.to_vec();
    m.push(0x00);
    out.push((format!("I{}:0", sample.len()), m));
    out
}

fn emit<T>(name: &str, samples: Vec<Vec<u8>>, rng: &mut Rng)
where
    T: for<'b> Decode<'b, ()> + Encode<()>,
{
    for sample in samples {
        println!("> {name} {}", hex::encode(&sample));
        for (op, m) in mutations(&sample, rng) {
            let (v, again) = verdict::<T>(&m);
            let again = match again {
                None => "-".into(),
                Some(x) if x == m => "=".into(),
                Some(x) => hex::encode(x),
            };
            println!("{op} {v} {again}");
        }
    }
}

fn points() -> Vec<Point> {
    vec![Point::Origin, Point::Specific(1654413, vec![0x7d; 32])]
}

fn tip() -> Tip {
    Tip(Point::Specific(70_000, vec![0xab; 32]), 1337)
}

fn header() -> HeaderContent {
    HeaderContent { variant: 6, byron_prefix: None, cbor: vec![0x82, 0x01, 0x02] }
}

fn byron_header() -> HeaderContent {
    HeaderContent { variant: 0, byron_prefix: Some((1, 633)), cbor: vec![0x80] }
}

fn chainsync_common<C: Encode<()>>() -> Vec<Vec<u8>> {
    use chainsync::Message as M;
    vec![
        enc(M::<C>::RequestNext),
        enc(M::<C>::AwaitReply),
        enc(M::<C>::RollBackward(Point::Origin, tip())),
        enc(M::<C>::FindIntersect(points())),
        enc(M::<C>::FindIntersect(vec![])),
        enc(M::<C>::IntersectFound(points().remove(1), tip())),
        enc(M::<C>::IntersectNotFound(tip())),
        enc(M::<C>::Done),
    ]
}

fn dmq_msg() -> dmq::DmqMsg {
    dmq::DmqMsg {
        msg_id: vec![1; 32],
        msg_payload: dmq::DmqMsgPayload { msg_body: vec![4, 5, 6], kes_period: 7, expires_at: 1_759_769_827 },
        kes_signature: vec![9; 448],
        operational_certificate: dmq::DmqMsgOperationalCertificate {
            kes_vk: vec![12; 32],
            issue_number: 15,
            start_kes_period: 16,
            cert_sig: vec![17; 64],
        },
        cold_verification_key: vec![18; 32],
    }
}

/// `(protocol, samples)`, the samples as Rust encodes them.
fn samples() -> Vec<(&'static str, Vec<Vec<u8>>)> {
    let magic = 764_824_073;
    let any = |b: &[u8]| -> AnyCbor { minicbor::decode(b).unwrap() };

    let mut n2n_chain = chainsync_common::<HeaderContent>();
    n2n_chain.push(enc(chainsync::Message::RollForward(header(), tip())));
    n2n_chain.push(enc(chainsync::Message::RollForward(byron_header(), tip())));
    let mut n2c_chain = chainsync_common::<BlockContent>();
    n2c_chain.push(enc(chainsync::Message::RollForward(BlockContent(vec![0x82, 0x07, 0x80]), tip())));

    let era_tx = || localtxsubmission::EraTx(6, vec![0x84, 0xa0, 0xa0, 0xf5, 0xf6]);
    vec![
        ("handshake-n2n", vec![
            enc(handshake::Message::Propose(n2n::VersionTable::v7_and_above(magic))),
            enc(handshake::Message::Accept(14, n2n::VersionData::new(magic, true, Some(0), Some(false)))),
            enc(handshake::Message::<n2n::VersionData>::Refuse(RefuseReason::VersionMismatch(vec![7, 14]))),
            enc(handshake::Message::<n2n::VersionData>::Refuse(RefuseReason::HandshakeDecodeError(13, "no".into()))),
            enc(handshake::Message::<n2n::VersionData>::Refuse(RefuseReason::Refused(14, "magic".into()))),
            enc(handshake::Message::QueryReply(n2n::VersionTable::v11_and_above(magic))),
        ]),
        ("handshake-n2c", vec![
            enc(handshake::Message::Propose(n2c::VersionTable::v10_and_above(magic))),
            enc(handshake::Message::Accept(32783, n2c::VersionData::new(magic, Some(false)))),
        ]),
        ("chainsync-n2n", n2n_chain),
        ("chainsync-n2c", n2c_chain),
        ("blockfetch", {
            use blockfetch::Message as M;
            let mut p = points();
            let last = p.remove(1);
            vec![
                enc(M::RequestRange { range: (last.clone(), last) }),
                enc(M::ClientDone),
                enc(M::StartBatch),
                enc(M::NoBlocks),
                enc(M::Block { body: vec![0x82, 0x07, 0x80] }),
                enc(M::BatchDone),
            ]
        }),
        ("keepalive", {
            use keepalive::Message as M;
            vec![enc(M::KeepAlive(0)), enc(M::KeepAlive(65535)), enc(M::ResponseKeepAlive(300)), enc(M::Done)]
        }),
        ("peersharing", {
            use peersharing::Message as M;
            vec![
                enc(M::ShareRequest(10)),
                enc(M::ShareRequest(255)),
                enc(M::SharePeers(vec![])),
                enc(M::SharePeers(vec![
                    PeerAddress::V4([192, 0, 2, 146].into(), 3001),
                    PeerAddress::V6([0x2001, 0xdb8, 0, 0, 0, 0xffff, 0xc00a, 0x2ff].into(), 8000),
                ])),
                enc(M::Done),
            ]
        }),
        ("txsubmission", {
            let id = |n: u8| EraTxId(6, vec![n; 32]);
            vec![
                enc(TxSub::Init),
                enc(TxSub::RequestTxIds(true, 0, 10)),
                enc(TxSub::RequestTxIds(false, 300, 65535)),
                enc(TxSub::ReplyTxIds(vec![])),
                enc(TxSub::ReplyTxIds(vec![TxIdAndSize(id(1), 400), TxIdAndSize(id(2), 70_000)])),
                enc(TxSub::RequestTxs(vec![id(3)])),
                enc(TxSub::ReplyTxs(vec![EraTxBody(6, vec![0x84, 0xa0, 0xa0, 0xf5, 0xf6])])),
                enc(TxSub::ReplyTxs(vec![])),
                enc(TxSub::Done),
            ]
        }),
        ("txmonitor", {
            use txmonitor::Message as M;
            vec![
                enc(M::Done),
                enc(M::Acquire),
                enc(M::Acquired(151_515_151)),
                enc(M::Release),
                enc(M::RequestNextTx),
                enc(M::ResponseNextTx(None)),
                enc(M::ResponseNextTx(Some((6, pallas_codec::utils::TagWrap::new(vec![0x84, 0xa0, 0xa0, 0xf5, 0xf6].into()))))),
                enc(M::ResponseHasTx(true)),
                enc(M::RequestSizeAndCapacity),
                enc(M::ResponseSizeAndCapacity(txmonitor::MempoolSizeAndCapacity {
                    capacity_in_bytes: 180_224,
                    size_in_bytes: 1_000,
                    number_of_txs: 3,
                })),
            ]
        }),
        ("localstate", {
            use localstate::Message as M;
            vec![
                enc(M::Acquire(Some(points().remove(1)))),
                enc(M::Acquire(None)),
                enc(M::Acquired),
                enc(M::Failure(localstate::AcquireFailure::PointTooOld)),
                enc(M::Failure(localstate::AcquireFailure::PointNotOnChain)),
                enc(M::Query(any(&[0x81, 0x01]))),
                enc(M::Result(any(&[0x82, 0x19, 0x07, 0xe1, 0x9f, 0x01, 0xff]))),
                enc(M::ReAcquire(Some(Point::Origin))),
                enc(M::ReAcquire(None)),
                enc(M::Release),
                enc(M::Done),
            ]
        }),
        ("localtxsubmission", vec![
            enc(LocalTx::SubmitTx(era_tx())),
            enc(LocalTx::AcceptTx),
            enc(LocalTx::RejectTx(Reason(vec![0x82, 0x06, 0x81, 0x00]))),
            enc(LocalTx::Done),
        ]),
        ("localmsgsubmission", vec![
            enc(LocalMsg::SubmitTx(dmq_msg())),
            enc(LocalMsg::AcceptTx),
            enc(LocalMsg::RejectTx(dmq::DmqMsgRejectReason::Invalid("KES".into()).into())),
            enc(LocalMsg::RejectTx(dmq::DmqMsgRejectReason::AlreadyReceived.into())),
            enc(LocalMsg::RejectTx(dmq::DmqMsgRejectReason::Expired.into())),
            enc(LocalMsg::RejectTx(dmq::DmqMsgRejectReason::Other("full".into()).into())),
            enc(LocalMsg::Done),
        ]),
        ("localmsgnotification", {
            use localmsgnotification::Message as M;
            vec![
                enc(M::RequestMessagesNonBlocking),
                enc(M::RequestMessagesBlocking),
                enc(M::ReplyMessagesNonBlocking(vec![], false)),
                enc(M::ReplyMessagesNonBlocking(vec![dmq_msg()], true)),
                enc(M::ReplyMessagesBlocking(vec![dmq_msg()])),
                enc(M::ClientDone),
            ]
        }),
    ]
}

/// Messages Rust Pallas has no way to write: the ones it lacks, and version data by version.
fn raw_samples() -> Vec<(&'static str, Vec<Vec<u8>>)> {
    let raw = |x: &[&str]| x.iter().map(|h| hex::decode(h).unwrap()).collect::<Vec<_>>();
    let id = "aa".repeat(32);
    vec![
        ("data-n2n-7", raw(&["821a2d964a09f5"])),
        ("data-n2n-11", raw(&["841a2d964a09f502f4"])),
        ("data-n2n-14", raw(&["841a2d964a09f501f4", "8402f400f5"])),
        ("data-n2n-17", raw(&["851a2d964a09f500f4f5"])),
        ("data-n2c-14", raw(&["1a2d964a09"])),
        ("data-n2c-15", raw(&["821a2d964a09f4"])),
        ("handshake-n2n", raw(&["8200a20e841a2d964a09f400f411851a2d964a09f400f4f5", "8200a118636178"])),
        ("txsubmission", raw(&[
            &format!("82019f82820082035820{id}19012cff"),
            &format!("82029f82005820{id}ff").replace("82005820", "820082005820"),
            "82039f8200820080ff",
        ])),
        ("txmonitor", raw(&[
            &format!("8207820158{}{id}", "20"),
            "8206820082009f01ff",
            "810b",
            "830c03a26b7472616e73616374696f6e82031864636f7468822001",
        ])),
        ("localstate", raw(&["810a", "810b", &format!("82008201581f{}", "aa".repeat(31))])),
        // Hashes one byte short and one long.
        ("blockfetch", raw(&[&format!("8300800582015821{id}aa").replace("8005", "80")])),
        ("chainsync-n2n", raw(&[&format!("820481{}581f{}", "8201", "aa".repeat(31))])),
        ("txsubmission", raw(&[&format!("82029f82065821{id}aaff"), &format!("82029f8200820058 1f{}ff", "aa".repeat(31)).replace(' ', "")])),
        ("localtxsubmission", raw(&["820082008200a0"])),
    ]
}

fn generate() {
    let mut rng = Rng(20261222);
    let r = &mut rng;
    for (name, s) in samples().into_iter().chain(raw_samples()) {
        match name {
            n if n.starts_with("data-n2n") => emit::<n2n::VersionData>(name, s, r),
            n if n.starts_with("data-n2c") => emit::<n2c::VersionData>(name, s, r),
            "handshake-n2n" => emit::<handshake::Message<n2n::VersionData>>(name, s, r),
            "handshake-n2c" => emit::<handshake::Message<n2c::VersionData>>(name, s, r),
            "chainsync-n2n" => emit::<chainsync::Message<HeaderContent>>(name, s, r),
            "chainsync-n2c" => emit::<chainsync::Message<BlockContent>>(name, s, r),
            "blockfetch" => emit::<blockfetch::Message>(name, s, r),
            "keepalive" => emit::<keepalive::Message>(name, s, r),
            "peersharing" => emit::<peersharing::Message>(name, s, r),
            "txsubmission" => emit::<TxSub>(name, s, r),
            "txmonitor" => emit::<txmonitor::Message>(name, s, r),
            "localstate" => emit::<localstate::Message>(name, s, r),
            "localtxsubmission" => emit::<LocalTx>(name, s, r),
            "localmsgsubmission" => emit::<LocalMsg>(name, s, r),
            "localmsgnotification" => emit::<localmsgnotification::Message>(name, s, r),
            _ => unreachable!("{name}"),
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("samples") => {
            for (name, s) in samples() {
                for b in s {
                    println!("{name} {}", hex::encode(b));
                }
            }
        }
        _ => generate(),
    }
}
