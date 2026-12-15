#![forbid(unsafe_code)]
//! Local, offline diagnostic; no microphone, networking or game input.
use std::{error::Error, fs::File, io::Read, path::Path, time::Instant};
use tinyasr::{Event, Files, Models, Options, Session, Word};

fn bytes(path: &Path, limit: u64) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut data = Vec::new();
    File::open(path)?.take(limit + 1).read_to_end(&mut data)?;
    if data.is_empty() || data.len() as u64 > limit {
        return Err("invalid model size".into());
    }
    Ok(data)
}

fn append(text: &mut String, words: &[Word]) {
    for word in words {
        if !text.is_empty() && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
}

fn collect(text: &mut String, event: Event) {
    match event {
        Event::Commit(words) => append(text, &words),
        Event::Replace(words) => {
            text.clear();
            append(text, &words);
        }
        _ => {}
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() < 4 || args.len() > 131 {
        return Err("usage: ada-tinyasr-probe model.tzf vad.onnx default|fast file.wav ...".into());
    }
    let fast = match args[2].to_str() {
        Some("default") => false,
        Some("fast") => true,
        _ => return Err("expected default or fast profile".into()),
    };
    let asr = bytes(Path::new(&args[0]), 128 * 1024 * 1024)?;
    let vad = bytes(Path::new(&args[1]), 16 * 1024 * 1024)?;
    let start = Instant::now();
    let models = Models::load(Files { asr: &asr, vad: &vad }).map_err(std::io::Error::other)?;
    drop(asr);
    drop(vad);
    if !models.langs().contains(&"ru") {
        return Err("Russian language not present".into());
    }
    println!("TINY_MODEL load_ms={:.3} chunk_ms={} profile={}", start.elapsed().as_secs_f64()*1000.0, models.chunk_ms(), if fast {"fast"} else {"default"});
    for (index, path) in args[3..].iter().enumerate() {
        let wav = ada_core::wav::read(File::open(path)?)?;
        if wav.rate != tinyasr::SAMPLE_RATE {
            return Err("expected 16 kHz PCM16 WAV; resample externally".into());
        }
        let start = Instant::now();
        let clock = Instant::now();
        let opt = Options {
            beam: if fast { 1 } else { 4 },
            low_cpu: fast,
            clock: Some(Box::new(move || clock.elapsed().as_secs_f64())),
            ..Options::default()
        };
        let mut session = Session::new(&models, &["ru"], opt);
        let mut text = String::new();
        let mut input = [0.0_f32; 320];
        for block in wav.samples.chunks(input.len()) {
            for (dst, src) in input.iter_mut().zip(block) {
                *dst = f32::from(*src) / 32768.0;
            }
            for event in session.push(&input[..block.len()]) {
                collect(&mut text, event);
            }
        }
        for event in session.finish() {
            collect(&mut text, event);
        }
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        println!("TINY_RESULT\t{index}\t{elapsed:.3}\t{text}");
    }
    Ok(())
}
