//! Local recognition probe. No game input, no automatic downloads or recordings.
mod vosk;
use ada_core::{audio::AudioFormat, speech::{Recognizer, TranscriptKind}};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::{Producer, RingBuffer};
use std::{error::Error, path::Path, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};
use vosk::NativeVosk;

fn report(engine: &mut NativeVosk, samples: &[i16]) -> Result<(), Box<dyn Error>> {
    for event in engine.accept_pcm(samples).map_err(|e| format!("{e:?}"))? {
        if event.kind == TranscriptKind::Final && !event.text.is_empty() {
            println!("FINAL {}: {}", event.utterance, event.text);
        }
    }
    Ok(())
}
fn finish(engine: &mut NativeVosk) -> Result<(), Box<dyn Error>> {
    for event in engine.finish().map_err(|e| format!("{e:?}"))? {
        println!("END {}: {}", event.utterance, event.text);
    }
    Ok(())
}
fn smoke(library: &Path, model: &Path) -> Result<(), Box<dyn Error>> {
    let mut engine = NativeVosk::open(library, model, 48_000).map_err(|e| format!("{e:?}"))?;
    let block = [0_i16; 960];
    for _ in 0..50 { report(&mut engine, &block)?; }
    finish(&mut engine)?;
    engine.reset().map_err(|e| format!("{e:?}"))?;
    report(&mut engine, &block)?;
    finish(&mut engine)?;
    println!("NATIVE_VOSK_SMOKE_OK");
    Ok(())
}

// The callback performs no allocation or blocking I/O. It signals failure rather
// than treating dropped frames as valid speech. SPSC ring storage is preallocated.
fn capture<T: cpal::SizedSample + Copy>(
    data: &[T], channels: usize, producer: &mut Producer<i16>,
    failed: &AtomicBool, convert: impl Fn(T) -> f64,
) {
    if failed.load(Ordering::Relaxed) { return; }
    if data.len() % channels != 0 {
        failed.store(true, Ordering::Release);
        return;
    }
    for frame in data.chunks_exact(channels) {
        let mut sum = 0.0;
        for &sample in frame {
            let value = convert(sample);
            if !value.is_finite() {
                failed.store(true, Ordering::Release);
                return;
            }
            sum += value.clamp(-32768.0, 32767.0);
        }
        let sample = (sum / channels as f64).round() as i16;
        if producer.push(sample).is_err() {
            failed.store(true, Ordering::Release);
            return;
        }
    }
}

fn microphone(library: &Path, model: &Path, seconds: u64) -> Result<(), Box<dyn Error>> {
    if !(1..=120).contains(&seconds) { return Err("duration must be 1..120 seconds".into()); }
    let host = cpal::default_host();
    let device = host.default_input_device().ok_or("no default microphone")?;
    let config = device.default_input_config()?;
    let format = AudioFormat::new(config.sample_rate().0, config.channels() as usize).map_err(|e| format!("{e:?}"))?;
    let channels = format.channels();
    let rate = format.sample_rate();
    println!("Input: {} Hz, {} channels, {:?}", rate, channels, config.sample_format());
    let mut engine = NativeVosk::open(library, model, rate).map_err(|e| format!("{e:?}"))?;
    let (mut producer, mut consumer) = RingBuffer::new(rate as usize * 2);
    let failed = Arc::new(AtomicBool::new(false));
    let failure = failed.clone();
    let err = move |_error| failure.store(true, Ordering::Release);
    let stream_config = config.config();
    let flag = failed.clone();
    let stream = match config.sample_format() {
        cpal::SampleFormat::F32 => device.build_input_stream(&stream_config, move |data: &[f32], _| capture(data, channels, &mut producer, &flag, |x| f64::from(x) * 32768.0), err, None)?,
        cpal::SampleFormat::I16 => device.build_input_stream(&stream_config, move |data: &[i16], _| capture(data, channels, &mut producer, &flag, f64::from), err, None)?,
        cpal::SampleFormat::U16 => device.build_input_stream(&stream_config, move |data: &[u16], _| capture(data, channels, &mut producer, &flag, |x| f64::from(x) - 32768.0), err, None)?,
        other => return Err(format!("unsupported native sample format: {other:?}").into()),
    };
    stream.play()?;
    println!("Listening for {seconds}s; no game commands executed.");
    let start = Instant::now();
    let mut block = Vec::with_capacity(rate.div_ceil(50) as usize);
    let block_len = rate.div_ceil(50) as usize;
    while start.elapsed() < Duration::from_secs(seconds) {
        if failed.load(Ordering::Acquire) {
            return Err("audio device failure, non-finite data or ring overflow; stream invalidated".into());
        }
        while let Ok(sample) = consumer.pop() {
            block.push(sample);
            if block.len() == block_len {
                report(&mut engine, &block)?;
                block.clear();
                break;
            }
        }
        if block.len() < block_len && consumer.is_empty() {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    drop(stream);
    if failed.load(Ordering::Acquire) { return Err("capture failed".into()); }
    while let Ok(sample) = consumer.pop() {
        block.push(sample);
        if block.len() == block_len {
            report(&mut engine, &block)?;
            block.clear();
        }
    }
    report(&mut engine, &block)?;
    finish(&mut engine)
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() < 3 { return Err("usage: ada-native-probe smoke|mic <trusted-libvosk> <model-dir> [seconds]".into()); }
    let library = Path::new(&args[1]);
    let model = Path::new(&args[2]);
    match args[0].to_str() {
        Some("smoke") if args.len() == 3 => smoke(library, model),
        Some("mic") if args.len() == 4 => microphone(library, model, args[3].to_str().ok_or("invalid duration")?.parse()?),
        _ => Err("invalid mode or arguments".into()),
    }
}
