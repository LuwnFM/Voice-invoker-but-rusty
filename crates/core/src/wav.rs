//! Bounded offline PCM16 WAV reader. No codec or device dependencies.
use std::io::{self, Read};

const MAX_BYTES: u64 = 128 * 1024 * 1024;
const MAX_SECONDS: usize = 120;

#[derive(Debug)]
pub struct MonoWav {
    pub rate: u32,
    pub source_channels: u16,
    pub samples: Vec<i16>,
}

fn invalid(reason: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, reason)
}
fn u16le(b: &[u8]) -> u16 { u16::from_le_bytes(b[..2].try_into().unwrap()) }
fn u32le(b: &[u8]) -> u32 { u32::from_le_bytes(b[..4].try_into().unwrap()) }

pub fn read(reader: impl Read) -> io::Result<MonoWav> {
    let mut bytes = Vec::new();
    reader.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX_BYTES || bytes.len() < 12 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(invalid("expected bounded RIFF/WAVE"));
    }
    if u64::from(u32le(&bytes[4..8])) + 8 != bytes.len() as u64 {
        return Err(invalid("RIFF size mismatch"));
    }
    let mut chunks = &bytes[12..];
    let (mut fmt, mut pcm) = (None, None);
    while !chunks.is_empty() {
        if chunks.len() < 8 { return Err(invalid("truncated chunk")); }
        let name = &chunks[..4];
        let n = u32le(&chunks[4..8]) as usize;
        let padded = n.checked_add(n % 2).ok_or_else(|| invalid("chunk overflow"))?;
        let (payload, rest) = chunks[8..].split_at_checked(padded).ok_or_else(|| invalid("truncated payload"))?;
        let payload = &payload[..n];
        let slot = match name {
            b"fmt " => Some(&mut fmt),
            b"data" => Some(&mut pcm),
            _ => None,
        };
        if let Some(slot) = slot {
            if slot.replace(payload).is_some() {
                return Err(invalid("duplicate fmt or data"));
            }
        }
        chunks = rest;
    }
    let fmt = fmt.ok_or_else(|| invalid("missing fmt"))?;
    let pcm = pcm.ok_or_else(|| invalid("missing data"))?;
    if fmt.len() < 16 || u16le(fmt) != 1 || u16le(&fmt[14..]) != 16 {
        return Err(invalid("only integer PCM16 WAV supported"));
    }
    let channels = u16le(&fmt[2..]);
    let rate = u32le(&fmt[4..]);
    let alignment = u16le(&fmt[12..]);
    if !(1..=2).contains(&channels) || !(8_000..=192_000).contains(&rate) || alignment != channels * 2 || u32le(&fmt[8..]) != rate * u32::from(alignment) {
        return Err(invalid("unsupported or inconsistent format"));
    }
    let width = usize::from(alignment);
    if pcm.is_empty() || pcm.len() % width != 0 || pcm.len() / width > rate as usize * MAX_SECONDS {
        return Err(invalid("invalid PCM length or duration exceeds 120s"));
    }
    let samples = pcm.chunks_exact(width).map(|frame| {
        let left = i32::from(i16::from_le_bytes([frame[0], frame[1]]));
        if channels == 1 { left as i16 } else {
            let right = i32::from(i16::from_le_bytes([frame[2], frame[3]]));
            ((left + right) / 2) as i16
        }
    }).collect();
    Ok(MonoWav { rate, source_channels: channels, samples })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Vec<u8> {
        let mut b = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        b.extend(16_u32.to_le_bytes());
        b.extend(1_u16.to_le_bytes());
        b.extend(2_u16.to_le_bytes());
        b.extend(48_000_u32.to_le_bytes());
        b.extend(192_000_u32.to_le_bytes());
        b.extend(4_u16.to_le_bytes());
        b.extend(16_u16.to_le_bytes());
        b.extend(b"JUNK");
        b.extend(1_u32.to_le_bytes());
        b.extend([9, 0]);
        b.extend(b"data");
        b.extend(8_u32.to_le_bytes());
        for v in [100_i16, 300, -100, -300] { b.extend(v.to_le_bytes()); }
        let n = (b.len() - 8) as u32;
        b[4..8].copy_from_slice(&n.to_le_bytes());
        b
    }
    #[test]
    fn stereo_pcm_with_odd_metadata_and_corrupt_sizes() {
        let b = fixture();
        let wav = read(b.as_slice()).unwrap();
        assert_eq!(wav.rate, 48_000);
        assert_eq!(wav.source_channels, 2);
        assert_eq!(wav.samples, [200, -200]);
        assert!(read(&b[..b.len()-1]).is_err());
        let mut bad = b.clone();
        bad[20] = 3;
        assert!(read(bad.as_slice()).is_err());
        let mut bad = b;
        bad[12..16].copy_from_slice(b"data");
        assert!(read(bad.as_slice()).is_err());
    }
}
