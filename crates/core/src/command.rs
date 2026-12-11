//! Final transcript interpreter. Never executes native input.
use crate::{catalog::SPELLS, grid};

pub const PREPARE_PREFIXES: &[&str] = &[
    "запиши в фолиант",
    "записать в фолиант",
    "подготовить",
    "подготовь",
    "готовь",
    "готовить",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressMode {
    Optional,
    Required,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    CurrentCursor,
    Gaze,
    Grid { size: u8, cells: [u8; 3], depth: u8 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    Cast { ability: &'static str, target: Target },
    Prepare { ability: &'static str },
    Move { target: Target },
    Stop,
    Cancel,
    SelectHero,
    CenterCamera,
    ShowGrid,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingAddress,
    UnknownCommand,
    InvalidTarget,
    IncompletePreparation,
    UnrecognizedSpeech,
    TooLong,
}

pub struct Interpreter {
    pub address: AddressMode,
    pub grid_size: u8,
    pub expanded_model: bool,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self {
            address: AddressMode::Optional,
            grid_size: 3,
            expanded_model: true,
        }
    }
}

fn number(word: &str) -> Option<u8> {
    match word {
        "один" => Some(1),
        "два" => Some(2),
        "три" => Some(3),
        "четыре" => Some(4),
        "пять" => Some(5),
        "шесть" => Some(6),
        "семь" => Some(7),
        "восемь" => Some(8),
        "девять" => Some(9),
        _ => word.parse().ok(),
    }
}

impl Interpreter {
    fn target(&self, words: &[&str]) -> Result<Target, ParseError> {
        if words.is_empty() {
            return Ok(Target::CurrentCursor);
        }
        if words == ["взгляд"] || words == ["по", "взгляду"] {
            return Ok(Target::Gaze);
        }
        if words.len() > grid::MAX_DEPTH {
            return Err(ParseError::InvalidTarget);
        }
        let mut cells = [0; 3];
        for (i, word) in words.iter().enumerate() {
            cells[i] = number(word).ok_or(ParseError::InvalidTarget)?;
        }
        grid::center(self.grid_size, &cells[..words.len()])
            .map_err(|_| ParseError::InvalidTarget)?;
        Ok(Target::Grid {
            size: self.grid_size,
            cells,
            depth: words.len() as u8,
        })
    }

    pub fn parse_final(&self, text: &str) -> Result<Command, ParseError> {
        if text.len() > 1024 {
            return Err(ParseError::TooLong);
        }
        let normalized = text
            .to_lowercase()
            .replace([',', '.', '!', '?', ':'], " ");
        let mut words: Vec<_> = normalized.split_whitespace().collect();
        if words.is_empty() {
            return Err(ParseError::Empty);
        }
        if words.contains(&"[unk]") {
            return Err(ParseError::UnrecognizedSpeech);
        }
        if words == ["отмена"] || words == ["цера", "отмена"] {
            return Ok(Command::Cancel);
        }
        if words[0] == "цера" {
            words.remove(0);
        } else if self.address == AddressMode::Required {
            return Err(ParseError::MissingAddress);
        }
        if words.is_empty() {
            return Err(ParseError::Empty);
        }
        match words.as_slice() {
            ["стоп"] => return Ok(Command::Stop),
            ["выбери", "героя"] => return Ok(Command::SelectHero),
            ["камера", "на", "меня"] => return Ok(Command::CenterCamera),
            ["сетка"] => return Ok(Command::ShowGrid),
            ["иди", rest @ ..] if !rest.is_empty() => {
                return Ok(Command::Move { target: self.target(rest)? });
            }
            _ => {}
        }
        let mut prepare = false;
        for prefix in PREPARE_PREFIXES {
            let tokens: Vec<_> = prefix.split_whitespace().collect();
            if words.starts_with(&tokens) {
                words.drain(..tokens.len());
                prepare = true;
                break;
            }
        }
        if words.is_empty()
            || matches!(words[0], "запиши" | "записать" | "фолиант")
        {
            return Err(ParseError::IncompletePreparation);
        }
        // Longest exact phrase wins; the remaining words must be a valid target.
        let mut matched = None;
        for spell in SPELLS {
            for phrase in spell.phrases(self.expanded_model) {
                let tokens: Vec<_> = phrase.split_whitespace().collect();
                if words.starts_with(&tokens)
                    && matched.as_ref().is_none_or(|(_, len)| tokens.len() > *len)
                {
                    matched = Some((spell, tokens.len()));
                }
            }
        }
        let (spell, consumed) = matched.ok_or(ParseError::UnknownCommand)?;
        let tail = &words[consumed..];
        if prepare {
            if !tail.is_empty() {
                return Err(ParseError::InvalidTarget);
            }
            return Ok(Command::Prepare { ability: spell.prepared_id() });
        }
        if !spell.target && !tail.is_empty() {
            return Err(ParseError::InvalidTarget);
        }
        Ok(Command::Cast {
            ability: spell.id,
            target: self.target(tail)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn address_optional_or_required() {
        let parser = Interpreter::default();
        assert_eq!(
            parser.parse_final("Цера, метеор, шесть два"),
            parser.parse_final("метеор шесть два")
        );
        let strict = Interpreter { address: AddressMode::Required, ..parser };
        assert_eq!(strict.parse_final("метеор"), Err(ParseError::MissingAddress));
        assert_eq!(strict.parse_final("отмена"), Ok(Command::Cancel));
    }

    #[test]
    fn all_original_phrases_and_preparation_prefixes() {
        let parser = Interpreter::default();
        for spell in SPELLS {
            for phrase in spell.phrases(true) {
                assert_eq!(
                    parser.parse_final(phrase),
                    Ok(Command::Cast { ability: spell.id, target: Target::CurrentCursor })
                );
                for prefix in PREPARE_PREFIXES {
                    assert_eq!(
                        parser.parse_final(&format!("{prefix} {phrase}")),
                        Ok(Command::Prepare { ability: spell.prepared_id() })
                    );
                }
            }
        }
    }

    #[test]
    fn rejects_unknown_words_and_invalid_targets() {
        let parser = Interpreter::default();
        assert!(parser.parse_final("запиши метеор").is_err());
        assert!(parser.parse_final("метеор [unk]").is_err());
        assert!(parser.parse_final("метеор 10").is_err());
        assert!(parser.parse_final("метеор шесть два пожалуйста").is_err());
        assert!(parser.parse_final("инвиз шесть").is_err());
        assert!(parser.parse_final("подготовь метеор шесть").is_err());
    }

    #[test]
    fn universal_and_gaze_commands_are_typed_intents() {
        let parser = Interpreter::default();
        assert_eq!(parser.parse_final("цера стоп"), Ok(Command::Stop));
        assert_eq!(
            parser.parse_final("цера метеор по взгляду"),
            Ok(Command::Cast { ability: "invoker_chaos_meteor", target: Target::Gaze })
        );
        assert_eq!(
            parser.parse_final("метеор шесть два"),
            Ok(Command::Cast {
                ability: "invoker_chaos_meteor",
                target: Target::Grid { size: 3, cells: [6, 2, 0], depth: 2 },
            })
        );
    }
}
