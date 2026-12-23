//! Writes the vectors `blood/pkg/primitives` is tested against, from Rust Pallas and the ledger's
//! own golden files. Run from this folder:
//! `cargo run -- <cardano-ledger checkout> ../../pkg/primitives/vectors`
use pallas_codec::minicbor::{self, Decode, Encode, Encoder};
use pallas_crypto::hash::Hasher;
use pallas_primitives::{
    Metadatum, PlutusData, RationalNumber, ToCanonicalJson, alonzo::NativeScript, byron, conway::DatumOption,
};
use pallas_traverse::{MultiEraBlock, MultiEraTx};
use std::{cmp::Ordering, collections::BTreeSet, fmt::Write as _, fs, path::Path};

/// xorshift64*, so a run is repeatable without a dependency.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    fn one_in(&mut self, n: u64) -> bool {
        self.below(n) == 0
    }
    fn bytes(&mut self, len: u64) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

/// A header of major type `major`, sometimes wider than it needs to be.
fn head(r: &mut Rng, out: &mut Vec<u8>, major: u8, n: u64) {
    let least = match n {
        0..=23 => 0,
        24..=0xff => 1,
        0x100..=0xffff => 2,
        0x1_0000..=0xffff_ffff => 3,
        _ => 4,
    };
    let width = if r.one_in(12) { least + r.below(5 - least) } else { least };
    match width {
        0 => out.push(major << 5 | n as u8),
        1 => out.extend([major << 5 | 24, n as u8]),
        2 => {
            out.push(major << 5 | 25);
            out.extend((n as u16).to_be_bytes());
        }
        3 => {
            out.push(major << 5 | 26);
            out.extend((n as u32).to_be_bytes());
        }
        _ => {
            out.push(major << 5 | 27);
            out.extend(n.to_be_bytes());
        }
    }
}

fn number(r: &mut Rng) -> u64 {
    let n = r.next();
    n >> r.below(64)
}

fn string(r: &mut Rng, out: &mut Vec<u8>, major: u8) {
    let chunk = |r: &mut Rng, out: &mut Vec<u8>, max: u64| {
        let len = r.below(max);
        head(r, out, major, len);
        let body = r.bytes(len);
        out.extend(body.iter().map(|b| if major == 3 { b & 0x7f } else { *b }));
    };
    if r.one_in(3) {
        out.push(major << 5 | 31);
        for _ in 0..r.below(4) {
            chunk(r, out, 65);
        }
        out.push(0xff);
    } else {
        chunk(r, out, 65);
    }
}

fn list(r: &mut Rng, out: &mut Vec<u8>, major: u8, len: u64, mut item: impl FnMut(&mut Rng, &mut Vec<u8>)) {
    let indefinite = r.one_in(2);
    if indefinite {
        out.push(major << 5 | 31);
    } else {
        head(r, out, major, len);
    }
    for _ in 0..len * if major == 5 { 2 } else { 1 } {
        item(r, out);
    }
    if indefinite {
        out.push(0xff);
    }
}

fn plutus(r: &mut Rng, out: &mut Vec<u8>, depth: u64) {
    match r.below(if depth == 0 { 3 } else { 7 }) {
        0 => {
            let (major, n) = (r.below(2) as u8, number(r));
            head(r, out, major, n);
        }
        1 => {
            out.push(0xc2 + r.below(2) as u8);
            string(r, out, 2);
        }
        2 => string(r, out, 2),
        3 => {
            let len = r.below(4);
            list(r, out, 4, len, |r, out| plutus(r, out, depth - 1));
        }
        4 => {
            let len = r.below(3);
            list(r, out, 5, len, |r, out| plutus(r, out, depth - 1));
        }
        5 => {
            let tag = if r.one_in(2) { 121 + r.below(7) } else { 1280 + r.below(121) };
            head(r, out, 6, tag);
            let len = r.below(4);
            list(r, out, 4, len, |r, out| plutus(r, out, depth - 1));
        }
        _ => {
            head(r, out, 6, 102);
            let indefinite = r.one_in(2);
            out.push(if indefinite { 0x9f } else { 0x82 });
            let n = number(r);
            head(r, out, 0, n);
            let len = r.below(4);
            list(r, out, 4, len, |r, out| plutus(r, out, depth - 1));
            if indefinite {
                out.push(0xff);
            }
        }
    }
}

fn metadatum(r: &mut Rng, out: &mut Vec<u8>, depth: u64) {
    match r.below(if depth == 0 { 3 } else { 5 }) {
        0 => {
            let (major, n) = (r.below(2) as u8, number(r));
            head(r, out, major, n);
        }
        1 => string(r, out, 2),
        2 => string(r, out, 3),
        3 => {
            let len = r.below(4);
            list(r, out, 4, len, |r, out| metadatum(r, out, depth - 1));
        }
        _ => {
            let len = r.below(3);
            list(r, out, 5, len, |r, out| metadatum(r, out, depth - 1));
        }
    }
}

fn script(r: &mut Rng, out: &mut Vec<u8>, depth: u64) {
    let variant = if depth == 0 { [0, 4, 5][r.below(3) as usize] } else { r.below(6) };
    let indefinite = r.one_in(2);
    // Pallas skips elements it does not know; the ledger refuses them.
    let extra = r.one_in(20) as u8;
    out.push(if indefinite { 0x9f } else if variant == 3 { 0x83 + extra } else { 0x82 + extra });
    head(r, out, 0, variant);
    match variant {
        0 => {
            out.extend([0x58, 28]);
            let hash = r.bytes(28);
            out.extend(hash);
        }
        1 | 2 | 3 => {
            if variant == 3 {
                let (major, n) = (r.below(2) as u8, number(r) >> 1);
                head(r, out, major, n);
            }
            let len = r.below(4);
            list(r, out, 4, len, |r, out| script(r, out, depth - 1));
        }
        _ => {
            let n = number(r);
            head(r, out, 0, n);
        }
    }
    if extra == 1 {
        out.push(0xf6);
    }
    if indefinite {
        out.push(0xff);
    }
}

/// Mostly pairs of integers; some have another tag, another length, a zero or a shared factor.
fn rational(r: &mut Rng, out: &mut Vec<u8>) {
    let tag = if r.one_in(12) { 28 + r.below(5) } else { 30 };
    head(r, out, 6, tag);
    let count = if r.one_in(10) { 1 + r.below(4) } else { 2 };
    let indefinite = r.one_in(3);
    out.push(if indefinite { 0x9f } else { 0x80 | count as u8 });
    // Multiples of one nine-byte factor are out of range until the pair is reduced.
    let factor = r.bytes(9);
    for _ in 0..count {
        match r.below(6) {
            0..=2 => {
                let (major, n) = (r.one_in(6) as u8, if r.one_in(8) { 0 } else { number(r) });
                head(r, out, major, n);
            }
            3 => {
                out.push(0xc2 + r.one_in(4) as u8);
                let len = r.below(10);
                head(r, out, 2, len);
                let magnitude = r.bytes(len);
                out.extend(magnitude);
            }
            _ => {
                out.push(0xc2);
                let times = 1 + r.below(200) as u16;
                let (mut product, mut carry) = (vec![0u8; 11], 0u16);
                for i in (0..11).rev() {
                    let digit = if i >= 2 { factor[i - 2] as u16 } else { 0 };
                    let n = digit * times + carry;
                    product[i] = n as u8;
                    carry = n >> 8;
                }
                head(r, out, 2, 11);
                out.extend(product);
            }
        }
    }
    if indefinite {
        out.push(0xff);
    }
}

/// `<input> <re-encoding>` when Pallas reads all of the input, `<input> !` when it does not.
fn codec_line<T: for<'b> Decode<'b, ()> + Encode<()>>(input: &[u8]) -> String {
    let mut d = minicbor::Decoder::new(input);
    let result = match d.decode::<T>() {
        Ok(value) if d.position() == input.len() => hex::encode(minicbor::to_vec(&value).unwrap()),
        _ => "!".to_string(),
    };
    format!("{} {result}\n", hex::encode(input))
}

fn codec_file<T: for<'b> Decode<'b, ()> + Encode<()>>(
    seed: u64,
    count: usize,
    make: impl Fn(&mut Rng, &mut Vec<u8>),
) -> (String, Vec<Vec<u8>>) {
    let mut r = Rng(seed);
    let (mut text, mut accepted) = (String::new(), Vec::new());
    for i in 0..count {
        let mut bytes = Vec::new();
        make(&mut r, &mut bytes);
        // Every third input is damaged in one byte or cut short.
        if i % 3 == 2 {
            let at = r.below(bytes.len() as u64) as usize;
            if r.one_in(3) {
                bytes.truncate(at);
            } else {
                bytes[at] = r.next() as u8;
            }
        }
        let line = codec_line::<T>(&bytes);
        if !line.ends_with("!\n") {
            accepted.push(bytes);
        }
        text.push_str(&line);
    }
    (text, accepted)
}

fn order_file<T: for<'b> Decode<'b, ()> + Ord>(inputs: &[Vec<u8>]) -> String {
    let values: Vec<T> = inputs.iter().map(|x| minicbor::decode(x).unwrap()).collect();
    let mut text = String::new();
    for (i, left) in values.iter().enumerate() {
        for (j, right) in values.iter().enumerate().skip(i) {
            let sign = match left.cmp(right) {
                Ordering::Less => '<',
                Ordering::Equal => '=',
                Ordering::Greater => '>',
            };
            // Neighbours and a sparse spread of the rest keep the file small.
            if j < i + 3 || (i * 31 + j) % 41 == 0 {
                writeln!(text, "{} {sign} {}", hex::encode(&inputs[i]), hex::encode(&inputs[j])).unwrap();
            }
        }
    }
    text
}

/// Block hash, then for a main block each transaction's id, as Pallas computes them.
fn byron_hashes(test_data: &Path) -> String {
    let mut text = String::new();
    let read = |name: &str| hex::decode(fs::read_to_string(test_data.join(name)).unwrap().trim()).unwrap();
    let prefixed = |kind: u8, raw: &[u8]| {
        let mut e = Encoder::new(Vec::new());
        e.array(2).unwrap().u8(kind).unwrap();
        let mut bytes = e.into_writer();
        bytes.extend_from_slice(raw);
        Hasher::<256>::hash(&bytes)
    };
    let bytes = read("genesis.block");
    let (_, block): (u16, byron::EbBlock) = minicbor::decode(&bytes).unwrap();
    writeln!(text, "genesis.block {}", prefixed(0, block.header.raw_cbor())).unwrap();
    for i in 1..=8 {
        let name = format!("byron{i}.block");
        let bytes = read(&name);
        let (_, block): (u16, byron::Block) = minicbor::decode(&bytes).unwrap();
        write!(text, "{name} {}", prefixed(1, block.header.raw_cbor())).unwrap();
        for tx in block.body.tx_payload.iter() {
            write!(text, " {}", Hasher::<256>::hash(tx.transaction.raw_cbor())).unwrap();
        }
        text.push('\n');
    }
    for name in ["byron1.tx", "byron2.tx"] {
        let bytes = read(name);
        let tx: byron::TxPayload = minicbor::decode(&bytes).unwrap();
        writeln!(text, "{name} {}", Hasher::<256>::hash(tx.transaction.raw_cbor())).unwrap();
    }
    text
}

/// The datums and native scripts of alonzo9.block in the order of `alonzo9.datums` and
/// `alonzo9.native`: `<kind> <hex>`.
fn alonzo9(test_data: &Path) -> String {
    let bytes = hex::decode(fs::read_to_string(test_data.join("alonzo9.block")).unwrap().trim()).unwrap();
    let block = MultiEraBlock::decode(&bytes).unwrap();
    let mut text = String::new();
    for tx in block.txs() {
        for datum in tx.plutus_data() {
            writeln!(text, "datum {}", hex::encode(datum.raw_cbor())).unwrap();
        }
        for script in tx.native_scripts() {
            writeln!(text, "native {}", hex::encode(script.raw_cbor())).unwrap();
        }
    }
    text
}

/// Every datum, native script and metadata value in the Shelley to Conway blocks of `test_data`:
/// `<kind> <hex>`, sorted and without repeats. Metadata and redeemer data have no raw bytes in
/// Pallas, so those stand as Pallas encodes them.
fn chain_items(test_data: &Path) -> String {
    let mut lines = BTreeSet::new();
    let mut add = |kind: &str, bytes: &[u8]| {
        lines.insert(format!("{kind} {}\n", hex::encode(bytes)));
    };
    let mut names: Vec<_> = fs::read_dir(test_data).unwrap().map(|x| x.unwrap().path()).collect();
    names.sort();
    for path in names {
        if path.extension().is_none_or(|x| x != "block") {
            continue;
        }
        let bytes = hex::decode(fs::read_to_string(&path).unwrap().trim()).unwrap();
        let Ok(block) = MultiEraBlock::decode(&bytes) else {
            eprintln!("skipped {}", path.display());
            continue;
        };
        for tx in block.txs() {
            let tx: MultiEraTx = tx;
            for datum in tx.plutus_data() {
                add("datum", datum.raw_cbor());
            }
            for redeemer in tx.redeemers() {
                add("redeemer", &minicbor::to_vec(redeemer.data()).unwrap());
            }
            for output in tx.outputs() {
                if let Some(DatumOption::Data(data)) = output.datum() {
                    add("datum", data.0.raw_cbor());
                }
            }
            for script in tx.native_scripts() {
                add("native", script.raw_cbor());
            }
            for script in tx.aux_native_scripts() {
                add("native", &minicbor::to_vec(script).unwrap());
            }
            if let Some(metadata) = tx.metadata().as_alonzo() {
                for value in metadata.values() {
                    add("metadatum", &minicbor::to_vec(value).unwrap());
                }
            }
        }
    }
    lines.into_iter().collect()
}

/// `<value, as Pallas encodes it> <json>`.
fn json_file<T: for<'b> Decode<'b, ()> + Encode<()> + ToCanonicalJson>(inputs: &[Vec<u8>]) -> String {
    let line = |x: &Vec<u8>| {
        let value: T = minicbor::decode(x).unwrap();
        format!("{} {}\n", hex::encode(minicbor::to_vec(&value).unwrap()), value.to_json_string())
    };
    inputs.iter().map(line).collect()
}

/// The ledger's Byron golden files as `<name> <hex>`; they are hex dumps with an offset per line.
fn byron_golden(ledger: &Path) -> String {
    let root = ledger.join("eras/byron/ledger/impl/golden/cbor");
    let mut lines = Vec::new();
    for dir in ["block", "common", "delegation", "slotting", "ssc", "update", "utxo"] {
        for entry in fs::read_dir(root.join(dir)).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            let hex: String = text
                .lines()
                .map(|line| line.split_once(": ").map_or(line, |(_, hex)| hex).trim())
                .collect();
            // The StaticConfig files are JSON.
            if hex::decode(&hex).is_err() {
                continue;
            }
            lines.push(format!("{dir}/{} {hex}\n", path.file_name().unwrap().to_str().unwrap()));
        }
    }
    lines.sort();
    lines.concat()
}

/// A function that says what Pallas makes of bytes read as `$t`: `!` when it does not read all of
/// them, `=` when they re-encode to themselves, and otherwise the start of the hash of the
/// re-encoding. A macro because some of the types borrow from the input.
macro_rules! outcome {
    ($t:ty) => {
        |bytes: &[u8]| -> String {
            let mut d = minicbor::Decoder::new(bytes);
            match d.decode::<$t>() {
                Ok(value) if d.position() == bytes.len() => {
                    let again = minicbor::to_vec(&value).unwrap();
                    if again == bytes { "=".into() } else { hex::encode(&Hasher::<256>::hash(&again)[..8]) }
                }
                _ => "!".into(),
            }
        }
    };
}

/// `<sample> <offset> <new byte> <outcome>` for damage to single bytes of a real value, aimed at
/// item headers: the next types, lengths and length forms. Samples above `cap` lines are thinned.
fn damage(r: &mut Rng, outcome: fn(&[u8]) -> String, name: &str, sample: &[u8], cap: u64) -> String {
    assert_eq!(outcome(sample), "=", "{name}");
    let mut text = String::new();
    let total = sample.len() as u64 * 6;
    for (at, &old) in sample.iter().enumerate() {
        for new in [old ^ 0x20, old ^ 0x80, old | 0x1f, old.wrapping_add(1), old.wrapping_sub(1), r.next() as u8] {
            let keep = total <= cap || r.below(total) < cap;
            if new == old || !keep {
                continue;
            }
            let mut bytes = sample.to_vec();
            bytes[at] = new;
            // Most damage falls inside opaque strings and changes nothing: one in eight is enough.
            let result = outcome(&bytes);
            if result != "=" || total < 1000 || r.one_in(8) {
                writeln!(text, "{name} {at} {new} {result}").unwrap();
            }
        }
    }
    text
}

/// Damage to one sample of each Byron payload; the names are those of the golden file or `test_data`.
fn byron_damage(golden: &str, test_data: &Path) -> String {
    let mut r = Rng(0xB1011);
    let find = |name: &str| {
        let line = golden.lines().find(|x| x.split(' ').next() == Some(name)).unwrap();
        hex::decode(line.split(' ').nth(1).unwrap()).unwrap()
    };
    let read = |name: &str| hex::decode(fs::read_to_string(test_data.join(name)).unwrap().trim()).unwrap();
    [
        damage(&mut r, outcome!(byron::BlockHead), "byron1.header", &read("byron1.header"), 4000),
        damage(&mut r, outcome!(byron::TxPayload), "byron1.tx", &read("byron1.tx"), 4000),
        damage(&mut r, outcome!(byron::TxPayload), "byron2.tx", &read("byron2.tx"), 4000),
        damage(&mut r, outcome!((u16, byron::Block)), "byron1.block", &read("byron1.block"), 4000),
        damage(&mut r, outcome!((u16, byron::Block)), "byron4.block", &read("byron4.block"), 4000),
        damage(&mut r, outcome!((u16, byron::EbBlock)), "genesis.block", &read("genesis.block"), 400),
        damage(&mut r, outcome!(byron::EbbHead), "block/BoundaryBlockHeader", &find("block/BoundaryBlockHeader"), 4000),
        damage(&mut r, outcome!(byron::Ssc), "ssc/SscPayload_CertificatesPayload", &find("ssc/SscPayload_CertificatesPayload"), 2000),
        damage(&mut r, outcome!(byron::Ssc), "ssc/SscPayload_CommitmentsPayload", &find("ssc/SscPayload_CommitmentsPayload"), 4000),
        damage(&mut r, outcome!(byron::Ssc), "ssc/SscPayload_OpeningsPayload", &find("ssc/SscPayload_OpeningsPayload"), 2000),
        damage(&mut r, outcome!(byron::Ssc), "ssc/SscPayload_SharesPayload", &find("ssc/SscPayload_SharesPayload"), 2000),
        damage(&mut r, outcome!(byron::SscProof), "ssc/SscProof_CertificatesProof", &find("ssc/SscProof_CertificatesProof"), 2000),
        damage(&mut r, outcome!(byron::SscProof), "ssc/SscProof_SharesProof", &find("ssc/SscProof_SharesProof"), 2000),
        damage(&mut r, outcome!(byron::Dlg), "delegation/Certificate", &find("delegation/Certificate"), 2000),
        damage(&mut r, outcome!(byron::Up), "update/Payload", &find("update/Payload"), 7000),
        damage(&mut r, outcome!(byron::UpVote), "update/Vote", &find("update/Vote"), 2000),
    ]
    .concat()
}

fn main() {
    let mut args = std::env::args().skip(1);
    let ledger = args.next().expect("cardano-ledger checkout");
    let out = args.next().expect("output folder");
    let out = Path::new(&out);
    fs::create_dir_all(out).unwrap();
    let save = |name: &str, text: &str| fs::write(out.join(name), text).unwrap();

    let (text, plutus_inputs) = codec_file::<PlutusData>(0xB100D, 600, |r, out| plutus(r, out, 3));
    save("plutus_data.txt", &text);
    save("plutus_data_order.txt", &order_file::<PlutusData>(&plutus_inputs[..120]));
    let (text, metadatum_inputs) = codec_file::<Metadatum>(0xB100E, 400, |r, out| metadatum(r, out, 3));
    save("metadatum.txt", &text);
    save("metadatum_order.txt", &order_file::<Metadatum>(&metadatum_inputs[..90]));
    save("plutus_data_json.txt", &json_file::<PlutusData>(&plutus_inputs[..200]));
    let (text, script_inputs) = codec_file::<NativeScript>(0xB100F, 400, |r, out| script(r, out, 3));
    save("native_script.txt", &text);
    save("native_script_json.txt", &json_file::<NativeScript>(&script_inputs[..100]));
    save("alonzo9_items.txt", &alonzo9(Path::new("../../../test_data")));
    save("chain_items.txt", &chain_items(Path::new("../../../test_data")));
    let (text, _) = codec_file::<RationalNumber>(0xB1010, 600, rational);
    save("rational.txt", &text);
    save("byron_hashes.txt", &byron_hashes(Path::new("../../../test_data")));
    let golden = byron_golden(Path::new(&ledger));
    save("byron_golden.txt", &golden);
    save("byron_damage.txt", &byron_damage(&golden, Path::new("../../../test_data")));
}
