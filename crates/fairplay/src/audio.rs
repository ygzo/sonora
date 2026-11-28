//! Apple Music audio playlists and fragmented MP4 sample layouts.

use std::collections::BTreeMap;

use crate::{Result, error};

#[derive(Clone, Debug)]
pub struct Quality {
    pub id: String,
    pub label: String,
    pub codec: String,
    pub video_height: Option<u32>,
    pub rate: u32,
    pub depth: u32,
    pub kbps: u32,
    pub bandwidth: u64,
    pub url: String,
}

impl Quality {
    pub fn media_codec(&self) -> &str {
        match self.codec.as_str() {
            "alac" => "alac",
            "ec-3" | "ec+3" => "ec-3",
            _ => "mp4a",
        }
    }
}

pub fn sort_qualities(qualities: &mut [Quality]) {
    qualities.sort_by_key(|q| {
        let standard = !q.id.ends_with("-binaural") && !q.id.ends_with("-downmix");
        std::cmp::Reverse((
            q.codec == "alac",
            q.rate,
            q.depth,
            q.kbps,
            standard,
            q.bandwidth,
        ))
    });
}
pub fn attributes(s: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut quoted = false;
    let mut start = 0;
    for (i, c) in s.char_indices().chain(std::iter::once((s.len(), ','))) {
        if c == '"' {
            quoted = !quoted;
        }
        if c == ',' && !quoted {
            if let Some((k, v)) = s[start..i].split_once('=') {
                out.insert(k.into(), v.trim_matches('"').into());
            }
            start = i + 1;
        }
    }
    out
}
pub fn join(base: &str, path: &str) -> Result<String> {
    let u = url::Url::parse(base)?.join(path)?;
    if u.scheme() != "https" || !u.username().is_empty() || u.password().is_some() {
        return error("Expected HTTPS media URL");
    }
    Ok(u.into())
}
pub fn qualities(text: &str, base: &str) -> Result<Vec<Quality>> {
    if !text.trim_start().starts_with("#EXTM3U") {
        return error("Invalid master playlist");
    }
    let lines: Vec<_> = text.lines().collect();
    let mut out: BTreeMap<String, Quality> = BTreeMap::new();
    for (i, l) in lines.iter().enumerate() {
        let Some(s) = l.strip_prefix("#EXT-X-STREAM-INF:") else {
            continue;
        };
        let a = attributes(s);
        let codec = a.get("CODECS").map(String::as_str).unwrap_or("");
        let audio = a.get("AUDIO").map(String::as_str).unwrap_or("");
        let fields: Vec<_> = audio.rsplit('-').collect();
        let bandwidth = a
            .get("AVERAGE-BANDWIDTH")
            .or_else(|| a.get("BANDWIDTH"))
            .ok_or("Missing bandwidth")?
            .parse()?;
        let (id, label, rate, depth, kbps) = if codec == "alac" && fields.len() >= 2 {
            let rate: u32 = fields[1].parse()?;
            let depth: u32 = fields[0].parse()?;
            (
                format!("alac-{depth}-{rate}"),
                format!("ALAC {depth}-bit / {} kHz", rate as f64 / 1000.),
                rate,
                depth,
                0,
            )
        } else if ["mp4a.40.2", "mp4a.40.5", "mp4a.40.29"].contains(&codec) {
            let (group, rendering) = match audio.rsplit_once('-') {
                Some((group, "binaural")) => (group, Some("binaural")),
                Some((group, "downmix")) => (group, Some("downmix")),
                _ => (audio, None),
            };
            let kbps: u32 = group
                .rsplit('-')
                .next()
                .ok_or("Missing AAC quality")?
                .parse()
                .map_err(|_| "Invalid AAC bitrate in audio group")?;
            let suffix = rendering.map_or(String::new(), |name| format!("-{name}"));
            let label_suffix = match rendering {
                Some("binaural") => " (binaural)",
                Some("downmix") => " (downmix)",
                _ => "",
            };
            (
                format!("aac-{kbps}{suffix}"),
                format!(
                    "{} {kbps} kbps{label_suffix}",
                    if codec == "mp4a.40.2" {
                        "AAC"
                    } else {
                        "HE-AAC"
                    }
                ),
                0,
                0,
                kbps,
            )
        } else if matches!(codec, "ec-3" | "ec+3") {
            let kbps = match audio {
                "audio-atmos-2768" => 768,
                "audio-atmos-2448" => 448,
                _ => continue,
            };
            (
                format!("atmos-{kbps}"),
                format!("Dolby Atmos {kbps} kbps"),
                0,
                0,
                kbps,
            )
        } else {
            continue;
        };
        let path = lines.get(i + 1).ok_or("Missing variant URI")?;
        if path.starts_with('#') {
            return error("Missing variant URI");
        }
        let q = Quality {
            id: id.clone(),
            label,
            codec: codec.into(),
            video_height: None,
            rate,
            depth,
            kbps,
            bandwidth,
            url: join(base, path)?,
        };
        if out.get(&id).is_none_or(|v| v.bandwidth < bandwidth) {
            out.insert(id, q);
        }
    }
    let mut out: Vec<_> = out.into_values().collect();
    sort_qualities(&mut out);
    if out.is_empty() {
        return error("No supported audio qualities");
    }
    Ok(out)
}
#[derive(Clone, Debug)]
pub struct Segment {
    pub start: usize,
    pub len: usize,
    pub key: usize,
    /// Playback duration of this media segment in seconds.
    pub duration: f64,
}
#[derive(Clone, Debug)]
pub struct Playlist {
    pub url: String,
    pub size: usize,
    pub duration: f64,
    pub keys: Vec<String>,
    pub segments: Vec<Segment>,
}
pub fn playlist(text: &str, base: &str, max: usize) -> Result<Playlist> {
    if !text.starts_with("#EXTM3U") || !text.lines().any(|l| l == "#EXT-X-ENDLIST") {
        return error("Expected complete VOD playlist");
    }
    let mut keys = Vec::new();
    let mut segments = Vec::new();
    let (mut key, mut range, mut map, mut end, mut media_url) = (None, None, None, None, None);
    let mut duration = 0.;
    let mut segment_duration = None;
    for l in text.lines() {
        if let Some(s) = l.strip_prefix("#EXT-X-KEY:") {
            let a = attributes(s);
            if a.get("KEYFORMAT").map(String::as_str) != Some("com.apple.streamingkeydelivery") {
                continue;
            }
            let uri = a.get("URI").ok_or("Missing key URI")?;
            if a.get("METHOD").map(String::as_str) != Some("SAMPLE-AES")
                || !uri.starts_with("skd://")
            {
                return error("Unsupported encryption method");
            }
            let index = keys.iter().position(|v| v == uri).unwrap_or_else(|| {
                keys.push(uri.clone());
                keys.len() - 1
            });
            key = Some(index);
        } else if let Some(s) = l.strip_prefix("#EXT-X-MAP:") {
            if map.is_some() {
                return error("Multiple initialization ranges unsupported");
            }
            let a = attributes(s);
            let r = a.get("BYTERANGE").ok_or("Missing init range")?;
            let (n, o) = r.split_once('@').ok_or("Missing init offset")?;
            if o != "0" {
                return error("Init must start at zero");
            }
            map = Some((
                n.parse::<usize>()?,
                join(base, a.get("URI").ok_or("Missing init URI")?)?,
            ));
        } else if let Some(s) = l.strip_prefix("#EXT-X-BYTERANGE:") {
            range = Some(s.to_owned());
        } else if let Some(s) = l.strip_prefix("#EXTINF:") {
            let next = s
                .split(',')
                .next()
                .ok_or("Missing duration")?
                .parse::<f64>()?;
            if !next.is_finite() || next <= 0. || segment_duration.is_some() {
                return error("Invalid segment duration");
            }
            duration += next;
            segment_duration = Some(next);
        } else if !l.is_empty() && !l.starts_with('#') {
            let r = range.take().ok_or("Only byte-range audio supported")?;
            let (n, o) = r
                .split_once('@')
                .map_or((r.as_str(), None), |(n, o)| (n, Some(o)));
            let len = n.parse::<usize>()?;
            let start: usize = match o {
                Some(o) => o.parse()?,
                None => end.ok_or("Missing byte range start")?,
            };
            if len == 0 || end.is_some_and(|e| e != start) {
                return error("Noncontiguous media ranges");
            }
            let next = start.checked_add(len).ok_or("Media range overflow")?;
            if next > max {
                return error("Media exceeds size limit");
            }
            let url = join(base, l)?;
            if media_url.as_ref().is_some_and(|old| old != &url) {
                return error("Multiple media files unsupported");
            }
            media_url = Some(url);
            segments.push(Segment {
                start,
                len,
                key: key.ok_or("Missing FairPlay key")?,
                duration: segment_duration.take().ok_or("Missing segment duration")?,
            });
            end = Some(next);
        }
    }
    let (init, url) = map.ok_or("Missing initialization")?;
    if segments.first().map(|s| s.start) != Some(init)
        || media_url.as_ref() != Some(&url)
        || !duration.is_finite()
        || duration <= 0.
    {
        return error("Invalid complete media layout");
    }
    Ok(Playlist {
        url,
        size: end.ok_or("No media")?,
        duration,
        keys,
        segments,
    })
}
#[derive(Clone, Copy, Debug)]
struct BoxInfo {
    start: usize,
    end: usize,
    body: usize,
    kind: [u8; 4],
}
fn u32be(d: &[u8], p: usize) -> Result<u32> {
    Ok(u32::from_be_bytes(
        d.get(p..p.checked_add(4).ok_or("Offset overflow")?)
            .ok_or("Truncated word")?
            .try_into()?,
    ))
}
fn u64be(d: &[u8], p: usize) -> Result<u64> {
    Ok(u64::from_be_bytes(
        d.get(p..p.checked_add(8).ok_or("Offset overflow")?)
            .ok_or("Truncated word")?
            .try_into()?,
    ))
}
fn boxes(d: &[u8], start: usize, end: usize) -> Result<Vec<BoxInfo>> {
    let mut p = start;
    let mut out = Vec::new();
    while p < end {
        if end - p < 8 {
            return error("Truncated MP4 box");
        }
        let mut n = u32be(d, p)? as usize;
        let kind = d[p + 4..p + 8].try_into()?;
        let header = if n == 1 {
            n = usize::try_from(u64be(d, p + 8)?)?;
            16
        } else {
            8
        };
        if n == 0 {
            n = end - p;
        }
        let next = p.checked_add(n).ok_or("Box overflow")?;
        if n < header || next > end {
            return error("MP4 box outside parent");
        }
        out.push(BoxInfo {
            start: p,
            end: next,
            body: p + header,
            kind,
        });
        p = next;
    }
    Ok(out)
}
fn children(d: &[u8], b: BoxInfo) -> Result<Vec<BoxInfo>> {
    boxes(d, b.body, b.end)
}
fn one(b: &[BoxInfo], kind: &[u8; 4]) -> Result<BoxInfo> {
    let mut found = b.iter().filter(|b| &b.kind == kind);
    let first = *found.next().ok_or("Required MP4 box missing")?;
    if found.next().is_some() {
        return error("Ambiguous MP4 structure");
    }
    Ok(first)
}
#[derive(Clone, Copy, Debug)]
pub struct Sample {
    pub start: usize,
    pub size: usize,
    pub key: usize,
    pub duration: u32,
}
pub struct Layout {
    pub samples: Vec<Sample>,
    pub patches: Vec<(usize, [u8; 4])>,
    pub codec: String,
}

/// The validated sample descriptions, their byte patches, and the original codec.
type AudioDescriptions = (Vec<BoxInfo>, Vec<(usize, [u8; 4])>, [u8; 4]);

fn audio_descriptions(d: &[u8], stsd: BoxInfo, format: &[u8; 4]) -> Result<AudioDescriptions> {
    let entries = boxes(d, stsd.body + 8, stsd.end)?;
    if entries.len() != u32be(d, stsd.body + 4)? as usize {
        return error("Sample description count mismatch");
    }
    let mut patches = Vec::new();
    // All entries are checked for identical decoder configuration below. Symphonia accepts
    // one description, so keep the first and leave the rest as padding within the stsd box.
    patches.push((stsd.body + 4, 1u32.to_be_bytes()));
    let mut configs = Vec::new();
    let mut codec = None;
    for e in &entries {
        if &e.kind != format || e.end - e.start < 36 {
            return error("Unsupported audio sample description");
        }
        let version = u16::from_be_bytes(d[e.body + 8..e.body + 10].try_into()?);
        let extra = match version {
            0 => 0,
            1 => 16,
            2 => 36,
            _ => return error("Unknown audio entry version"),
        };
        let parts = boxes(d, e.body + 28 + extra, e.end)?;
        let sinf = one(&parts, b"sinf")?;
        let frma = one(&children(d, sinf)?, b"frma")?;
        if format == b"drms" {
            let scheme = one(&children(d, sinf)?, b"schm")?;
            if d.get(scheme.body + 4..scheme.body + 8) != Some(b"itun") {
                return error("Unsupported legacy protection scheme");
            }
        }
        let c: [u8; 4] = d
            .get(frma.body..frma.body + 4)
            .ok_or("Missing original codec")?
            .try_into()?;
        if (format == b"drms" && c != *b"mp4a") || ![b"alac", b"mp4a", b"ec-3"].contains(&&c) {
            return error("Unsupported original codec");
        }
        if codec.is_some_and(|v| v != c) {
            return error("Codec changes unsupported");
        }
        codec = Some(c);
        let config: Vec<_> = parts
            .iter()
            .filter(|b| [b"alac", b"esds", b"wave", b"dec3"].contains(&&b.kind))
            .map(|b| (b.kind, d[b.body..b.end].to_vec()))
            .collect();
        if config.is_empty() || configs.first().is_some_and(|v| v != &config) {
            return error("Decoder configuration changes unsupported");
        }
        configs.push(config);
        patches.push((e.start + 4, c));
        patches.push((sinf.start + 4, *b"free"));
    }
    Ok((entries, patches, codec.ok_or("Missing codec")?))
}

pub fn layout(d: &[u8], p: &Playlist) -> Result<Layout> {
    let top = boxes(d, 0, d.len())?;
    let moov = one(&top, b"moov")?;
    let trak = one(&children(d, moov)?, b"trak")?;
    let mdia = one(&children(d, trak)?, b"mdia")?;
    let hdlr = one(&children(d, mdia)?, b"hdlr")?;
    if d.get(hdlr.body + 8..hdlr.body + 12) != Some(b"soun") {
        return error("Not audio");
    }
    let minf = one(&children(d, mdia)?, b"minf")?;
    let stbl = one(&children(d, minf)?, b"stbl")?;
    let stsd = one(&children(d, stbl)?, b"stsd")?;
    let (entries, mut patches, codec) = audio_descriptions(d, stsd, b"enca")?;
    let mut movie_duration = None;
    let mut movie_size = None;
    let movie_parts = children(d, moov)?;
    if movie_parts.iter().any(|b| b.kind == *b"mvex") {
        let mvex = one(&movie_parts, b"mvex")?;
        let tkhd = one(&children(d, trak)?, b"tkhd")?;
        let track_id = match d.get(tkhd.body) {
            Some(0) => u32be(d, tkhd.body + 12)?,
            Some(1) => u32be(d, tkhd.body + 20)?,
            _ => return error("Unsupported track header version"),
        };
        let mut found = false;
        for trex in children(d, mvex)?
            .into_iter()
            .filter(|b| b.kind == *b"trex")
        {
            if trex.end - trex.body != 24 || u32be(d, trex.body)? != 0 {
                return error("Invalid movie fragment defaults");
            }
            if u32be(d, trex.body + 4)? != track_id {
                continue;
            }
            if found {
                return error("Ambiguous movie fragment defaults");
            }
            found = true;
            patches.push((trex.body + 8, 1u32.to_be_bytes()));
            movie_duration = Some(u32be(d, trex.body + 12)?).filter(|n| *n != 0);
            movie_size = Some(u32be(d, trex.body + 16)? as usize).filter(|n| *n != 0);
        }
    }
    let mut samples = Vec::new();
    for moof in top.iter().filter(|b| &b.kind == b"moof") {
        let seg = p
            .segments
            .iter()
            .find(|s| s.start <= moof.start && moof.start < s.start + s.len)
            .ok_or("Fragment outside playlist")?;
        let traf = one(&children(d, *moof)?, b"traf")?;
        let parts = children(d, traf)?;
        let h = one(&parts, b"tfhd")?;
        let flags = u32be(d, h.body)? & 0xffffff;
        let (mut cursor, mut base, mut size) = (h.body + 8, moof.start, movie_size);
        let mut default_duration = movie_duration;
        if flags & 1 != 0 {
            base = usize::try_from(u64be(d, cursor)?)?;
            cursor += 8;
        }
        if flags & 2 != 0 {
            let index = u32be(d, cursor)? as usize;
            if index == 0 || index > entries.len() {
                return error("Invalid sample description");
            }
            patches.push((cursor, 1u32.to_be_bytes()));
            cursor += 4;
        }
        if flags & 8 != 0 {
            default_duration = Some(u32be(d, cursor)?);
            cursor += 4;
        }
        if flags & 16 != 0 {
            size = Some(u32be(d, cursor)? as usize);
            cursor += 4;
        }
        if flags & 32 != 0 {
            cursor += 4;
        }
        if cursor != h.end {
            return error("Invalid fragment header");
        }
        for b in parts {
            if [b"senc", b"saiz", b"saio"].contains(&&b.kind) {
                patches.push((b.start + 4, *b"free"));
            }
            if &b.kind != b"trun" {
                continue;
            }
            let flags = u32be(d, b.body)? & 0xffffff;
            let count = u32be(d, b.body + 4)? as usize;
            if count == 0 || count > 1_000_000 || flags & 1 == 0 {
                return error("Unsupported sample run");
            }
            let delta = u32be(d, b.body + 8)? as i32 as i64;
            let mut position = usize::try_from(i64::try_from(base)? + delta)?;
            let mut cursor = b.body + 12;
            if flags & 4 != 0 {
                cursor += 4;
            }
            for _ in 0..count {
                let duration = if flags & 0x100 != 0 {
                    let value = u32be(d, cursor)?;
                    cursor += 4;
                    value
                } else {
                    default_duration.ok_or("Missing sample duration")?
                };
                if duration == 0 {
                    return error("Zero sample duration");
                }
                let n = if flags & 0x200 != 0 {
                    let n = u32be(d, cursor)? as usize;
                    cursor += 4;
                    n
                } else {
                    size.ok_or("Missing sample size")?
                };
                if flags & 0x400 != 0 {
                    cursor += 4;
                }
                if flags & 0x800 != 0 {
                    cursor += 4;
                }
                let end = position.checked_add(n).ok_or("Sample overflow")?;
                if n == 0 || end > d.len() || cursor > b.end {
                    return error("Invalid sample bounds");
                }
                samples.push(Sample {
                    start: position,
                    size: n,
                    key: seg.key,
                    duration,
                });
                position = end;
            }
            if cursor != b.end {
                return error("Unexpected sample run bytes");
            }
        }
    }
    if samples.is_empty() {
        return error("No audio samples");
    }
    samples.sort_by_key(|s| s.start);
    let mut index = 0;
    for m in top.iter().filter(|b| &b.kind == b"mdat") {
        let mut cursor = m.body;
        while index < samples.len() && samples[index].start < m.end {
            let s = samples[index];
            if s.start != cursor || s.start + s.size > m.end {
                return error("Media holes or overlaps");
            }
            cursor += s.size;
            index += 1;
        }
        if cursor != m.end {
            return error("Unaccounted media bytes");
        }
    }
    if index != samples.len() {
        return error("Samples outside media data");
    }
    let codec = String::from_utf8(codec.to_vec())?;
    Ok(Layout {
        samples,
        patches,
        codec,
    })
}
