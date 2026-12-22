//! The ledger's address decoders, transcribed by hand from cardano-ledger 03f4706c:
//! `libs/cardano-ledger-core/src/Cardano/Ledger/Address.hs` and, for Byron addresses,
//! `eras/byron/ledger/impl/src/Cardano/Chain/Common/{Address,Attributes,AddrAttributes,CBOR}.hs`.
//! Kept apart from the Blood port so that one checks the other. Every refusal names its reason.

pub type Res<T> = Result<T, &'static str>;

fn hash(buf: &[u8], off: &mut usize) -> Res<String> {
    let bytes = buf.get(*off..*off + 28).ok_or("short")?;
    *off += 28;
    Ok(hex::encode(bytes))
}

/// `decodeVariableLengthWord64`: `fix`, shifting old bits out of a Word64.
fn word64(buf: &[u8], off: &mut usize) -> Res<u64> {
    let mut acc = 0u64;
    loop {
        let b = *buf.get(*off).ok_or("short")?;
        *off += 1;
        acc = (acc << 7) | (b & 0x7f) as u64;
        if b & 0x80 == 0 {
            return Ok(acc);
        }
    }
}

/// `decodeVariableLengthWord16` (max 3) and `decodeVariableLengthWord32` (max 5).
fn word_bounded(buf: &[u8], off: &mut usize, max: usize, mask: u8) -> Res<u64> {
    let off0 = *off;
    let mut acc = 0u64;
    for _ in 1..max {
        let b = *buf.get(*off).ok_or("short")?;
        *off += 1;
        acc = (acc << 7) | (b & 0x7f) as u64;
        if b & 0x80 == 0 {
            return Ok(acc);
        }
    }
    let b = *buf.get(*off).ok_or("short")?;
    *off += 1;
    if b & 0x80 != 0 {
        return Err("pointer-range");
    }
    acc = (acc << 7) | b as u64;
    if buf[off0] & mask != 0x80 {
        return Err("pointer-range");
    }
    Ok(acc)
}

/// `fromCborBothAddr` at one protocol version, on the bytes inside the CBOR byte string.
pub fn output_addr(buf: &[u8], version: u64) -> Res<String> {
    let header = *buf.first().ok_or("short")?;
    if header == 0b1000_0010 {
        return byron(buf);
    }
    if header & 0b1000_1110 != 0 {
        return Err("header-bits");
    }
    let mut off = 1;
    let kind = |script: bool| if script { "s" } else { "k" };
    let pay = format!("{}{}", kind(header & 0x10 != 0), hash(buf, &mut off)?);
    let stake = if header & 0x40 == 0 {
        format!("{}{}", kind(header & 0x20 != 0), hash(buf, &mut off)?)
    } else if header & 0x20 != 0 {
        "-".into()
    } else if version >= 9 {
        let slot = word_bounded(buf, &mut off, 5, 0b1111_0000)?;
        let tx = word_bounded(buf, &mut off, 3, 0b1111_1100)?;
        let cert = word_bounded(buf, &mut off, 3, 0b1111_1100)?;
        format!("p{slot}.{tx}.{cert}")
    } else {
        let (slot, tx, cert) = (word64(buf, &mut off)?, word64(buf, &mut off)?, word64(buf, &mut off)?);
        // mkPtrNormalized
        if slot > u32::MAX as u64 || tx > u16::MAX as u64 || cert > u16::MAX as u64 {
            "p0.0.0".into()
        } else {
            format!("p{slot}.{tx}.{cert}")
        }
    };
    if version >= 7 && off != buf.len() {
        return Err("trailing");
    }
    Ok(format!("S{} {pay} {stake}", header & 1))
}

/// `decodeAccountAddress`, the same at every version.
pub fn account(buf: &[u8]) -> Res<String> {
    let header = *buf.first().ok_or("short")?;
    if header & 0b1110_1110 != 0b1110_0000 {
        return Err("header-bits");
    }
    let mut off = 1;
    let h = hash(buf, &mut off)?;
    if off != buf.len() {
        return Err("trailing");
    }
    Ok(format!("R{} {}{h}", header & 1, if header & 0x10 != 0 { "s" } else { "k" }))
}

struct Cbor<'a> {
    data: &'a [u8],
    at: usize,
}

impl<'a> Cbor<'a> {
    /// Argument of a definite-length item of `major`, and whether its header is the shortest.
    fn head(&mut self, major: u8) -> Res<(u64, bool)> {
        let b = *self.data.get(self.at).ok_or("byron-cbor")?;
        if b >> 5 != major {
            return Err("byron-cbor");
        }
        let extra = match b & 31 {
            n @ 0..=23 => {
                self.at += 1;
                return Ok((n as u64, true));
            }
            24 => 1,
            25 => 2,
            26 => 4,
            27 => 8,
            31 => return Err("byron-indefinite"),
            _ => return Err("byron-cbor"),
        };
        let bytes = self.data.get(self.at + 1..self.at + 1 + extra).ok_or("byron-cbor")?;
        let n = bytes.iter().fold(0u64, |a, b| a << 8 | *b as u64);
        self.at += 1 + extra;
        let floor = [0, 24, 0x100, 0, 0x1_0000, 0, 0, 0, 0x1_0000_0000][extra];
        Ok((n, n >= floor))
    }
    fn bytes(&mut self) -> Res<(&'a [u8], bool)> {
        let (n, short) = self.head(2)?;
        let end = usize::try_from(n).ok().and_then(|n| self.at.checked_add(n)).ok_or("byron-cbor")?;
        let out = self.data.get(self.at..end).ok_or("byron-cbor")?;
        self.at = end;
        Ok((out, short))
    }
    fn end(&self) -> Res<()> {
        if self.at == self.data.len() { Ok(()) } else { Err("byron-trailing") }
    }
    fn sized(&mut self, len: u64) -> Res<()> {
        if self.head(4)?.0 == len { Ok(()) } else { Err("byron-array-length") }
    }
}

fn canonical<T>((x, short): (T, bool)) -> Res<T> {
    if short { Ok(x) } else { Err("byron-non-canonical") }
}

/// `decodeFull'` at `byronProtVer` of `Cardano.Chain.Common.Address`.
pub fn byron(buf: &[u8]) -> Res<String> {
    let mut d = Cbor { data: buf, at: 0 };
    d.sized(2)?;
    if d.head(6)?.0 != 24 {
        return Err("byron-tag");
    }
    let (body, _) = d.bytes()?;
    let (crc, _) = d.head(0)?;
    if crc > u32::MAX as u64 {
        return Err("byron-cbor");
    }
    if crc::Crc::<u32>::new(&crc::CRC_32_ISO_HDLC).checksum(body) as u64 != crc {
        return Err("byron-crc");
    }
    let out = byron_payload(body)?;
    d.end()?;
    Ok(out)
}

fn byron_payload(body: &[u8]) -> Res<String> {
    let mut d = Cbor { data: body, at: 0 };
    d.sized(3)?;
    let (root, _) = d.bytes()?;
    if root.len() != 28 {
        return Err("byron-root-length");
    }
    let (len, _) = d.head(5)?;
    let mut attrs = vec![];
    let mut last = None;
    for _ in 0..len {
        let (key, _) = d.head(0)?;
        if key > 255 {
            return Err("byron-cbor");
        }
        if last.is_some_and(|l| key <= l) {
            return Err("byron-key-order");
        }
        last = Some(key);
        let (value, _) = d.bytes()?;
        let mut v = Cbor { data: value, at: 0 };
        // The ledger decodes values after the whole map, so a later fault may be reported here
        // under another name; whether it refuses is the same.
        attrs.push(match key {
            1 => {
                let path = canonical(v.bytes()?)?;
                v.end()?;
                format!("path={}", hex::encode(path))
            }
            2 => {
                let magic = canonical(v.head(0)?)?;
                v.end()?;
                if magic > u32::MAX as u64 {
                    return Err("byron-cbor");
                }
                format!("magic={magic}")
            }
            _ => format!("{key}={}", hex::encode(value)),
        });
    }
    let kind = match canonical(d.head(0)?)? {
        0 => "vk",
        2 => "redeem",
        _ => return Err("byron-type"),
    };
    d.end()?;
    Ok(format!("B {} {} {kind}", hex::encode(root), attrs.join(",")))
}
