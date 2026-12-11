#![forbid(unsafe_code)]
//! Offline A/B resampling experiment; not used by the live capture path.
use rubato::{FftFixedInOut, Resampler};
use std::{error::Error, fs::{File, OpenOptions}, io::{BufWriter, Write}, path::Path, time::Instant};

const OUTPUT_RATE: u32 = 16_000;

fn convert(rate: u32, samples: &[i16]) -> Result<(Vec<i16>, usize, usize), Box<dyn Error>> {
    if !matches!(rate, 44_100 | 48_000) || samples.is_empty() || samples.len() > rate as usize * 120 {
        return Err("expected 44.1/48 kHz mono PCM, <=120 seconds".into());
    }
    let mut resampler = FftFixedInOut::<f32>::new(rate as usize, OUTPUT_RATE as usize, rate as usize / 50, 1)?;
    let input_len = resampler.input_frames_next();
    let delay = resampler.output_delay();
    let mut input = resampler.input_buffer_allocate(true);
    let mut output = resampler.output_buffer_allocate(true);
    let expected = (samples.len() as u64 * u64::from(OUTPUT_RATE)).div_ceil(u64::from(rate)) as usize;
    let mut result = Vec::with_capacity(expected);
    let mut skipped = 0;
    let mut offset = 0;
    while result.len() < expected {
        input[0].fill(0.0);
        let count = (samples.len() - offset).min(input_len);
        for (out, &sample) in input[0].iter_mut().zip(&samples[offset..offset+count]) {
            *out = f32::from(sample) / 32768.0;
        }
        offset += count;
        let (used, written) = resampler.process_into_buffer(&input, &mut output, None)?;
        if used != input_len || written == 0 { return Err("unexpected resampler frame counts".into()); }
        for &sample in &output[0][..written] {
            if skipped < delay { skipped += 1; continue; }
            if result.len() == expected { break; }
            if !sample.is_finite() { return Err("nonfinite resampled output".into()); }
            result.push((sample * 32768.0).round().clamp(-32768.0, 32767.0) as i16);
        }
    }
    Ok((result, delay, input_len))
}

fn write_wav(path: &Path, samples: &[i16]) -> Result<(), Box<dyn Error>> {
    let size = u32::try_from(samples.len().checked_mul(2).ok_or("size overflow")?)?;
    let mut w = BufWriter::new(OpenOptions::new().write(true).create_new(true).open(path)?);
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + size).to_le_bytes())?;
    w.write_all(b"WAVEfmt ")?;
    w.write_all(&16_u32.to_le_bytes())?;
    w.write_all(&1_u16.to_le_bytes())?;
    w.write_all(&1_u16.to_le_bytes())?;
    w.write_all(&OUTPUT_RATE.to_le_bytes())?;
    w.write_all(&(OUTPUT_RATE * 2).to_le_bytes())?;
    w.write_all(&2_u16.to_le_bytes())?;
    w.write_all(&16_u16.to_le_bytes())?;
    w.write_all(b"data")?;
    w.write_all(&size.to_le_bytes())?;
    for &sample in samples { w.write_all(&sample.to_le_bytes())?; }
    w.flush()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() != 2 { return Err("usage: ada-resample-probe input.wav new-output.wav".into()); }
    let wav = ada_core::wav::read(File::open(&args[0])?)?;
    let started = Instant::now();
    let (out, delay, block) = convert(wav.rate, &wav.samples)?;
    let elapsed = started.elapsed().as_secs_f64();
    write_wav(Path::new(&args[1]), &out)?;
    println!("RESAMPLE input_rate={} output_rate={} input_frames={} output_frames={} block_frames={} filter_delay_ms={:.3} compute_ms={:.3}",
        wav.rate, OUTPUT_RATE, wav.samples.len(), out.len(), block, delay as f64 / 16.0, elapsed * 1000.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tone(rate: u32, hz: f64, count: usize) -> Vec<i16> {
        (0..count).map(|i| (12000.0 * (std::f64::consts::TAU * hz * i as f64 / f64::from(rate)).sin()) as i16).collect()
    }
    fn rms(samples: &[i16]) -> f64 {
        (samples.iter().map(|&x| f64::from(x).powi(2)).sum::<f64>() / samples.len() as f64).sqrt()
    }
    #[test]
    fn exact_duration_tail_and_antialiasing_at_both_native_rates() {
        for rate in [44_100, 48_000] {
            let count = rate as usize + 137;
            let (low, delay, block) = convert(rate, &tone(rate, 1000.0, count)).unwrap();
            let (high, _, _) = convert(rate, &tone(rate, 12000.0, count)).unwrap();
            assert_eq!(low.len(), (count as u64 * 16000).div_ceil(u64::from(rate)) as usize);
            assert!(delay > 0 && block > 0);
            let low_rms = rms(&low[1000..15000]);
            assert!((7500.0..9500.0).contains(&low_rms), "{low_rms}");
            assert!(rms(&high[1000..15000]) < low_rms * 0.05);
            let (short, _, _) = convert(rate, &[123; 137]).unwrap();
            assert_eq!(short.len(), (137_u64 * 16000).div_ceil(u64::from(rate)) as usize);
            let (zero, _, _) = convert(rate, &vec![0; rate as usize]).unwrap();
            assert!(zero.iter().all(|&x| x == 0));
        }
    }
}
