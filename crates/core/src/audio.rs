//! Audio worker primitives, independent of the actual capture backend.
//! The caller owns synchronization. These are not a device callback or a resampler.
use std::collections::VecDeque;

pub const PRE_ROLL_MS: u32 = 250;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioError {
    UnsupportedRate,
    UnsupportedChannels,
    IncompleteFrame,
    OutputSize,
    NonFiniteSample,
    InvalidDuration,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioFormat {
    sample_rate: u32,
    channels: usize,
}

impl AudioFormat {
    pub fn new(sample_rate: u32, channels: usize) -> Result<Self, AudioError> {
        if !(8_000..=192_000).contains(&sample_rate) {
            return Err(AudioError::UnsupportedRate);
        }
        if !(1..=32).contains(&channels) {
            return Err(AudioError::UnsupportedChannels);
        }
        Ok(Self { sample_rate, channels })
    }

    pub fn sample_rate(self) -> u32 {
        self.sample_rate
    }

    pub fn channels(self) -> usize {
        self.channels
    }

    pub fn frames_for_ms(self, milliseconds: u32) -> Result<usize, AudioError> {
        if !(1..=10_000).contains(&milliseconds) {
            return Err(AudioError::InvalidDuration);
        }
        Ok((u64::from(self.sample_rate) * u64::from(milliseconds)).div_ceil(1000) as usize)
    }

    fn validate_lengths(self, samples: usize, output: usize) -> Result<(), AudioError> {
        if samples % self.channels != 0 {
            return Err(AudioError::IncompleteFrame);
        }
        if output != samples / self.channels {
            return Err(AudioError::OutputSize);
        }
        Ok(())
    }

    /// Convert normalized interleaved floats to mono PCM16 without allocations.
    /// Reject a non-finite block before modifying output.
    pub fn mono_f32(self, input: &[f32], output: &mut [i16]) -> Result<(), AudioError> {
        self.validate_lengths(input.len(), output.len())?;
        if input.iter().any(|sample| !sample.is_finite()) {
            return Err(AudioError::NonFiniteSample);
        }
        for (frame, sample) in input.chunks_exact(self.channels).zip(output) {
            let mean = frame.iter().map(|&x| f64::from(x.clamp(-1.0, 1.0))).sum::<f64>()
                / self.channels as f64;
            *sample = (mean * 32768.0).round().clamp(-32768.0, 32767.0) as i16;
        }
        Ok(())
    }

    /// Downmix interleaved PCM16 without changing the source sample rate.
    pub fn mono_i16(self, input: &[i16], output: &mut [i16]) -> Result<(), AudioError> {
        self.validate_lengths(input.len(), output.len())?;
        for (frame, sample) in input.chunks_exact(self.channels).zip(output) {
            let sum = frame.iter().map(|&x| i32::from(x)).sum::<i32>();
            *sample = (sum / self.channels as i32) as i16;
        }
        Ok(())
    }
}

/// Bounded, preallocated history of the most recent mono samples.
pub struct PreRoll {
    samples: VecDeque<i16>,
    capacity: usize,
}

impl PreRoll {
    pub fn new(format: AudioFormat) -> Self {
        let capacity = format.frames_for_ms(PRE_ROLL_MS).expect("fixed valid duration");
        Self { samples: VecDeque::with_capacity(capacity), capacity }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn push(&mut self, input: &[i16]) {
        let keep = input.len().min(self.capacity);
        let tail = &input[input.len() - keep..];
        let discard = (self.samples.len() + keep).saturating_sub(self.capacity);
        self.samples.drain(..discard);
        self.samples.extend(tail.iter().copied());
    }

    pub fn snapshot(&self) -> Vec<i16> {
        self.samples.iter().copied().collect()
    }

    /// Call on capture overflow, format changes, disconnect or device switch.
    pub fn invalidate(&mut self) {
        self.samples.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_rates_and_history() {
        for (rate, expected) in [(16_000, 4_000), (44_100, 11_025), (48_000, 12_000)] {
            let mut ring = PreRoll::new(AudioFormat::new(rate, 1).unwrap());
            assert_eq!(ring.capacity(), expected);
            ring.push(&vec![1; expected - 2]);
            ring.push(&[2, 3, 4, 5]);
            let snapshot = ring.snapshot();
            assert_eq!(snapshot.len(), expected);
            assert_eq!(&snapshot[expected - 4..], &[2, 3, 4, 5]);
            ring.push(&vec![8; expected * 2]);
            assert_eq!(ring.snapshot(), vec![8; expected]);
            ring.invalidate();
            assert!(ring.snapshot().is_empty());
        }
    }

    #[test]
    fn downmix_clips_safely_and_rejects_bad_frames() {
        let format = AudioFormat::new(48_000, 2).unwrap();
        let mut output = [0; 3];
        format.mono_f32(&[1.0, 1.0, -1.0, -1.0, 0.5, -0.5], &mut output).unwrap();
        assert_eq!(output, [32767, -32768, 0]);
        format.mono_i16(&[100, 300, -100, -300, -32768, -32768], &mut output).unwrap();
        assert_eq!(output, [200, -200, -32768]);
        assert_eq!(format.mono_f32(&[f32::NAN; 6], &mut output), Err(AudioError::NonFiniteSample));
        assert_eq!(output, [200, -200, -32768]);
        assert_eq!(format.mono_i16(&[1, 2, 3], &mut output), Err(AudioError::IncompleteFrame));
        assert!(AudioFormat::new(0, 1).is_err());
        assert!(AudioFormat::new(48_000, 0).is_err());
    }
}
