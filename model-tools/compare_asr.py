"""External CPU ASR evaluation; not a runtime dependency of Ada."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import time
import wave

import numpy as np


def read_pcm(path):
    if path.stat().st_size > 128 * 1024 * 1024:
        raise ValueError("WAV exceeds size cap")
    with wave.open(str(path), "rb") as wav:
        rate = wav.getframerate()
        frames = wav.getnframes()
        channels = wav.getnchannels()
        if wav.getsampwidth() != 2 or channels not in (1, 2) or not 8000 <= rate <= 192000:
            raise ValueError("expected PCM16 mono/stereo WAV")
        if not 0 < frames <= rate * 120:
            raise ValueError("expected 0 < duration <= 120 s")
        data = np.frombuffer(wav.readframes(frames), dtype="<i2")
        if data.size != frames * channels:
            raise ValueError("truncated WAV")
        if channels == 2:
            data = (data.reshape(-1, 2).astype(np.int32).sum(axis=1) / 2).astype("<i2")
        return rate, data


def make_decoder(engine, model, threads):
    if engine == "vosk":
        import vosk
        vosk.SetLogLevel(-1)
        loaded = vosk.Model(str(model))

        def decode(rate, data):
            rec = vosk.KaldiRecognizer(loaded, rate)
            parts = []
            block = math.ceil(rate / 50)
            for i in range(0, data.size, block):
                if rec.AcceptWaveform(data[i:i + block].tobytes()):
                    parts.append(json.loads(rec.Result())["text"])
            parts.append(json.loads(rec.FinalResult())["text"])
            return " ".join(p for p in parts if p)
        return decode

    import sherpa_onnx
    rec = sherpa_onnx.OnlineRecognizer.from_transducer(
        tokens=str(model / "tokens.txt"),
        encoder=str(model / "encoder.int8.onnx"),
        decoder=str(model / "decoder.onnx"),
        joiner=str(model / "joiner.int8.onnx"),
        num_threads=threads, provider="cpu", sample_rate=16000,
        feature_dim=80, decoding_method="greedy_search",
    )

    def decode(rate, data):
        stream = rec.create_stream()
        block = math.ceil(rate / 50)
        samples = data.astype(np.float32) / 32768
        for i in range(0, samples.size, block):
            stream.accept_waveform(rate, samples[i:i + block])
            while rec.is_ready(stream):
                rec.decode_stream(stream)
        # Match the upstream streaming-file example's end padding.
        stream.accept_waveform(rate, np.zeros(int(0.66 * rate), dtype=np.float32))
        stream.input_finished()
        while rec.is_ready(stream):
            rec.decode_stream(stream)
        return rec.get_result(stream)
    return decode


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("engine", choices=["vosk", "zipformer"])
    parser.add_argument("model", type=Path)
    parser.add_argument("wav", type=Path, nargs="+")
    parser.add_argument("--threads", type=int, choices=[1, 2, 4], default=1)
    parser.add_argument("--smoke", action="store_true", help="Require nonempty output on public speech")
    args = parser.parse_args()
    if args.engine == "vosk" and args.threads != 1:
        parser.error("Vosk thread setting is not exposed here")
    start = time.perf_counter()
    decode = make_decoder(args.engine, args.model, args.threads)
    load_ms = (time.perf_counter() - start) * 1000
    print(json.dumps({"type": "model", "engine": args.engine, "load_ms": load_ms,
                      "threads": args.threads if args.engine == "zipformer" else None,
                      "tail_padding_s": 0.66 if args.engine == "zipformer" else 0,
                      "pid": os.getpid()}), flush=True)
    for path in args.wav:
        rate, samples = read_pcm(path)
        start = time.perf_counter()
        text = decode(rate, samples)
        elapsed = time.perf_counter() - start
        duration = samples.size / rate
        if not isinstance(text, str) or (args.smoke and not text.strip()):
            raise RuntimeError("speech smoke produced no usable text")
        print(json.dumps({"type": "sample", "engine": args.engine,
                          "file": path.name, "pcm_sha256": hashlib.sha256(samples.tobytes()).hexdigest(),
                          "rate": rate, "audio_s": duration, "decode_ms": elapsed * 1000,
                          "rtf": elapsed / duration, "text": text}, ensure_ascii=True), flush=True)


if __name__ == "__main__":
    main()
