//! Local recognition probe. No game input, no automatic downloads or recordings.
mod vosk;
mod gsi;
use ada_core::{audio::AudioFormat, command::{AddressMode, Interpreter}, speech::{Decision, FinalGate, Recognizer, Transcript, TranscriptKind}};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::{Producer, RingBuffer};
use std::{error::Error, path::Path, sync::{Arc, atomic::{AtomicBool, Ordering}}, time::{Duration, Instant}};
use vosk::NativeVosk;

struct Diagnostics {
    parser: Interpreter,
    gate: FinalGate,
}

impl Diagnostics {
    fn new(hero: Option<&str>) -> Result<Self, Box<dyn Error>> {
        let mut parser = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        if hero.is_some_and(|id| !parser.select_hero(id)) { return Err("unknown hero ID".into()); }
        Ok(Self {
            parser,
            gate: FinalGate::default(),
        })
    }

    fn observe(&mut self, event: &Transcript) -> Decision {
        self.gate.read(&self.parser, event)
    }

    fn report(&mut self, events: Vec<Transcript>) {
        for event in events {
            let decision = self.observe(&event);
            if event.kind == TranscriptKind::Final && !event.text.is_empty() {
                println!("FINAL {}: {} => {:?}", event.utterance, event.text, decision);
            }
        }
    }

    fn feed(&mut self, engine: &mut NativeVosk, samples: &[i16]) -> Result<(), Box<dyn Error>> {
        self.report(engine.accept_pcm(samples).map_err(|e| format!("{e:?}"))?);
        Ok(())
    }

    fn finish(&mut self, engine: &mut NativeVosk) -> Result<(), Box<dyn Error>> {
        self.report(engine.finish().map_err(|e| format!("{e:?}"))?);
        Ok(())
    }
}

fn smoke(library: &Path, model: &Path, grammar: bool, hero: Option<&str>) -> Result<(), Box<dyn Error>> {
    let mut diagnostics = Diagnostics::new(hero)?;
    let mut engine = if grammar { NativeVosk::open_mode(library, model, 48_000, Some(&diagnostics.parser)) } else { NativeVosk::open(library, model, 48_000) }.map_err(|e| format!("{e:?}"))?;
    let block = [0_i16; 960];
    for _ in 0..50 { diagnostics.feed(&mut engine, &block)?; }
    diagnostics.finish(&mut engine)?;
    engine.reset().map_err(|e| format!("{e:?}"))?;
    diagnostics.feed(&mut engine, &block)?;
    diagnostics.finish(&mut engine)?;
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

fn list_devices() -> Result<(), Box<dyn Error>> {
    let host = cpal::default_host();
    let default = host.default_input_device().and_then(|d| d.name().ok());
    println!("Default input: {:?}", default);
    for device in host.input_devices()? {
        let name = match device.name() {
            Ok(name) => name,
            Err(error) => { eprintln!("Unreadable device name: {error}"); continue; }
        };
        match device.default_input_config() {
            Ok(cfg) => println!("{name:?}: {} Hz, {} channels, {:?}", cfg.sample_rate().0, cfg.channels(), cfg.sample_format()),
            Err(error) => println!("{name:?}: unavailable: {error}"),
        }
    }
    Ok(())
}

fn choose_device(host: &cpal::Host, requested: Option<&str>) -> Result<cpal::Device, Box<dyn Error>> {
    let Some(name) = requested else { return host.default_input_device().ok_or_else(|| "no default microphone".into()); };
    let mut matching = host.input_devices()?.filter(|device| device.name().is_ok_and(|n| n == name));
    let device = matching.next().ok_or("requested microphone not found")?;
    if matching.next().is_some() { return Err("ambiguous microphone name; use OS default instead".into()); }
    Ok(device)
}

fn microphone(library: &Path, model: &Path, seconds: u64, grammar: bool, hero: Option<&str>, requested: Option<&str>) -> Result<(), Box<dyn Error>> {
    if !(1..=120).contains(&seconds) { return Err("duration must be 1..120 seconds".into()); }
    let host = cpal::default_host();
    let device = choose_device(&host, requested)?;
    println!("Device: {:?}", device.name()?);
    let config = device.default_input_config()?;
    let format = AudioFormat::new(config.sample_rate().0, config.channels() as usize).map_err(|e| format!("{e:?}"))?;
    let channels = format.channels();
    let rate = format.sample_rate();
    println!("Input: {} Hz, {} channels, {:?}", rate, channels, config.sample_format());
    let mut diagnostics = Diagnostics::new(hero)?;
    let mut engine = if grammar { NativeVosk::open_mode(library, model, rate, Some(&diagnostics.parser)) } else { NativeVosk::open(library, model, rate) }.map_err(|e| format!("{e:?}"))?;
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
                diagnostics.feed(&mut engine, &block)?;
                block.clear();
                break;
            }
        }
        if consumer.is_empty() {
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    drop(stream);
    if failed.load(Ordering::Acquire) { return Err("capture failed".into()); }
    while let Ok(sample) = consumer.pop() {
        block.push(sample);
        if block.len() == block_len {
            diagnostics.feed(&mut engine, &block)?;
            block.clear();
        }
    }
    diagnostics.feed(&mut engine, &block)?;
    diagnostics.finish(&mut engine)
}

fn offline(library: &Path, model: &Path, file: &Path, grammar: bool, hero: Option<&str>) -> Result<(), Box<dyn Error>> {
    let wav = ada_core::wav::read(std::fs::File::open(file)?)?;
    let mut diagnostics = Diagnostics::new(hero)?;
    let start = Instant::now();
    let mut engine = if grammar { NativeVosk::open_mode(library, model, wav.rate, Some(&diagnostics.parser)) } else { NativeVosk::open(library, model, wav.rate) }.map_err(|e| format!("{e:?}"))?;
    let load = start.elapsed();
    let duration = wav.samples.len() as f64 / f64::from(wav.rate);
    let decode = Instant::now();
    for block in wav.samples.chunks(wav.rate.div_ceil(50) as usize) {
        diagnostics.feed(&mut engine, block)?;
    }
    diagnostics.finish(&mut engine)?;
    let elapsed = decode.elapsed().as_secs_f64();
    println!("WAV mode={} rate={} source_channels={} audio_seconds={:.3} load_ms={:.1} decode_wall_ms={:.1} rtf={:.4}",
        if grammar { "grammar" } else { "full" }, wav.rate, wav.source_channels, duration, load.as_secs_f64() * 1000.0, elapsed * 1000.0, elapsed / duration);
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "devices" { return list_devices(); }
    if args.len() == 3 && args[0] == "gsi" {
        let token = std::env::var("ADA_GSI_TOKEN")?;
        return gsi::listen(args[1].to_str().ok_or("invalid port")?.parse()?, args[2].to_str().ok_or("invalid duration")?.parse()?, &token);
    }
    let mut hero = None;
    let mut requested = None;
    while args.len() >= 2 {
        let target = match args[args.len()-2].to_str() {
            Some("--hero") => &mut hero,
            Some("--device") => &mut requested,
            _ => break,
        };
        if target.is_some() { return Err("duplicate option".into()); }
        *target = Some(args.pop().unwrap().into_string().map_err(|_| "invalid option value")?);
        args.pop();
    }
    if requested.is_some() && !matches!(args.first().and_then(|s| s.to_str()), Some("mic" | "grammar-mic")) {
        return Err("--device only applies to microphone modes".into());
    }
    if args.len() < 3 { return Err("usage: ada-native-probe smoke|grammar-smoke|mic|grammar-mic|wav|grammar-wav <trusted-libvosk> <model-dir> [seconds|file.wav] [--hero ID] [--device NAME]; or devices".into()); }
    let library = Path::new(&args[1]);
    let model = Path::new(&args[2]);
    match args[0].to_str() {
        Some(mode @ ("smoke" | "grammar-smoke")) if args.len() == 3 => smoke(library, model, mode == "grammar-smoke", hero.as_deref()),
        Some(mode @ ("mic" | "grammar-mic")) if args.len() == 4 => microphone(library, model, args[3].to_str().ok_or("invalid duration")?.parse()?, mode == "grammar-mic", hero.as_deref(), requested.as_deref()),
        Some(mode @ ("wav" | "grammar-wav")) if args.len() == 4 => offline(library, model, Path::new(&args[3]), mode == "grammar-wav", hero.as_deref()),
        _ => Err("invalid mode or arguments".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ada_core::command::Command;

    #[test]
    fn native_diagnostics_gates_transcripts_without_dispatch() {
        let mut d = Diagnostics::new(None).unwrap();
        let event = |utterance, kind, text: &str| Transcript { utterance, kind, text: text.into() };
        assert_eq!(d.observe(&event(1, TranscriptKind::Partial, "ада выбери куру")), Decision::Preview);
        assert_eq!(d.observe(&event(1, TranscriptKind::Final, "ада выбери куру")), Decision::Accepted(Command::SelectCourier));
        assert_eq!(d.observe(&event(1, TranscriptKind::Final, "ада выбери куру")), Decision::Stale);
        assert!(matches!(d.observe(&event(2, TranscriptKind::Final, "ада кура умерла")), Decision::Rejected(_)));
        assert!(matches!(d.observe(&event(3, TranscriptKind::Final, "выбери куру")), Decision::Rejected(_)));
        assert_eq!(d.observe(&event(4, TranscriptKind::Partial, "ада подготовь")), Decision::Preview);
        assert_eq!(d.observe(&event(4, TranscriptKind::Final, "ада метеор")), Decision::PreparationCueLost);
    }

    #[test]
    fn callback_downmix_and_overflow_are_bounded() {
        let (mut tx, mut rx) = RingBuffer::new(2);
        let failed = AtomicBool::new(false);
        capture(&[100_i16, 300, -100, -300], 2, &mut tx, &failed, f64::from);
        assert_eq!(rx.pop().unwrap(), 200);
        assert_eq!(rx.pop().unwrap(), -200);
        capture(&[1_i16, 2, 3], 1, &mut tx, &failed, f64::from);
        assert!(failed.load(Ordering::Acquire));
    }
}
