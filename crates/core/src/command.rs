//! Final transcript interpreter. Never executes native input.
use crate::{catalog::{Spell, SPELLS}, grid, universal::{self, Direction, InventorySlot}};

pub const ADDRESS: &str = "ада";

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
    NamedAbility { hero: &'static str, ability: &'static str, target: Target },
    Prepare { ability: &'static str },
    Move { target: Target },
    Stop,
    Cancel,
    SelectHero,
    CenterCamera,
    ShowGrid,
    Attack { target: Target },
    AbilitySlot { slot: u8, target: Target },
    UseItem { slot: InventorySlot, target: Target },
    SelectCourier,
    DeliverItems,
    OpenShop,
    CloseShop,
    Scoreboard,
    PanCamera(Direction),
    NamedItem { item: &'static str, target: Target },
    BuyItem { item: &'static str },
    PickHero { hero: &'static str },
    BlindPick,
    QueryItems { hero: &'static str, side: crate::intent::Side },
    QueryScore,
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
    InvalidPhase,
    AmbiguousSequence,
}

pub struct Interpreter {
    pub address: AddressMode,
    pub grid_size: u8,
    pub expanded_model: bool,
    pub selected_hero: Option<&'static str>,
    pub phase: crate::intent::Phase,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self {
            address: AddressMode::Optional,
            grid_size: 3,
            expanded_model: true,
            selected_hero: None,
            phase: crate::intent::Phase::Unknown,
        }
    }
}

fn unit(word: &str) -> Option<u8> {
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
        _ => None,
    }
}

// Greedy spoken tens: "двадцать один шесть" means cells 21, 6.
// For two separate cells 20 and 1, use "двадцать ячейка один".
fn number(words: &[&str]) -> Option<(u8, usize)> {
    let first = *words.first()?;
    if let Some(value) = unit(first) {
        return Some((value, 1));
    }
    let value = match first {
        "десять" => 10,
        "одиннадцать" => 11,
        "двенадцать" => 12,
        "тринадцать" => 13,
        "четырнадцать" => 14,
        "пятнадцать" => 15,
        "шестнадцать" => 16,
        "семнадцать" => 17,
        "восемнадцать" => 18,
        "девятнадцать" => 19,
        "двадцать" => 20,
        "тридцать" => 30,
        "сорок" => 40,
        "пятьдесят" => 50,
        "шестьдесят" => 60,
        "семьдесят" => 70,
        "восемьдесят" => 80,
        _ => return first.parse::<u8>().ok().map(|n| (n, 1)),
    };
    if value >= 20 {
        if let Some(next) = words.get(1).and_then(|w| unit(w)) {
            return Some((value + next, 2));
        }
    }
    Some((value, 1))
}

impl Interpreter {
    /// Resolve against the pinned catalog; unknown selections leave the old state untouched.
    pub fn select_hero(&mut self, value: &str) -> bool {
        let Some(hero) = crate::hero_alias::hero_id(value) else { return false; };
        self.selected_hero = Some(hero);
        true
    }

    /// Clear all hero-specific behavior, including the Invoker compatibility module.
    pub fn clear_hero(&mut self) { self.selected_hero = None; }

    /// The historical Invoker catalog is an explicit module, not a universal default.
    pub fn invoker_spells(&self) -> &'static [Spell] {
        if self.selected_hero == Some("npc_dota_hero_invoker") { SPELLS } else { &[] }
    }

    pub(crate) fn target(&self, words: &[&str]) -> Result<Target, ParseError> {
        if words.is_empty() {
            return Ok(Target::CurrentCursor);
        }
        if words == ["взгляд"] || words == ["по", "взгляду"] {
            return Ok(Target::Gaze);
        }
        let mut cells = [0; 3];
        let mut depth = 0;
        let mut remaining = words;
        while !remaining.is_empty() {
            if depth == grid::MAX_DEPTH {
                return Err(ParseError::InvalidTarget);
            }
            if remaining[0] == "ячейка" {
                remaining = &remaining[1..];
            }
            let (cell, consumed) = number(remaining).ok_or(ParseError::InvalidTarget)?;
            cells[depth] = cell;
            depth += 1;
            remaining = &remaining[consumed..];
        }
        grid::center(self.grid_size, &cells[..depth]).map_err(|_| ParseError::InvalidTarget)?;
        Ok(Target::Grid {
            size: self.grid_size,
            cells,
            depth: depth as u8,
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
        if words == ["отмена"] || words == [ADDRESS, "отмена"] {
            return Ok(Command::Cancel);
        }
        if words[0] == ADDRESS {
            words.remove(0);
        } else if self.address == AddressMode::Required {
            return Err(ParseError::MissingAddress);
        }
        if words.is_empty() {
            return Err(ParseError::Empty);
        }
        if let Some(result) = crate::intent::parse(self, &words) {
            return result;
        }
        if let Some(result) = universal::parse(self, &words) {
            return result;
        }
        if words.first() == Some(&"примени") {
            let hero = self.selected_hero.ok_or(ParseError::UnknownCommand)?;
            let rest = &words[1..];
            let mut matched = None;
            for alias in crate::hero_alias::for_hero(hero) {
                let tokens: Vec<_> = alias.phrase.split_whitespace().collect();
                if rest.starts_with(&tokens) && matched.as_ref().is_none_or(|(_, len)| tokens.len() > *len) {
                    matched = Some((alias.ability, tokens.len()));
                }
            }
            let (ability, used) = matched.ok_or(ParseError::UnknownCommand)?;
            return Ok(Command::NamedAbility { hero, ability, target: self.target(&rest[used..])? });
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
        for spell in self.invoker_spells() {
            for phrase in spell.intent_phrases(self.expanded_model) {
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

    fn invoker() -> Interpreter {
        let mut p = Interpreter::default();
        assert!(p.select_hero("invoker"));
        p
    }

    #[test]
    fn no_implicit_hero_and_clear_removes_all_hero_intents() {
        let mut p = Interpreter::default();
        assert_eq!(p.selected_hero, None);
        assert!(p.parse_final("метеор").is_err());
        assert!(p.parse_final("примени хук").is_err());
        assert_eq!(p.parse_final("стоп"), Ok(Command::Stop));
        assert!(p.select_hero("invoker"));
        assert!(p.parse_final("метеор").is_ok());
        assert!(p.select_hero("pudge"));
        assert!(p.parse_final("метеор").is_err());
        assert!(p.parse_final("примени хук").is_ok());
        p.clear_hero();
        assert!(p.parse_final("примени хук").is_err());
        assert_eq!(p.parse_final("стоп"), Ok(Command::Stop));
    }

    #[test]
    fn address_optional_or_required() {
        let parser = invoker();
        assert_eq!(
            parser.parse_final("Ада, метеор, шесть два"),
            parser.parse_final("метеор шесть два")
        );
        let strict = Interpreter { address: AddressMode::Required, ..parser };
        assert_eq!(strict.parse_final("метеор"), Err(ParseError::MissingAddress));
        assert_eq!(strict.parse_final("отмена"), Ok(Command::Cancel));
        assert_eq!(strict.parse_final("ада стоп"), Ok(Command::Stop));
        assert!(strict.parse_final("надо стоп").is_err());
        assert!(strict.parse_final("адаптация стоп").is_err());
        assert!(strict.parse_final("цера стоп").is_err());
    }

    #[test]
    fn all_original_phrases_and_preparation_prefixes() {
        let parser = invoker();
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
    fn audited_ice_wall_variant_respects_preparation_and_context() {
        let p = invoker();
        assert_eq!(p.parse_final("айс волл"), Ok(Command::Cast { ability: "invoker_ice_wall", target: Target::CurrentCursor }));
        assert_eq!(p.parse_final("подготовь айс волл"), Ok(Command::Prepare { ability: "invoker_ice_wall" }));
        assert!(p.parse_final("айс волл шесть").is_err());
        assert!(Interpreter::default().parse_final("айс волл").is_err());
        let p = Interpreter { expanded_model: false, ..p };
        assert!(p.parse_final("айс волл").is_err());
    }

    #[test]
    fn rejects_unknown_words_and_invalid_targets() {
        let parser = invoker();
        assert!(parser.parse_final("запиши метеор").is_err());
        assert!(parser.parse_final("метеор [unk]").is_err());
        assert!(parser.parse_final("метеор 10").is_err());
        assert!(parser.parse_final("метеор шесть два пожалуйста").is_err());
        assert!(parser.parse_final("инвиз шесть").is_err());
        assert!(parser.parse_final("подготовь метеор шесть").is_err());
    }

    #[test]
    fn large_grid_supports_spoken_compound_numbers() {
        let parser = Interpreter { grid_size: 9, ..invoker() };
        assert_eq!(
            parser.parse_final("метеор восемьдесят один шесть"),
            Ok(Command::Cast {
                ability: "invoker_chaos_meteor",
                target: Target::Grid { size: 9, cells: [81, 6, 0], depth: 2 },
            })
        );
        assert_eq!(
            parser.parse_final("иди двадцать ячейка один"),
            Ok(Command::Move { target: Target::Grid { size: 9, cells: [20, 1, 0], depth: 2 } })
        );
        assert!(parser.parse_final("метеор восемьдесят два").is_err());
        assert!(parser.parse_final("метеор шесть ячейка").is_err());
    }

    #[test]
    fn hero_catalog_can_be_swapped_without_changing_universal_commands() {
        let parser = Interpreter::default();
        assert_eq!(parser.parse_final("метеор"), Err(ParseError::UnknownCommand));
        assert_eq!(parser.parse_final("стоп"), Ok(Command::Stop));
    }

    #[test]
    fn universal_and_gaze_commands_are_typed_intents() {
        let parser = invoker();
        assert_eq!(parser.parse_final("ада стоп"), Ok(Command::Stop));
        assert_eq!(
            parser.parse_final("ада метеор по взгляду"),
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

#[cfg(test)]
mod hero_tests {
    use super::*;
    #[test]
    fn hero_scope_requires_explicit_verb_and_does_not_infer_slots() {
        let mut p = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        assert!(p.select_hero("pudge"));
        assert_eq!(p.parse_final("ада примени хук шесть"), Ok(Command::NamedAbility {
            hero: "npc_dota_hero_pudge", ability: "pudge_meat_hook",
            target: Target::Grid { size: 3, cells: [6, 0, 0], depth: 1 }
        }));
        assert!(p.parse_final("ада хук").is_err());
        assert!(p.parse_final("ада метеор").is_err());
        assert!(p.parse_final("ада примени хук потом").is_err());
        assert!(p.parse_final("ада не примени хук").is_err());
        assert!(p.select_hero("lion"));
        assert!(p.parse_final("ада примени хук").is_err());
        assert!(matches!(p.parse_final("ада примени хекс"), Ok(Command::NamedAbility { ability: "lion_voodoo", .. })));
        assert!(!p.select_hero("unknown"));
        assert!(p.select_hero("invoker"));
        assert!(matches!(p.parse_final("ада метеор"), Ok(Command::Cast { .. })));
    }
}
