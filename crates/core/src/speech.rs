//! Backend-neutral streaming speech contract and final-result gate.
use crate::command::{Command, Interpreter, ParseError, PREPARE_PREFIXES};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub streaming: bool,
    pub dynamic_grammar: bool,
    pub vocabulary_lookup: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TranscriptKind {
    Partial,
    Final,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transcript {
    /// Monotonic within a recognizer stream. Never reuse an ID for a different utterance.
    pub utterance: u64,
    pub kind: TranscriptKind,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpeechError {
    UnsupportedFormat,
    ModelUnavailable,
    Backend(String),
}

/// The engine is owned by a speech worker, not by the audio callback.
/// The sample rate is negotiated before a stream is created.
pub trait Recognizer {
    fn capabilities(&self) -> Capabilities;
    fn sample_rate(&self) -> u32;
    fn accept_pcm(&mut self, mono: &[i16]) -> Result<Vec<Transcript>, SpeechError>;
    fn finish(&mut self) -> Result<Vec<Transcript>, SpeechError>;
    fn reset(&mut self) -> Result<(), SpeechError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    Preview,
    Accepted(Command),
    Rejected(ParseError),
    PreparationCueLost,
    Stale,
}

#[derive(Default)]
pub struct FinalGate {
    active: Option<u64>,
    final_seen: bool,
    prepare_seen: bool,
}

fn preparation_cue(text: &str) -> bool {
    let normalized = text.to_lowercase().replace([',', '.', '!', '?', ':'], " ");
    normalized.split_whitespace().any(|word| {
        word == "фолиант" || PREPARE_PREFIXES.iter().any(|prefix| prefix.split_whitespace().next() == Some(word))
    })
}

impl FinalGate {
    /// Reset only when switching to a new recognizer stream. Drop old-stream events upstream.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn read(&mut self, parser: &Interpreter, event: &Transcript) -> Decision {
        if self.active.is_some_and(|id| event.utterance < id) {
            return Decision::Stale;
        }
        if self.active != Some(event.utterance) {
            self.active = Some(event.utterance);
            self.final_seen = false;
            self.prepare_seen = false;
        }
        if self.final_seen {
            return Decision::Stale;
        }
        self.prepare_seen |= preparation_cue(&event.text);
        if event.kind == TranscriptKind::Partial {
            return Decision::Preview;
        }
        self.final_seen = true;
        match parser.parse_final(&event.text) {
            Ok(command) if self.prepare_seen && !matches!(command, Command::Prepare { .. } | Command::Cancel) => {
                Decision::PreparationCueLost
            }
            Ok(command) => Decision::Accepted(command),
            Err(error) => Decision::Rejected(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(id: u64, kind: TranscriptKind, text: &str) -> Transcript {
        Transcript { utterance: id, kind, text: text.into() }
    }

    #[test]
    fn partials_never_dispatch_and_duplicate_finals_are_ignored() {
        let mut parser = Interpreter::default();
        assert!(parser.select_hero("invoker"));
        let mut gate = FinalGate::default();
        assert_eq!(gate.read(&parser, &event(1, TranscriptKind::Partial, "ада метеор")), Decision::Preview);
        assert!(matches!(gate.read(&parser, &event(1, TranscriptKind::Final, "ада метеор шесть два")), Decision::Accepted(Command::Cast { .. })));
        assert_eq!(gate.read(&parser, &event(1, TranscriptKind::Final, "ада метеор")), Decision::Stale);
        assert!(matches!(gate.read(&parser, &event(2, TranscriptKind::Final, "стоп")), Decision::Accepted(Command::Stop)));
        assert_eq!(gate.read(&parser, &event(1, TranscriptKind::Final, "стоп")), Decision::Stale);
    }

    #[test]
    fn preparation_must_not_turn_into_cast_when_hypothesis_changes() {
        let mut parser = Interpreter::default();
        assert!(parser.select_hero("invoker"));
        let mut gate = FinalGate::default();
        gate.read(&parser, &event(1, TranscriptKind::Partial, "ада подготовь"));
        assert_eq!(gate.read(&parser, &event(1, TranscriptKind::Final, "ада метеор")), Decision::PreparationCueLost);
        gate.read(&parser, &event(2, TranscriptKind::Partial, "ада запиши"));
        assert!(matches!(gate.read(&parser, &event(2, TranscriptKind::Final, "ада запиши в фолиант метеор")), Decision::Accepted(Command::Prepare { .. })));
        gate.read(&parser, &event(3, TranscriptKind::Partial, "подготовь"));
        assert_eq!(gate.read(&parser, &event(3, TranscriptKind::Final, "отмена")), Decision::Accepted(Command::Cancel));
    }
}
