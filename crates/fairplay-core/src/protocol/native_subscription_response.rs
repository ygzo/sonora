//! Bounded native subscription response block processing.
//!
//! Explicit SDK-profile response processing and record authentication.
//! The caller retains matching request state. Envelope and common-record
//! readers authenticate their separate layers; key selection and downloader
//! integration remain separate.
//! Immutable arithmetic/table data are separated from the small Rust evaluator.
use super::Error;
use crate::compact_program::{OperationOperand as O, OperationProgram};
use std::collections::BTreeMap;
type R<T> = Result<T, Error>;

// Immutable envelope authentication profile from CoreFP cc75fb416f3f...,
// image offset 0xC50E0. The native initializer reads all sixteen bytes and
// decodes each as 167*x+18 modulo 256. This is algorithm data, not an account key.
const RESPONSE_ENVELOPE_MAC_KEY: [u8; 16] = [
    110, 79, 81, 199, 62, 84, 213, 86, 109, 193, 219, 93, 217, 19, 205, 95,
];

/// Authenticate the supported decrypted subscription response envelope and
/// return its exact inner account record, including that record's own MAC.
///
/// The first byte counts zero through sixteen arbitrary trailing block-padding
/// bytes, including a possible complete padding block. The outer
/// HMAC-SHA1 covers the control word and complete inner record; neither padding
/// nor its count byte is included. Account authentication and field parsing
/// remain the responsibility of the inner record reader.
pub fn authenticate_subscription_response_envelope(body: &[u8]) -> R<&[u8]> {
    if body.len() < 48 || body.len() > MAX_BYTES || body.len() % 16 != 0 {
        return Err(Error::InvalidLength(
            "native subscription response envelope",
        ));
    }
    let padding = usize::from(body[0]);
    if padding > 16 {
        return Err(Error::InvalidLength("native subscription response padding"));
    }
    let end = body.len() - padding;
    let tag_start = end - 20;
    let message = &body[1..tag_start];
    let actual = crate::digest::hmac_sha1(message, &RESPONSE_ENVELOPE_MAC_KEY);
    let mismatch = actual
        .iter()
        .zip(&body[tag_start..end])
        .fold(0u8, |a, (&x, &y)| a | (x ^ y));
    if mismatch != 0 {
        return Err(Error::InvalidMaterialProfile(
            "native subscription envelope authentication",
        ));
    }
    if message[..4] != [0, 8, 0, 9] {
        return Err(Error::InvalidMaterialProfile(
            "native subscription envelope profile",
        ));
    }
    Ok(&message[4..])
}

/// Open both authentication layers and frame the supported response's root
/// fields. The body must come from the matching retained request context.
pub fn open_subscription_response_fields(
    device_f1: &[u8; 18],
    body: &[u8],
) -> R<DecodedSubscriptionRecord> {
    let record = authenticate_subscription_response_envelope(body)?;
    let end = record
        .len()
        .checked_sub(20)
        .ok_or(Error::Truncated("native account record MAC"))?;
    let tag = record[end..].try_into().expect("fixed MAC span");
    open_subscription_record_fields(device_f1, &record[..end], tag, 518)
}

/// Derive the record decoder's 48 logical mixer bytes from account-bound inputs.
///
/// These precede a separate block-processing stage. They are not a complete
/// decoder table, an imported account record, or a content key.
pub fn derive_subscription_decoder_mixer(device_f1: &[u8; 18], parameter: &[u8]) -> R<[u8; 48]> {
    super::native_subscription_response_mixer::mix(device_f1, parameter)
}

/// Apply the decoder's chained block processing to 48 logical mixer bytes.
/// This material stage does not parse or import account records.
pub fn transform_subscription_decoder_material(input: &[u8; 48]) -> R<[u8; 48]> {
    super::native_subscription_response_decoder::transform(input)
}

/// Construct the bounded logical decoder table from its explicit record inputs.
/// The caller must separately validate permitted header-parameter values and
/// interpret the resulting table. This is not a registered account context.
pub fn derive_subscription_decoder_table(
    device_f1: &[u8; 18],
    parameter: &[u8],
    constructor_parameter: u32,
) -> R<Vec<u8>> {
    super::native_subscription_response_decoder::table(device_f1, parameter, constructor_parameter)
}

/// Construct the secondary record-decoder table from the complete primary table.
/// This preserves the native membership test's byte width. It does not import
/// account records or validate the surrounding response envelope.
pub fn derive_subscription_decoder_secondary_table(
    primary: &[u8],
    constructor_parameter: u32,
) -> R<Vec<u8>> {
    let n = constructor_parameter as usize;
    let length = n
        .checked_mul(n)
        .and_then(|v| v.checked_mul(10))
        .and_then(|v| v.checked_add(8))
        .filter(|v| *v <= MAX_BYTES)
        .ok_or_else(invalid)?;
    if primary.len() != length + 654 {
        return Err(invalid());
    }
    let mut output = Vec::with_capacity(length);
    output.extend_from_slice(&primary[..3]);
    let mut used = BTreeMap::<u32, u32>::new();
    let mut index = 3;
    while output.len() < length {
        let tail = &output[output.len() - 3..];
        let prefix = u32::from_be_bytes([0, tail[0], tail[1], tail[2]]);
        let mut accepted = false;
        for _ in 0..primary.len() {
            let value = primary[index];
            index = (index + 1) % primary.len();
            // The original loads a dword and ultimately branches on its low
            // byte. Only bits 0..7 in each 64-bit membership word are visible.
            if value & 63 < 8 {
                let bit = 1u32 << ((value >> 6) * 8 + (value & 7));
                let word = used.entry(prefix).or_default();
                if *word & bit != 0 {
                    continue;
                }
                *word |= bit;
            }
            output.push(value);
            accepted = true;
            break;
        }
        if !accepted {
            return Err(invalid());
        }
    }
    Ok(output)
}

/// Decode the logical word carried by an eight-byte native record field.
/// The table must come from the matching record decoder. This primitive does
/// not interpret the native reader's auxiliary result or validate framing.
pub fn decode_subscription_record_word(primary: &[u8], field: &[u8; 8]) -> R<u32> {
    if !(662..=MAX_BYTES).contains(&primary.len()) {
        return Err(invalid());
    }
    let mut bytes = *field;
    for i in 0..16 {
        let a = (primary[(32 - i) % primary.len()] & 7) as usize;
        let b = (primary[(45 - 2 * i) % primary.len()] & 7) as usize;
        bytes.swap(a, b);
    }
    // The native dword reader reserves five bytes at the table's end.
    let word = |index: usize| {
        let index = index % (primary.len() - 5);
        u32::from_be_bytes(primary[index..index + 4].try_into().expect("bounded word"))
    };
    let multiplier = word(20) | 1;
    let mut inverse = 1u32;
    // Each Newton step doubles the correct low bits of the inverse.
    for _ in 0..5 {
        inverse = inverse.wrapping_mul(2u32.wrapping_sub(multiplier.wrapping_mul(inverse)));
    }
    let value = u32::from_be_bytes(bytes[4..8].try_into().expect("four field bytes"));
    Ok(value.wrapping_sub(word(550)).wrapping_mul(inverse) ^ word(7100))
}

/// A decoded word and the full span of its padding and eight data bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DecodedSubscriptionWord {
    pub value: u32,
    pub bytes_consumed: usize,
}

/// Read a mode-518 padded word from the start of `field`.
/// `stream_position` is the cursor relative to the complete response record,
/// including its outer prefix; it is independent of this slice's address.
/// Other format modes and enclosing record validation are not implemented here.
pub fn read_subscription_record_word(
    primary: &[u8],
    format_mode: u32,
    stream_position: u32,
    field: &[u8],
) -> R<DecodedSubscriptionWord> {
    if format_mode != 518 || !(662..=MAX_BYTES).contains(&primary.len()) {
        return Err(invalid());
    }
    let byte = |position: u32| primary[position as usize % primary.len()];
    let leading = 4
        + (byte(stream_position) % 5) as usize
        + (byte(stream_position.wrapping_mul(311)) % 13) as usize;
    let trailing = ((byte(stream_position.wrapping_mul(211)) ^ 0x77) % 13) as usize;
    let bytes_consumed = leading + 8 + trailing;
    if field.len() < bytes_consumed {
        return Err(invalid());
    }
    let encoded: &[u8; 8] = field[leading..leading + 8]
        .try_into()
        .expect("eight field bytes");
    Ok(DecodedSubscriptionWord {
        value: decode_subscription_record_word(primary, encoded)?,
        bytes_consumed,
    })
}

/// A borrowed field payload and the complete span of its padded length header.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SubscriptionRecordField<'a> {
    pub bytes: &'a [u8],
    pub bytes_consumed: usize,
}

/// Locate the first mode-518 field after the twelve-byte decrypted header and
/// initial table-derived padding. The position includes the outer record prefix.
pub fn initial_subscription_record_position(
    primary: &[u8],
    format_mode: u32,
    parameter_length: usize,
) -> R<u32> {
    if format_mode != 518
        || !(1..=16).contains(&parameter_length)
        || !(662..=MAX_BYTES).contains(&primary.len())
    {
        return Err(invalid());
    }
    Ok(16 + parameter_length as u32 + (primary[0] % 35) as u32)
}

/// Read a length-prefixed native field without copying or interpreting its data.
pub fn read_subscription_record_field<'a>(
    primary: &[u8],
    format_mode: u32,
    stream_position: u32,
    field: &'a [u8],
) -> R<SubscriptionRecordField<'a>> {
    let header = read_subscription_record_word(primary, format_mode, stream_position, field)?;
    let end = header
        .bytes_consumed
        .checked_add(header.value as usize)
        .filter(|end| *end <= field.len())
        .ok_or_else(invalid)?;
    Ok(SubscriptionRecordField {
        bytes: &field[header.bytes_consumed..end],
        bytes_consumed: end,
    })
}

/// A root field's location in authenticated, decrypted record data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubscriptionRecordFieldRange {
    pub stream_position: u32,
    pub payload: std::ops::Range<usize>,
    pub bytes_consumed: usize,
}

/// Authenticated mode-518 data with its root fields framed. Field meanings,
/// outer-envelope validation and account-key registration remain separate.
pub struct DecodedSubscriptionRecord {
    plaintext: Vec<u8>,
    primary_table: Vec<u8>,
    prefix_length: usize,
    data_end: usize,
    fields: Vec<SubscriptionRecordFieldRange>,
}

impl DecodedSubscriptionRecord {
    pub fn plaintext(&self) -> &[u8] {
        &self.plaintext
    }
    pub fn primary_table(&self) -> &[u8] {
        &self.primary_table
    }
    pub fn prefix_length(&self) -> usize {
        self.prefix_length
    }
    pub fn data_end(&self) -> usize {
        self.data_end
    }
    pub fn fields(&self) -> &[SubscriptionRecordFieldRange] {
        &self.fields
    }
    pub fn field_payload(&self, index: usize) -> Option<&[u8]> {
        self.fields
            .get(index)
            .map(|field| &self.plaintext[field.payload.clone()])
    }
}

/// Authenticate and frame all root fields of a supported mode-518 record.
/// Input is the exact inner message and its MAC, without the outer response.
/// The authenticated marker counts arbitrary trailing cipher-padding bytes;
/// a full sixteen-byte padding block is valid even when data is block-aligned.
/// These are not PKCS#7 bytes and are not required to equal the count.
pub fn open_subscription_record_fields(
    device_f1: &[u8; 18],
    message: &[u8],
    tag: &[u8; 20],
    format_mode: u32,
) -> R<DecodedSubscriptionRecord> {
    if format_mode != 518 {
        return Err(invalid());
    }
    let plaintext = open_subscription_record(device_f1, message, tag)?;
    if plaintext.len() < 12 {
        return Err(invalid());
    }
    let parameter_length = message[4] as usize;
    let prefix_length = 4 + parameter_length;
    let padding = *message.last().ok_or_else(invalid)? as usize;
    if padding > 16 || padding > plaintext.len() {
        return Err(invalid());
    }
    let word = u32::from_be_bytes(plaintext[8..12].try_into().expect("checked header"));
    let shift = (0u32.wrapping_sub(word >> 27)) & 31;
    let parameter = word.wrapping_shl(shift) >> shift;
    let primary_table =
        derive_subscription_decoder_table(device_f1, &message[4..prefix_length], parameter)?;
    let initial =
        initial_subscription_record_position(&primary_table, format_mode, parameter_length)?;
    let mut cursor = initial as usize;
    let data_end = prefix_length + plaintext.len() - padding;
    if cursor > data_end {
        return Err(invalid());
    }
    let mut fields = Vec::new();
    while cursor < data_end {
        let field = read_subscription_record_field(
            &primary_table,
            format_mode,
            cursor as u32,
            &plaintext[cursor - prefix_length..data_end - prefix_length],
        )?;
        let end = cursor + field.bytes_consumed;
        let start = end - field.bytes.len();
        fields.push(SubscriptionRecordFieldRange {
            stream_position: cursor as u32,
            payload: start - prefix_length..end - prefix_length,
            bytes_consumed: field.bytes_consumed,
        });
        cursor = end;
    }
    Ok(DecodedSubscriptionRecord {
        plaintext,
        primary_table,
        prefix_length,
        data_end,
        fields,
    })
}
const BASE: u64 = 0x10000000;
const DESCRIPTOR: u64 = 0x30000000;
const SOURCE: u64 = 0x31000000;
const KEY: u64 = 0x32000000;
const OUTPUT: u64 = 0x33000000;
const STACK: u64 = 0x50000008;
const MAX_BYTES: usize = 65536;
fn invalid() -> Error {
    Error::InvalidMaterialProfile("native subscription response operation")
}
macro_rules! require {
    ($a:expr,$msg:expr) => {
        if !$a {
            return Err(invalid());
        }
    };
    ($a:expr) => {
        if !$a {
            return Err(invalid());
        }
    };
}
macro_rules! require_eq {
    ($a:expr,$b:expr $(,$msg:expr)?) => {
        require!($a == $b)
    };
}
struct Profile {
    seed: bool,
    pages: &'static [u64],
    rom: &'static [u8],
    program: OperationProgram,
}
static SEED: Profile = Profile {
    seed: true,
    pages: &[
        0, 237568, 249856, 258048, 282624, 331776, 630784, 643072, 651264, 659456, 663552, 741376,
        761856, 860160, 991232, 1056768, 1310720, 1314816, 1331200, 2101248, 2174976, 2195456,
        2506752, 2555904,
    ],
    rom: include_bytes!("data/native_subscription_response_seed_rom.bin"),
    program: OperationProgram::new(
        include_bytes!("data/native_subscription_response_seed_ops.bin.lz4"),
        8981,
    ),
};
static BLOCKS: Profile = Profile {
    seed: false,
    pages: &[
        0, 4096, 188416, 233472, 286720, 319488, 323584, 339968, 593920, 610304, 622592, 651264,
        655360, 720896, 761856, 794624, 798720, 802816, 806912, 811008, 839680, 880640, 897024,
        970752, 1036288, 1040384, 1069056, 1073152, 1089536, 1318912, 1515520, 1519616, 1527808,
        1536000, 1540096, 1556480, 1585152, 1589248, 1593344, 2478080, 2498560, 2506752, 2519040,
        2547712, 2560000, 2564096, 2621440, 2629632, 2633728, 2654208, 2695168, 2699264, 2727936,
    ],
    rom: include_bytes!("data/native_subscription_response_blocks_rom.bin"),
    program: OperationProgram::new(
        include_bytes!("data/native_subscription_response_blocks_ops.bin.lz4"),
        14431,
    ),
};
fn init(m: &mut BTreeMap<u64, u8>, address: u64, data: &[u8]) {
    for (i, &b) in data.iter().enumerate() {
        m.insert(address + i as u64, b);
    }
}
fn mr(profile: &Profile, m: &BTreeMap<u64, u8>, address: u64, n: u8) -> R<u128> {
    let mut result = 0;
    for i in 0..n {
        let a = address.checked_add(u64::from(i)).ok_or_else(invalid)?;
        let value = if let Some(&v) = m.get(&a) {
            v
        } else {
            let offset = a.checked_sub(BASE).ok_or_else(invalid)?;
            let page = profile
                .pages
                .binary_search(&(offset & !4095))
                .map_err(|_| invalid())?;
            *profile
                .rom
                .get(page * 4096 + (offset & 4095) as usize)
                .ok_or_else(invalid)?
        };
        result |= u128::from(value) << (8 * i);
    }
    Ok(result)
}
fn mw(m: &mut BTreeMap<u64, u8>, address: u64, n: u8, value: u128) -> R<()> {
    let end = address.checked_add(u64::from(n)).ok_or_else(invalid)?;
    let allowed = [
        (DESCRIPTOR, DESCRIPTOR + 64),
        (KEY, KEY + 16),
        (OUTPUT, OUTPUT + MAX_BYTES as u64),
        (STACK - 65536, STACK + 16),
        (0x60000000, 0x60080000),
    ];
    require!(allowed.iter().any(|&(lo, hi)| address >= lo && end <= hi));
    for i in 0..n {
        m.insert(address + u64::from(i), (value >> (8 * i)) as u8);
    }
    Ok(())
}
fn rd(
    o: O,
    r: &[u64; 16],
    x: u128,
    m: &BTreeMap<u64, u8>,
    pc: u64,
    len: u8,
    profile: &Profile,
) -> R<u128> {
    Ok(match o.k {
        1 => {
            if o.r == 16 {
                x
            } else {
                u128::from(rr(r, o))
            }
        }
        2 => u128::from(o.v),
        3 => mr(profile, m, addr(o, r, pc, len), o.n)?,
        4 => u128::from(BASE.wrapping_add(o.v)),
        _ => return Err(invalid()),
    })
}
fn wr(
    o: O,
    value: u128,
    r: &mut [u64; 16],
    x: &mut u128,
    m: &mut BTreeMap<u64, u8>,
    pc: u64,
    len: u8,
) -> R<()> {
    match o.k {
        1 => {
            if o.r == 16 {
                *x = value
            } else {
                let w = u32::from(o.n) * 8;
                let v = value as u64;
                if w >= 32 {
                    r[o.r as usize] = v & mask(w)
                } else {
                    let target = &mut r[o.r as usize];
                    *target = (*target & !(mask(w) << o.s)) | ((v & mask(w)) << o.s)
                }
            }
        }
        3 => mw(m, addr(o, r, pc, len), o.n, value)?,
        _ => return Err(invalid()),
    }
    Ok(())
}
#[derive(Default)]
struct F {
    c: bool,
    z: bool,
    s: bool,
    o: bool,
    valid: u8,
}
const C: u8 = 1;
const Z: u8 = 2;
const S: u8 = 4;
const V: u8 = 8;
fn mask(w: u32) -> u64 {
    if w == 64 {
        u64::MAX
    } else {
        (1u64 << w) - 1
    }
}
fn sx(v: u64, w: u32) -> i128 {
    ((v as i128) << (128 - w)) >> (128 - w)
}
fn rr(r: &[u64; 16], o: O) -> u64 {
    (r[o.r as usize] >> o.s) & mask(u32::from(o.n) * 8)
}
fn addr(o: O, r: &[u64; 16], pc: u64, len: u8) -> u64 {
    let mut a = o.v;
    if o.b == 254 {
        a = a.wrapping_add(pc + u64::from(len));
    } else if o.b != 255 {
        a = a.wrapping_add(r[o.b as usize]);
    }
    if o.i != 255 {
        a = a.wrapping_add(r[o.i as usize].wrapping_mul(u64::from(o.c)));
    }
    a
}
fn flags_logic(f: &mut F, v: u64, w: u32) {
    f.c = false;
    f.o = false;
    f.z = v == 0;
    f.s = v & (1u64 << (w - 1)) != 0;
    f.valid = 15;
}
fn arithmetic(f: &mut F, a: u64, b: u64, w: u32, sub: bool, carry: u64) -> u64 {
    let mm = mask(w);
    let sum = if sub {
        (a as u128).wrapping_sub(b as u128 + carry as u128)
    } else {
        a as u128 + b as u128 + carry as u128
    };
    let v = sum as u64 & mm;
    f.c = if sub {
        (a as u128) < b as u128 + carry as u128
    } else {
        sum >> w != 0
    };
    f.o = if sub {
        (a ^ b) & (a ^ v) & (1u64 << (w - 1)) != 0
    } else {
        (!(a ^ b)) & (a ^ v) & (1u64 << (w - 1)) != 0
    };
    f.z = v == 0;
    f.s = v & (1u64 << (w - 1)) != 0;
    f.valid = 15;
    v
}
fn cond(f: &F, op: u8) -> R<bool> {
    let need = match op {
        21 | 22 | 28 | 29 => Z,
        23 | 27 => C,
        24 => C | Z,
        25 => S | V,
        26 => Z | S | V,
        _ => return Err(invalid()),
    };
    require_eq!(f.valid & need, need);
    Ok(match op {
        21 | 28 => f.z,
        22 | 29 => !f.z,
        23 | 27 => f.c,
        24 => !f.c && !f.z,
        25 => f.s != f.o,
        26 => !f.z && (f.s == f.o),
        _ => return Err(invalid()),
    })
}
fn run(profile: &Profile, input: &[u8], state: Option<(&[u8; 16], &[u8; 16])>) -> R<Vec<u8>> {
    let base = BASE;
    let mut r = [0u64; 16];
    r[5] = DESCRIPTOR;
    r[7] = STACK;
    let mut pc = base + if profile.seed { 0x439570 } else { 0x408230 };
    let output = if profile.seed { KEY } else { OUTPUT };
    let mut m = BTreeMap::new();
    init(&mut m, SOURCE, input);
    if profile.seed {
        require_eq!(input.len(), 16);
        init(&mut m, DESCRIPTOR, &output.to_le_bytes());
        init(&mut m, DESCRIPTOR + 8, &SOURCE.to_le_bytes());
        let selector =
            2u32.wrapping_add(((DESCRIPTOR ^ 0xae5033ef).wrapping_mul(0x16d528d1)) as u32);
        init(&mut m, DESCRIPTOR + 20, &selector.to_le_bytes());
    } else {
        let (iv, key) = state.ok_or_else(invalid)?;
        init(&mut m, KEY - 16, iv);
        init(&mut m, KEY, key);
        for (off, value) in [(0, SOURCE), (8, output), (16, KEY - 16), (32, KEY)] {
            init(&mut m, DESCRIPTOR + off, &value.to_le_bytes());
        }
        let multiplier = ((DESCRIPTOR ^ 0x770278c2).wrapping_mul(0xc0680d7)) as u32;
        init(&mut m, DESCRIPTOR + 24, &(9 ^ multiplier).to_le_bytes());
        init(
            &mut m,
            DESCRIPTOR + 40,
            &(input.len() as u32)
                .wrapping_add(0x54db0560)
                .wrapping_add(multiplier)
                .to_le_bytes(),
        );
        init(&mut m, STACK, &0x70000000u64.to_le_bytes());
    }
    let program = profile.program.as_slice();
    let mut index = program
        .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
        .map_err(|_| invalid())?;
    let mut x = 0u128;
    let mut f = F::default();
    let mut allocations = 0u64;
    let mut steps = 0usize;
    let limit = 200000usize + input.len() * 512;
    loop {
        steps += 1;
        require!(steps < limit);
        let ins = program[index];
        require_eq!(pc - base, u64::from(ins.pc));
        let mut next = pc + u64::from(ins.n);
        let op = ins.op;
        let dst = ins.a[0];
        let w = u32::from(dst.n) * 8;
        let read = |o: O| rd(o, &r, x, &m, pc, ins.n, profile);
        let mut value = None;
        match op {
            0 | 1 | 2 | 35 => value = Some(read(ins.a[1])?),
            3 => value = Some((read(ins.a[1])? as u32 as i32 as i64 as u64) as u128),
            4 => value = Some(u128::from(addr(ins.a[1], &r, pc, ins.n))),
            5 => r[0] = (r[0] as u32 as i32 as i64) as u64,
            6 | 7 | 32 | 33 => {
                let a = read(dst)? as u64 & mask(w);
                let b = read(ins.a[1])? as u64 & mask(w);
                let c = if op >= 32 {
                    require!(f.valid & C != 0, "undefined carry");
                    u64::from(f.c)
                } else {
                    0
                };
                value = Some(u128::from(arithmetic(
                    &mut f,
                    a,
                    b,
                    w,
                    op == 7 || op == 33,
                    c,
                )));
            }
            8 | 9 | 10 => {
                let a = read(dst)? as u64;
                let b = read(ins.a[1])? as u64;
                let v = (match op {
                    8 => a & b,
                    9 => a | b,
                    _ => a ^ b,
                }) & mask(w);
                flags_logic(&mut f, v, w);
                value = Some(u128::from(v));
            }
            11 => value = Some(!read(dst)?),
            12 => {
                let a = read(dst)? as u64 & mask(w);
                value = Some(u128::from(arithmetic(&mut f, 0, a, w, true, 0)));
            }
            13 => {
                let (a, b) = if ins.count == 3 {
                    (read(ins.a[1])?, read(ins.a[2])?)
                } else {
                    (read(dst)?, read(ins.a[1])?)
                };
                let p = sx(a as u64 & mask(w), w) * sx(b as u64 & mask(w), w);
                let v = p as u64 & mask(w);
                f.c = p != sx(v, w);
                f.o = f.c;
                f.valid = C | V;
                value = Some(u128::from(v));
            }
            14 | 15 | 16 | 17 | 18 => {
                let a = read(dst)? as u64 & mask(w);
                let count = read(ins.a[if op == 16 || op == 17 { 2 } else { 1 }])? as u32
                    & if w == 64 { 63 } else { 31 };
                let b = if op == 16 || op == 17 {
                    read(ins.a[1])? as u64 & mask(w)
                } else {
                    0
                };
                if count != 0 {
                    let c = if op == 18 { count % w } else { count };
                    if c != 0 {
                        require!(c <= w, "undefined shift result");
                        let v = match op {
                            14 => (a << c) & mask(w),
                            15 => a >> c,
                            16 => ((a << c) | (b >> (w - c))) & mask(w),
                            17 => ((a >> c) | (b << (w - c))) & mask(w),
                            18 => ((a << c) | (a >> (w - c))) & mask(w),
                            _ => return Err(invalid()),
                        };
                        if op == 18 {
                            f.c = v & 1 != 0;
                            f.valid |= C;
                            f.valid &= !V;
                            if c == 1 {
                                f.o = (v >> (w - 1) & 1) != u64::from(f.c);
                                f.valid |= V;
                            }
                        } else {
                            f.c = if op == 14 || op == 16 {
                                a >> (w - c) & 1 != 0
                            } else {
                                a >> (c - 1) & 1 != 0
                            };
                            f.z = v == 0;
                            f.s = v >> (w - 1) & 1 != 0;
                            f.valid = C | Z | S;
                            if c == 1 {
                                f.o = if op == 14 || op == 16 {
                                    (v >> (w - 1) & 1) != u64::from(f.c)
                                } else {
                                    (a ^ (v)) >> (w - 1) & 1 != 0
                                };
                                f.valid |= V;
                            }
                        }
                        value = Some(u128::from(v));
                    }
                }
            }
            19 => {
                let a = read(dst)? as u64 & mask(w);
                let b = read(ins.a[1])? as u64 & mask(w);
                arithmetic(&mut f, a, b, w, true, 0);
            }
            20 => {
                let v = (read(dst)? & read(ins.a[1])?) as u64 & mask(w);
                flags_logic(&mut f, v, w);
            }
            21..=26 => value = Some(u128::from(cond(&f, op)?)),
            27..=29 => {
                if cond(&f, op)? {
                    value = Some(read(ins.a[1])?);
                }
            }
            30 => next = read(dst)? as u64,
            31 => {
                require!(profile.seed);
                require_eq!(read(dst)? as u64, base + 0x6ffe40);
                require!(r[5] > 0 && r[5] <= 65536 && allocations < 8);
                mw(&mut m, r[7] - 8, 8, u128::from(next))?;
                r[0] = 0x60000000 + allocations * 0x10000;
                allocations += 1;
            }
            34 => value = Some(read(dst)? ^ read(ins.a[1])?),
            36 => {
                let v = read(dst)?;
                r[7] -= 8;
                mw(&mut m, r[7], 8, v)?;
            }
            37 => {}
            38 => {
                if cond(&f, 24)? {
                    value = Some(read(ins.a[1])?);
                }
            }
            39 => {
                require_eq!(w, 64);
                let product = u128::from(r[0]) * read(dst)?;
                r[0] = product as u64;
                r[3] = (product >> 64) as u64;
                f.c = r[3] != 0;
                f.o = f.c;
                f.valid = C | V;
            }
            40 => value = Some(u128::from(!cond(&f, 24)?)),
            41 => value = Some(u128::from(!cond(&f, 23)?)),
            42 => {
                let v = mr(profile, &m, r[7], 8)?;
                r[7] += 8;
                value = Some(v);
            }
            43 => {
                next = mr(profile, &m, r[7], 8)? as u64;
                r[7] += 8;
            }
            _ => return Err(invalid()),
        }
        if let Some(v) = value {
            wr(dst, v, &mut r, &mut x, &mut m, pc, ins.n)?;
        }
        pc = next;
        if (profile.seed && ins.pc == 0x4425e9) || pc == 0x70000000 {
            break;
        }
        require!(pc >= base && pc < base + 0x700000);
        if index + 1 < program.len() && u64::from(program[index + 1].pc) == pc - base {
            index += 1;
        } else {
            index = program
                .binary_search_by_key(&((pc - base) as u32), |i| i.pc)
                .map_err(|_| invalid())?;
        }
    }
    require!(allocations == if profile.seed { 8 } else { 0 });
    (0..input.len())
        .map(|i| mr(profile, &m, output + i as u64, 1).map(|v| v as u8))
        .collect()
}
pub(super) const ACCOUNT_RECORD_IV: [u8; 16] = [
    12, 64, 199, 150, 24, 100, 28, 187, 233, 20, 44, 41, 83, 68, 140, 233,
];
/// Process block-aligned ciphertext with matching SDK-profile retained inputs.
///
/// `source_material` and `chaining_state` are explicit sixteen-byte protocol
/// inputs from the matching request. The output is an unverified intermediate;
/// successful processing does not establish authenticity or entitlement.
pub fn decode_subscription_response_blocks(
    source_material: &[u8; 16],
    chaining_state: &[u8; 16],
    ciphertext: &[u8],
) -> R<Vec<u8>> {
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 || ciphertext.len() > MAX_BYTES {
        return Err(Error::InvalidLength("native subscription response blocks"));
    }
    let key: [u8; 16] = run(&SEED, source_material, None)?
        .try_into()
        .map_err(|_| invalid())?;
    run(&BLOCKS, ciphertext, Some((chaining_state, &key)))
}
/// Process the block span of the supported native response profile.
///
/// The chaining bytes are immutable algorithm data, independently traced to
/// CoreFP cc75fb416f3f at image offset 0xD10. Only the matching per-request
/// source material and ciphertext must be supplied. Header validation, record
/// authentication and importing account keys remain separate operations.
pub fn decode_subscription_response_payload(
    source_material: &[u8; 16],
    ciphertext: &[u8],
) -> R<Vec<u8>> {
    const CHAINING_STATE: [u8; 16] = [
        215, 160, 238, 115, 198, 129, 249, 97, 45, 246, 224, 186, 253, 85, 95, 111,
    ];
    decode_subscription_response_blocks(source_material, &CHAINING_STATE, ciphertext)
}
/// Derive the supported response's explicit source bytes from logical material.
///
/// The account ID is serialized big endian before the 255-byte derived request
/// material and hashed with MD5. The final XOR is immutable algorithm data.
/// For fresh device and request state, use the request-based derivation below.
/// This function neither loads a captured default nor authenticates a response.
pub fn derive_subscription_response_source(account_id: u64, material: &[u8; 255]) -> [u8; 16] {
    let mut message = [0u8; 263];
    message[..8].copy_from_slice(&account_id.to_be_bytes());
    message[8..].copy_from_slice(material);
    let mut digest = crate::digest::md5(&message).expect("fixed bounded response message");
    const XOR: [u8; 16] = [
        10, 225, 200, 51, 177, 93, 25, 54, 253, 39, 95, 64, 3, 88, 179, 82,
    ];
    for (i, b) in digest.iter_mut().enumerate() {
        *b ^= XOR[i];
    }
    digest
}
/// Process response blocks after deriving their source from matching material.
/// The result remains an unverified native intermediate, not imported keys.
pub fn decode_subscription_response_from_material(
    account_id: u64,
    material: &[u8; 255],
    ciphertext: &[u8],
) -> R<Vec<u8>> {
    decode_subscription_response_payload(
        &derive_subscription_response_source(account_id, material),
        ciphertext,
    )
}
/// Construct logical response material from the device and the matching request.
/// `auxiliary` is the fresh 48-byte record transmitted in that request. It must
/// be retained until its response is processed; a new nonce changes the result.
pub fn derive_subscription_response_material(
    device_f1: &[u8; 18],
    auxiliary: &[u8; 48],
) -> [u8; 255] {
    super::native_subscription_response_material::build_material(device_f1, auxiliary)
}
/// Derive response source bytes without captured intermediate material.
pub fn derive_subscription_response_source_from_request(
    device_f1: &[u8; 18],
    account_id: u64,
    auxiliary: &[u8; 48],
) -> [u8; 16] {
    derive_subscription_response_source(
        account_id,
        &derive_subscription_response_material(device_f1, auxiliary),
    )
}
/// Process the supported response block span using matching owned request state.
/// The output still requires record parsing, authentication and account import.
pub fn decode_subscription_response_with_request(
    device_f1: &[u8; 18],
    account_id: u64,
    auxiliary: &[u8; 48],
    ciphertext: &[u8],
) -> R<Vec<u8>> {
    decode_subscription_response_payload(
        &derive_subscription_response_source_from_request(device_f1, account_id, auxiliary),
        ciphertext,
    )
}
/// Derive the two logical values produced by the supported response-record stage.
/// The first is the AES key supplied to the observed CBC consumer. The second
/// is the HMAC-SHA1 key, obtained from the observed 48-byte-message MD5.
/// This derivation does not authenticate or import account records.
pub fn derive_subscription_record_values(
    device_f1: &[u8; 18],
    parameter: &[u8; 13],
) -> ([u8; 16], [u8; 16]) {
    derive_account_record_values(device_f1, parameter).expect("fixed supported parameter length")
}
/// Derive logical CBC and MAC keys for a bounded, explicit record parameter.
/// This does not authenticate the parameter or select an account record.
pub fn derive_account_record_values(
    device_f1: &[u8; 18],
    parameter: &[u8],
) -> R<([u8; 16], [u8; 16])> {
    let material =
        super::native_aac_material::build_account_record_material_message(device_f1, parameter)?;
    let digest = crate::digest::md5_255(&material).expect("fixed record material");
    let block = super::native_aac_account::derive_disk_key_from_digest(&digest);
    const PREFIX: [u8; 16] = [
        206, 181, 195, 239, 104, 186, 97, 23, 221, 194, 143, 172, 190, 202, 20, 105,
    ];
    const SUFFIX: [u8; 16] = [
        72, 163, 41, 213, 23, 2, 64, 162, 199, 59, 160, 140, 63, 111, 88, 171,
    ];
    const XOR: [u8; 16] = [
        199, 164, 187, 198, 103, 183, 92, 219, 82, 202, 41, 112, 53, 141, 220, 29,
    ];
    let mut message = [0u8; 48];
    message[..16].copy_from_slice(&PREFIX);
    message[32..].copy_from_slice(&SUFFIX);
    for i in 0..16 {
        message[16 + i] = digest[i] ^ XOR[i];
    }
    let second = crate::digest::md5(&message).expect("fixed record digest message");
    Ok((block, second))
}
/// Decrypt the supported response-record ciphertext with its matching device
/// and thirteen-byte parameter. Returns unverified plaintext: envelope and
/// authentication checks must precede account import.
pub fn decrypt_subscription_record_payload(
    device_f1: &[u8; 18],
    parameter: &[u8; 13],
    ciphertext: &[u8],
) -> R<Vec<u8>> {
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 || ciphertext.len() > MAX_BYTES {
        return Err(Error::InvalidLength("native subscription record blocks"));
    }
    let (key, _) = derive_subscription_record_values(device_f1, parameter);
    let mut output = ciphertext.to_vec();
    super::native_aac_account::decrypt_disk_payload_in_place(
        &key,
        &ACCOUNT_RECORD_IV,
        &mut output,
    )?;
    Ok(output)
}
/// Authenticate and decrypt the supported inner response record.
/// `message` starts at its four-byte control word and ends with its authenticated
/// marker byte. Its value is authenticated, not fixed. `tag` is the following twenty bytes. The outer
/// response envelope and its separate authentication field are not checked here.
/// Successful opening still does not parse, register or persist account keys.
pub fn open_subscription_record(
    device_f1: &[u8; 18],
    message: &[u8],
    tag: &[u8; 20],
) -> R<Vec<u8>> {
    if message.len() < 22 || message.len() > MAX_BYTES + 21 {
        return Err(Error::InvalidLength("native subscription record"));
    }
    let parameter_len = message[4] as usize;
    let cipher_start = 4 + parameter_len;
    if !(1..=16).contains(&parameter_len)
        || message.len() <= cipher_start + 1
        || (message.len() - cipher_start - 1) % 16 != 0
    {
        return Err(Error::InvalidLength(
            "native account record parameter or blocks",
        ));
    }
    let word = u32::from_be_bytes(message[..4].try_into().expect("checked record header"));
    if word & 0x0ffffffd != 0x000a0000 {
        return Err(Error::InvalidMaterialProfile(
            "native subscription record header",
        ));
    }
    let parameter = &message[4..cipher_start];
    let (key, mac_key) = derive_account_record_values(device_f1, parameter)?;
    let actual = crate::digest::hmac_sha1(message, &mac_key);
    let mismatch = actual.iter().zip(tag).fold(0u8, |a, (&x, &y)| a | (x ^ y));
    if mismatch != 0 {
        return Err(Error::InvalidMaterialProfile(
            "native subscription record authentication",
        ));
    }
    let mut output = message[cipher_start..message.len() - 1].to_vec();
    super::native_aac_account::decrypt_disk_payload_in_place(
        &key,
        &ACCOUNT_RECORD_IV,
        &mut output,
    )?;
    Ok(output)
}
/// Open one complete common record with its trailing twenty-byte MAC.
/// The caller supplies an exact record boundary. No outer response framing,
/// account selection, or logical key registration is inferred by this reader.
pub fn open_account_record(device_f1: &[u8; 18], record: &[u8]) -> R<Vec<u8>> {
    let end = record
        .len()
        .checked_sub(20)
        .ok_or(Error::Truncated("native account record MAC"))?;
    let tag: &[u8; 20] = record[end..].try_into().expect("fixed MAC span");
    open_subscription_record(device_f1, &record[..end], tag)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn authenticated_record_accepts_a_full_padding_block_without_weakening_its_mac() {
        let device = [0x42; 18];
        let constructor = 21;
        // Build an account-free record whose meaningful plaintext ends exactly
        // on a block boundary. The wire encoder can still append a full block.
        let (parameter, plain_length) = (0u8..=255)
            .find_map(|seed| {
                let mut parameter = [seed; 10];
                parameter[0] = parameter.len() as u8;
                let table =
                    derive_subscription_decoder_table(&device, &parameter, constructor).unwrap();
                let end = initial_subscription_record_position(&table, 518, parameter.len())
                    .unwrap() as usize;
                let plain_length = end - 4 - parameter.len();
                (plain_length % 16 == 0).then_some((parameter, plain_length))
            })
            .expect("synthetic block-aligned header");
        let (key, mac_key) = derive_account_record_values(&device, &parameter).unwrap();
        let make_record = |padding: u8| {
            let mut plain = vec![0; plain_length];
            plain[8..12].copy_from_slice(&constructor.to_be_bytes());
            // Native padding bytes are arbitrary, rather than PKCS#7 values.
            plain.extend(vec![0xa5; usize::from(padding)]);
            let encrypted =
                super::super::crypto::cbc_encrypt(&plain, &key, &ACCOUNT_RECORD_IV).unwrap();
            let mut message = vec![0, 10, 0, 2];
            message.extend(parameter);
            message.extend(encrypted);
            message.push(padding);
            let tag = crate::digest::hmac_sha1(&message, &mac_key);
            (message, tag)
        };
        for padding in [0, 16] {
            let (message, tag) = make_record(padding);
            let opened = open_subscription_record_fields(&device, &message, &tag, 518).unwrap();
            assert!(opened.fields().is_empty());
            assert_eq!(opened.data_end(), opened.prefix_length() + plain_length);
            let mut corrupted = message.clone();
            corrupted[parameter.len() + 4] ^= 1;
            assert!(open_subscription_record_fields(&device, &corrupted, &tag, 518).is_err());
            let mut wrong_tag = tag;
            wrong_tag[0] ^= 1;
            assert!(open_subscription_record_fields(&device, &message, &wrong_tag, 518).is_err());
        }
        let (mut message, _) = make_record(16);
        *message.last_mut().unwrap() = 17;
        let tag = crate::digest::hmac_sha1(&message, &mac_key);
        assert!(open_subscription_record_fields(&device, &message, &tag, 518).is_err());
    }
    #[test]
    fn response_envelope_matches_independent_hmac_and_rejects_corruption() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_envelope.json"
        ))
        .unwrap();
        let decode = |s: &str| {
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        };
        for v in vectors.as_array().unwrap() {
            let body = decode(v["body_hex"].as_str().unwrap());
            let inner = decode(v["inner_hex"].as_str().unwrap());
            assert_eq!(
                authenticate_subscription_response_envelope(&body).unwrap(),
                inner
            );
            let authenticated_end = body.len() - usize::from(body[0]);
            for offset in 1..authenticated_end {
                let mut bad = body.clone();
                bad[offset] ^= 1;
                assert!(authenticate_subscription_response_envelope(&bad).is_err());
            }
            for length in 0..body.len() {
                assert!(authenticate_subscription_response_envelope(&body[..length]).is_err());
            }
            let mut bad = body.clone();
            bad[0] = 255;
            assert!(authenticate_subscription_response_envelope(&bad).is_err());
            // Padding contents are arbitrary, not PKCS#7 padding values.
            let mut other_padding = body.clone();
            other_padding[authenticated_end..].fill(0xa5);
            assert_eq!(
                authenticate_subscription_response_envelope(&other_padding).unwrap(),
                inner
            );
        }
        // A complete padding block can be appended to an already aligned
        // envelope. Neither its bytes nor the count byte belong to the MAC.
        let mut full_padding = decode(vectors[0]["body_hex"].as_str().unwrap());
        assert_eq!(full_padding[0], 0);
        let inner = authenticate_subscription_response_envelope(&full_padding)
            .unwrap()
            .to_vec();
        full_padding[0] = 16;
        full_padding.extend(0..16);
        assert_eq!(
            authenticate_subscription_response_envelope(&full_padding).unwrap(),
            inner
        );
        full_padding[0] = 17;
        assert!(authenticate_subscription_response_envelope(&full_padding).is_err());
        // Authentication alone must not enable a different envelope profile.
        let mut body = decode(vectors[0]["body_hex"].as_str().unwrap());
        body[4] ^= 1;
        let end = body.len() - 20;
        let tag = crate::digest::hmac_sha1(&body[1..end], &RESPONSE_ENVELOPE_MAC_KEY);
        body[end..].copy_from_slice(&tag);
        assert!(authenticate_subscription_response_envelope(&body).is_err());
    }

    #[test]
    fn padded_record_word_matches_native_cursor_and_consumption() {
        let words: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_record_word.json"
        ))
        .unwrap();
        let framing: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_record_word_framing.json"
        ))
        .unwrap();
        let decode = |s: &str| {
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        };
        for v in framing.as_array().unwrap() {
            let word = &words[v["word_vector_index"].as_u64().unwrap() as usize];
            let primary = decode(word["primary_hex"].as_str().unwrap());
            let mut field = vec![0; v["leading_padding"].as_u64().unwrap() as usize];
            field.extend(decode(word["input_hex"].as_str().unwrap()));
            field.extend(vec![0; v["trailing_padding"].as_u64().unwrap() as usize]);
            let cursor = v["stream_position"].as_u64().unwrap() as u32;
            let expected = DecodedSubscriptionWord {
                value: word["expected_word"].as_u64().unwrap() as u32,
                bytes_consumed: v["bytes_consumed"].as_u64().unwrap() as usize,
            };
            assert_eq!(
                read_subscription_record_word(&primary, 518, cursor, &field).unwrap(),
                expected
            );
            for length in 0..field.len() {
                assert!(
                    read_subscription_record_word(&primary, 518, cursor, &field[..length]).is_err()
                );
            }
            assert!(read_subscription_record_word(&primary, 0, cursor, &field).is_err());
            if expected.value != 0 {
                assert!(read_subscription_record_field(&primary, 518, cursor, &field).is_err());
            }
        }
    }

    #[test]
    fn record_word_matches_varied_original_instruction_readers() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_record_word.json"
        ))
        .unwrap();
        let decode = |s: &str| {
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        };
        for v in vectors.as_array().unwrap() {
            let primary = decode(v["primary_hex"].as_str().unwrap());
            let input: [u8; 8] = decode(v["input_hex"].as_str().unwrap()).try_into().unwrap();
            assert_eq!(
                decode_subscription_record_word(&primary, &input).unwrap(),
                v["expected_word"].as_u64().unwrap() as u32
            );
        }
        assert!(decode_subscription_record_word(&[], &[0; 8]).is_err());
    }

    #[test]
    fn secondary_table_matches_varied_original_instruction_references() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_decoder_secondary.json"
        ))
        .unwrap();
        let decode = |s: &str| {
            (0..s.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
                .collect::<Vec<_>>()
        };
        for v in vectors.as_array().unwrap() {
            let primary = decode(v["primary_hex"].as_str().unwrap());
            let expected = decode(v["secondary_hex"].as_str().unwrap());
            assert_eq!(
                derive_subscription_decoder_secondary_table(
                    &primary,
                    v["constructor_parameter"].as_u64().unwrap() as u32
                )
                .unwrap(),
                expected,
                "{}",
                v["name"]
            );
        }
    }

    #[test]
    fn secondary_table_rejects_bad_sizes_and_exhausted_candidate_streams() {
        assert!(derive_subscription_decoder_secondary_table(&[], 1).is_err());
        assert!(derive_subscription_decoder_secondary_table(&[0; 672], u32::MAX).is_err());
        // Bound retries for an artificial input with no acceptable successor.
        // Return an error after one complete pass through the source.
        assert!(derive_subscription_decoder_secondary_table(&[0; 672], 1).is_err());
    }

    #[test]
    fn public_vector_matches_independent_original_operation() {
        let source = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];
        let iv = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
        let ciphertext = [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23,
            24, 25, 26, 27, 28, 29, 30, 31,
        ];
        let expected = [
            185, 114, 119, 237, 183, 82, 118, 210, 37, 211, 4, 146, 43, 212, 238, 120, 115, 189,
            106, 14, 141, 161, 162, 51, 102, 89, 122, 62, 239, 1, 75, 56,
        ];
        assert_eq!(
            decode_subscription_response_blocks(&source, &iv, &ciphertext).unwrap(),
            expected
        );
    }
    #[test]
    fn invalid_block_lengths_fail_before_processing() {
        for input in [vec![], vec![0; 15], vec![0; 17], vec![0; MAX_BYTES + 16]] {
            assert!(matches!(
                decode_subscription_response_blocks(&[0; 16], &[0; 16], &input),
                Err(Error::InvalidLength(_))
            ));
        }
    }
    #[test]
    fn logical_material_source_matches_independent_md5_vector() {
        let material = std::array::from_fn(|i| i as u8);
        assert_eq!(
            derive_subscription_response_source(0x0102030405060708, &material),
            [2, 167, 116, 230, 211, 248, 141, 20, 226, 161, 133, 187, 70, 249, 14, 28]
        );
    }
    #[test]
    fn request_material_matches_independent_llvm_and_python_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_response_material.json"
        ))
        .unwrap();
        for vector in vectors.as_array().unwrap() {
            let device = std::array::from_fn(|i| vector["device_f1"][i].as_u64().unwrap() as u8);
            let auxiliary = std::array::from_fn(|i| vector["auxiliary"][i].as_u64().unwrap() as u8);
            let expected: Vec<u8> = vector["material"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let material = derive_subscription_response_material(&device, &auxiliary);
            assert_eq!(
                material.as_slice(),
                expected.as_slice(),
                "material: {}",
                vector["name"]
            );
            let expected_source: Vec<u8> = vector["source"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(
                derive_subscription_response_source_from_request(
                    &device,
                    vector["account_id"].as_u64().unwrap(),
                    &auxiliary
                )
                .as_slice(),
                expected_source.as_slice(),
                "source: {}",
                vector["name"]
            );
        }
    }
    #[test]
    fn response_record_values_match_independent_llvm_hashlib_aes_vectors() {
        let vectors: serde_json::Value = serde_json::from_str(include_str!(
            "../client/testdata/native_subscription_record_values.json"
        ))
        .unwrap();
        for v in vectors.as_array().unwrap() {
            let hardware = std::array::from_fn(|i| v["hardware18"][i].as_u64().unwrap() as u8);
            let parameter: Vec<u8> = v["parameter"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let expected: Vec<u8> = v["material255"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            assert_eq!(
                super::super::native_aac_material::build_account_record_material_message(
                    &hardware, &parameter
                )
                .unwrap()
                .as_slice(),
                expected.as_slice(),
                "material {}",
                v["name"]
            );
            let cipher: Vec<u8> = v["ciphertext32"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let plaintext: Vec<u8> = v["plaintext32"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            if parameter.len() == 13 {
                assert_eq!(
                    decrypt_subscription_record_payload(
                        &hardware,
                        parameter.as_slice().try_into().unwrap(),
                        &cipher
                    )
                    .unwrap(),
                    plaintext
                );
            }
            let message: Vec<u8> = v["record_message"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| v.as_u64().unwrap() as u8)
                .collect();
            let tag: [u8; 20] = std::array::from_fn(|i| v["record_tag"][i].as_u64().unwrap() as u8);
            assert_eq!(
                open_subscription_record(&hardware, &message, &tag).unwrap(),
                plaintext
            );
            let mut complete = message.clone();
            complete.extend(tag);
            assert_eq!(
                open_account_record(&hardware, &complete).unwrap(),
                plaintext
            );
            let mut changed = message.clone();
            changed[4 + parameter.len()] ^= 1;
            assert!(open_subscription_record(&hardware, &changed, &tag).is_err());
            let mut wrong = tag;
            wrong[0] ^= 1;
            assert!(open_subscription_record(&hardware, &message, &wrong).is_err());
            let mut changed_marker = message.clone();
            let last = changed_marker.len() - 1;
            changed_marker[last] ^= 1;
            assert!(open_subscription_record(&hardware, &changed_marker, &tag).is_err());
            let mut wrong_device = hardware;
            wrong_device[0] ^= 1;
            assert!(open_subscription_record(&wrong_device, &message, &tag).is_err());
            let (first, second) = derive_account_record_values(&hardware, &parameter).unwrap();
            for (actual, name) in [(first, "first16"), (second, "second16")] {
                let expected: Vec<u8> = v[name]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|v| v.as_u64().unwrap() as u8)
                    .collect();
                assert_eq!(
                    actual.as_slice(),
                    expected.as_slice(),
                    "{} {}",
                    name,
                    v["name"]
                );
            }
        }
    }
}

#[cfg(test)]
#[test]
fn compact_program_matches_original_fields() {
    SEED.program.assert_matches_original(include_bytes!(
        "data/native_subscription_response_seed_ops.bin"
    ));
    BLOCKS.program.assert_matches_original(include_bytes!(
        "data/native_subscription_response_blocks_ops.bin"
    ));
}
