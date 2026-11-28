//! Bounded single-track CBCS fMP4 fragment indexing. Offsets remain relative
//! to the supplied bytes; explicit absolute-file base offsets are rejected.
use super::cbcs::{
    parse_senc_payload, InitializationVector, ProtectionError as Error, SampleEncryption,
    TrackEncryption,
};

#[derive(Clone, Copy, Debug)]
pub struct FragmentDefaults {
    pub track_id: u32,
    pub description: u32,
    pub duration: u32,
    pub size: u32,
    pub flags: u32,
}

#[derive(Debug)]
pub struct FragmentSample {
    pub offset: usize,
    pub size: usize,
    pub decode_time: u64,
    pub duration: u32,
    pub composition_offset: i64,
    pub sync: bool,
    pub encryption: SampleEncryption,
}

#[derive(Clone, Copy)]
struct Atom {
    kind: [u8; 4],
    start: usize,
    body: usize,
    end: usize,
}
fn atoms(data: &[u8], mut position: usize, end: usize) -> Result<Vec<Atom>, Error> {
    let mut result = Vec::new();
    while position < end {
        let start = position;
        let head = data
            .get(position..position.checked_add(8).ok_or(Error::SampleBounds)?)
            .filter(|_| position + 8 <= end)
            .ok_or(Error::Truncated)?;
        let mut size = u64::from(u32::from_be_bytes(head[..4].try_into().unwrap()));
        position += 8;
        if size == 1 {
            size = read64(data, &mut position, end)?;
        }
        if size == 0 {
            size = (end - start) as u64;
        }
        let size = usize::try_from(size).map_err(|_| Error::SampleBounds)?;
        let stop = start
            .checked_add(size)
            .filter(|n| *n <= end && *n >= position)
            .ok_or(Error::SampleBounds)?;
        result.push(Atom {
            kind: head[4..].try_into().unwrap(),
            start,
            body: position,
            end: stop,
        });
        position = stop;
    }
    Ok(result)
}
fn take<'a>(
    data: &'a [u8],
    position: &mut usize,
    end: usize,
    length: usize,
) -> Result<&'a [u8], Error> {
    let stop = position
        .checked_add(length)
        .filter(|n| *n <= end)
        .ok_or(Error::Truncated)?;
    let bytes = data.get(*position..stop).ok_or(Error::Truncated)?;
    *position = stop;
    Ok(bytes)
}
fn read32(data: &[u8], p: &mut usize, end: usize) -> Result<u32, Error> {
    Ok(u32::from_be_bytes(
        take(data, p, end, 4)?.try_into().unwrap(),
    ))
}
fn read64(data: &[u8], p: &mut usize, end: usize) -> Result<u64, Error> {
    Ok(u64::from_be_bytes(
        take(data, p, end, 8)?.try_into().unwrap(),
    ))
}
fn single(atoms: &[Atom], kind: [u8; 4]) -> Result<Atom, Error> {
    let mut matches = atoms.iter().filter(|a| a.kind == kind);
    let first = *matches.next().ok_or(Error::InvalidFields)?;
    if matches.next().is_some() {
        return Err(Error::InvalidFields);
    }
    Ok(first)
}
fn finish(position: usize, end: usize) -> Result<(), Error> {
    if position != end {
        Err(Error::TrailingData)
    } else {
        Ok(())
    }
}

/// Index all moofs in one downloaded video segment. Every traf must match the
/// initialized track; key rotation/sample groups and parameter overrides fail
/// closed until their metadata is explicitly supported. No key is acquired.
pub fn parse_fragment(
    data: &[u8],
    defaults: FragmentDefaults,
    encryption: &TrackEncryption,
) -> Result<Vec<FragmentSample>, Error> {
    if defaults.track_id == 0 {
        return Err(Error::InvalidFields);
    }
    let roots = atoms(data, 0, data.len())?;
    let mdats: Vec<_> = roots.iter().filter(|a| a.kind == *b"mdat").collect();
    let moofs: Vec<_> = roots.iter().filter(|a| a.kind == *b"moof").collect();
    if mdats.is_empty() || moofs.is_empty() {
        return Err(Error::InvalidFields);
    }
    let mut samples: Vec<FragmentSample> = Vec::new();
    for moof in moofs {
        let children = atoms(data, moof.body, moof.end)?;
        let traf = single(&children, *b"traf")?;
        let fields = atoms(data, traf.body, traf.end)?;
        if fields
            .iter()
            .any(|a| [b"sgpd", b"sbgp", b"uuid"].contains(&&a.kind))
        {
            return Err(Error::InvalidFields);
        }
        let tfhd = single(&fields, *b"tfhd")?;
        let mut p = tfhd.body;
        let flags = read32(data, &mut p, tfhd.end)?;
        if flags & !0x02003a != 0 || flags & 0x020000 == 0 {
            return Err(Error::InvalidFields);
        }
        if read32(data, &mut p, tfhd.end)? != defaults.track_id {
            return Err(Error::InvalidFields);
        }
        let description = if flags & 2 != 0 {
            read32(data, &mut p, tfhd.end)?
        } else {
            defaults.description
        };
        if description != 1 {
            return Err(Error::InvalidFields);
        }
        let duration = if flags & 8 != 0 {
            read32(data, &mut p, tfhd.end)?
        } else {
            defaults.duration
        };
        let size = if flags & 16 != 0 {
            read32(data, &mut p, tfhd.end)?
        } else {
            defaults.size
        };
        let sample_flags = if flags & 32 != 0 {
            read32(data, &mut p, tfhd.end)?
        } else {
            defaults.flags
        };
        finish(p, tfhd.end)?;
        let tfdt = single(&fields, *b"tfdt")?;
        p = tfdt.body;
        let mut time = match read32(data, &mut p, tfdt.end)? {
            0 => u64::from(read32(data, &mut p, tfdt.end)?),
            0x01000000 => read64(data, &mut p, tfdt.end)?,
            _ => return Err(Error::UnsupportedVersion),
        };
        finish(p, tfdt.end)?;
        if samples
            .last()
            .is_some_and(|s| time < s.decode_time + u64::from(s.duration))
        {
            return Err(Error::InvalidFields);
        }
        // Parse run entries first, then bind inline SENC entries in run order.
        let mut runs = Vec::new();
        let mut previous_end = None;
        for trun in fields.iter().filter(|a| a.kind == *b"trun") {
            p = trun.body;
            let full = read32(data, &mut p, trun.end)?;
            let version = full >> 24;
            let flags = full & 0xffffff;
            if version > 1 || flags & !0xf05 != 0 || flags & 0x404 == 0x404 {
                return Err(Error::InvalidFields);
            }
            let count = read32(data, &mut p, trun.end)? as usize;
            if count == 0 || count > 1_000_000usize.saturating_sub(samples.len() + runs.len()) {
                return Err(Error::TooManySamples);
            }
            let mut offset = if flags & 1 != 0 {
                let relative = read32(data, &mut p, trun.end)? as i32;
                moof.start
                    .checked_add_signed(relative as isize)
                    .ok_or(Error::SampleBounds)?
            } else {
                previous_end.ok_or(Error::InvalidFields)?
            };
            let first_flags = if flags & 4 != 0 {
                Some(read32(data, &mut p, trun.end)?)
            } else {
                None
            };
            let words = (flags & 0xf00).count_ones() as usize;
            if p.checked_add(count * words * 4) != Some(trun.end) {
                return Err(Error::Truncated);
            }
            for index in 0..count {
                let duration = if flags & 0x100 != 0 {
                    read32(data, &mut p, trun.end)?
                } else {
                    duration
                };
                let size = if flags & 0x200 != 0 {
                    read32(data, &mut p, trun.end)?
                } else {
                    size
                } as usize;
                let flags = if flags & 0x400 != 0 {
                    read32(data, &mut p, trun.end)?
                } else if index == 0 {
                    first_flags.unwrap_or(sample_flags)
                } else {
                    sample_flags
                };
                let composition_offset = if full & 0x800 != 0 {
                    let value = read32(data, &mut p, trun.end)?;
                    if version == 1 {
                        i64::from(value as i32)
                    } else {
                        i64::from(value)
                    }
                } else {
                    0
                };
                let end = offset.checked_add(size).ok_or(Error::SampleBounds)?;
                if duration == 0
                    || size == 0
                    || !mdats.iter().any(|a| a.body <= offset && end <= a.end)
                {
                    return Err(Error::SampleBounds);
                }
                runs.push((
                    offset,
                    size,
                    time,
                    duration,
                    composition_offset,
                    flags & 0x01010000 == 0,
                ));
                time = time
                    .checked_add(u64::from(duration))
                    .ok_or(Error::SampleBounds)?;
                offset = end;
            }
            finish(p, trun.end)?;
            previous_end = Some(offset);
        }
        if runs.is_empty() {
            return Err(Error::InvalidFields);
        }
        let senc = single(&fields, *b"senc")?;
        let sizes: Vec<_> = runs.iter().map(|r| r.1).collect();
        let entries = parse_senc_payload(&data[senc.body..senc.end], encryption, &sizes)?;
        validate_auxiliary(data, &fields, *moof, senc, encryption, &entries)?;
        for ((offset, size, decode_time, duration, composition_offset, sync), encryption) in
            runs.into_iter().zip(entries)
        {
            samples.push(FragmentSample {
                offset,
                size,
                decode_time,
                duration,
                composition_offset,
                sync,
                encryption,
            });
        }
    }
    let mut spans: Vec<_> = samples
        .iter()
        .map(|s| (s.offset, s.offset + s.size))
        .collect();
    spans.sort_unstable();
    if spans.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err(Error::SampleBounds);
    }
    Ok(samples)
}

fn validate_auxiliary(
    data: &[u8],
    fields: &[Atom],
    moof: Atom,
    senc: Atom,
    track: &TrackEncryption,
    entries: &[SampleEncryption],
) -> Result<(), Error> {
    let has_sizes = fields.iter().any(|a| a.kind == *b"saiz");
    let has_offsets = fields.iter().any(|a| a.kind == *b"saio");
    if !has_sizes && !has_offsets {
        return Ok(());
    }
    let saiz = single(fields, *b"saiz")?;
    let mut p = saiz.body;
    if read32(data, &mut p, saiz.end)? != 0 {
        return Err(Error::InvalidFields);
    }
    let default = take(data, &mut p, saiz.end, 1)?[0] as usize;
    if read32(data, &mut p, saiz.end)? as usize != entries.len() {
        return Err(Error::SampleBounds);
    }
    let subsamples = data[senc.body + 3] & 2 != 0;
    let iv = match track.iv {
        InitializationVector::Constant(_) => 0,
        InitializationVector::PerSample { bytes } => usize::from(bytes),
    };
    for entry in entries {
        let expected = iv
            + if subsamples {
                2 + 6 * entry.subsamples().len()
            } else {
                0
            };
        let actual = if default == 0 {
            take(data, &mut p, saiz.end, 1)?[0] as usize
        } else {
            default
        };
        if actual != expected {
            return Err(Error::InvalidFields);
        }
    }
    finish(p, saiz.end)?;
    let saio = single(fields, *b"saio")?;
    p = saio.body;
    let version = read32(data, &mut p, saio.end)?;
    if !matches!(version, 0 | 0x01000000) || read32(data, &mut p, saio.end)? != 1 {
        return Err(Error::InvalidFields);
    }
    let offset = if version == 0 {
        u64::from(read32(data, &mut p, saio.end)?)
    } else {
        read64(data, &mut p, saio.end)?
    };
    finish(p, saio.end)?;
    if usize::try_from(offset)
        .ok()
        .and_then(|n| moof.start.checked_add(n))
        != Some(senc.body + 8)
    {
        return Err(Error::InvalidFields);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn atom(kind: &[u8; 4], body: &[u8]) -> Vec<u8> {
        let mut a = ((body.len() + 8) as u32).to_be_bytes().to_vec();
        a.extend(kind);
        a.extend(body);
        a
    }
    fn words(values: &[u32]) -> Vec<u8> {
        values.iter().flat_map(|n| n.to_be_bytes()).collect()
    }
    fn defaults() -> FragmentDefaults {
        FragmentDefaults {
            track_id: 1,
            description: 1,
            duration: 1001,
            size: 0,
            flags: 0,
        }
    }
    fn track() -> TrackEncryption {
        TrackEncryption {
            encrypted_blocks: 1,
            clear_blocks: 9,
            key_id: [0x42; 16],
            iv: InitializationVector::Constant([0; 16]),
        }
    }
    fn fixture() -> Vec<u8> {
        let tfhd = atom(b"tfhd", &words(&[0x20008, 1, 1001]));
        let tfdt = atom(b"tfdt", &words(&[0x01000000, 0, 9000]));
        let mut senc = words(&[2, 3]);
        for _ in 0..3 {
            senc.extend(1u16.to_be_bytes());
            senc.extend(4u16.to_be_bytes());
            senc.extend(32u32.to_be_bytes());
        }
        let senc = atom(b"senc", &senc);
        let mut sizes = words(&[0]);
        sizes.push(8);
        sizes.extend(3u32.to_be_bytes());
        let saiz = atom(b"saiz", &sizes);
        let saio = atom(b"saio", &words(&[0, 1, 0]));
        let run1 = atom(
            b"trun",
            &words(&[0x01000e01, 2, 0, 36, 0, (-100i32) as u32, 36, 0x10000, 25]),
        );
        let run2 = atom(b"trun", &words(&[0x01000e01, 1, 0, 36, 0x10000, 0]));
        let body = [tfhd, tfdt, senc, saiz, saio, run1, run2].concat();
        let mut movie = atom(b"moof", &atom(b"traf", &body));
        let start = movie.len() + 8;
        let truns: Vec<_> = movie
            .windows(4)
            .enumerate()
            .filter(|(_, b)| *b == b"trun")
            .map(|(i, _)| i)
            .collect();
        for (index, p) in truns.into_iter().enumerate() {
            let offset = start + if index == 0 { 0 } else { 72 };
            movie[p + 12..p + 16].copy_from_slice(&(offset as u32).to_be_bytes());
        }
        let senc = movie.windows(4).position(|b| b == b"senc").unwrap() + 12;
        let saio = movie.windows(4).position(|b| b == b"saio").unwrap() + 12;
        movie[saio..saio + 4].copy_from_slice(&(senc as u32).to_be_bytes());
        movie.extend(atom(b"mdat", &[0x33; 108]));
        movie
    }
    #[test]
    fn independently_packaged_hevc_fixture_decrypts_to_every_original_encoded_sample() {
        use crate::protocol::cbcs::CbcsContext;
        use sha2::{Digest, Sha256};
        let mut data = include_bytes!("fixtures/cbcs_shaka_hevc_synthetic.mp4").to_vec();
        let encryption = TrackEncryption {
            encrypted_blocks: 1,
            clear_blocks: 9,
            key_id: [0x42; 16],
            iv: InitializationVector::Constant(std::array::from_fn(|i| i as u8)),
        };
        let defaults = FragmentDefaults {
            track_id: 1,
            description: 1,
            duration: 512,
            size: 0,
            flags: 0,
        };
        let samples = parse_fragment(&data, defaults, &encryption).unwrap();
        assert_eq!(samples.len(), 48);
        let key = [
            0x2b, 0x7e, 0x15, 0x16, 0x28, 0xae, 0xd2, 0xa6, 0xab, 0xf7, 0x15, 0x88, 0x09, 0xcf,
            0x4f, 0x3c,
        ];
        let context = CbcsContext::from_content_key(&[0x42; 16], &key, &encryption).unwrap();
        let mut hash = Sha256::new();
        for sample in &samples {
            let bytes = &mut data[sample.offset..sample.offset + sample.size];
            context
                .decrypt_sample_in_place(bytes, &sample.encryption)
                .unwrap();
            hash.update(bytes);
        }
        let digest: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(
            digest,
            "5ea1d20f2619baa68a6fe3bdcb37972d98ddf7568825e75f5803f001c2f86bdf"
        );
    }
    #[test]
    fn runs_keep_offsets_decode_time_signed_composition_flags_and_exact_auxiliary_binding() {
        let data = fixture();
        let samples = parse_fragment(&data, defaults(), &track()).unwrap();
        assert_eq!(samples.len(), 3);
        assert_eq!(
            samples.iter().map(|s| s.decode_time).collect::<Vec<_>>(),
            [9000, 10001, 11002]
        );
        assert_eq!(
            samples
                .iter()
                .map(|s| s.composition_offset)
                .collect::<Vec<_>>(),
            [-100, 25, 0]
        );
        assert_eq!(
            samples.iter().map(|s| s.sync).collect::<Vec<_>>(),
            [true, false, false]
        );
        for s in &samples {
            assert_eq!(&data[s.offset..s.offset + s.size], &[0x33; 36]);
            assert_eq!(s.encryption.subsamples()[0].clear_bytes, 4);
        }
    }
    #[test]
    fn malformed_offsets_sizes_counts_and_unsupported_grouping_fail_closed() {
        let data = fixture();
        for typ in [b"saio", b"saiz", b"senc", b"trun"] {
            let mut invalid = data.clone();
            let p = invalid.windows(4).position(|b| b == typ).unwrap() + 12;
            invalid[p] ^= 0x80;
            assert!(parse_fragment(&invalid, defaults(), &track()).is_err());
        }
        let mut wrong = defaults();
        wrong.track_id = 2;
        assert!(parse_fragment(&data, wrong, &track()).is_err());
        for end in 0..data.len() {
            assert!(parse_fragment(&data[..end], defaults(), &track()).is_err());
        }
        let mut invalid = data.clone();
        let p = invalid.windows(4).position(|b| b == b"tfhd").unwrap();
        invalid[p + 4..p + 8].copy_from_slice(&0u32.to_be_bytes());
        assert!(parse_fragment(&invalid, defaults(), &track()).is_err());
        let mut invalid = data.clone();
        let p = invalid.windows(4).position(|b| b == b"saiz").unwrap();
        invalid[p..p + 4].copy_from_slice(b"sgpd");
        assert!(parse_fragment(&invalid, defaults(), &track()).is_err());
    }
}
