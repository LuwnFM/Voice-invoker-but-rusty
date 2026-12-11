//! Hero-independent text commands. Intents only; no OS input.
use crate::command::{Command, Interpreter, ParseError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction { Up, Down, Left, Right }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InventorySlot { Main(u8), Neutral, Teleport }

/// Shared grammar fragments, used by vocabulary checking and parser tests.
pub const FIXED: &[(&str, Command)] = &[
    ("стоп", Command::Stop),
    ("остановись", Command::Stop),
    ("выбери героя", Command::SelectHero),
    ("камера на меня", Command::CenterCamera),
    ("сетка", Command::ShowGrid),
    ("выбери курьера", Command::SelectCourier),
    ("выбери куру", Command::SelectCourier),
    ("выбери курьерчика", Command::SelectCourier),
    ("выбери курицу", Command::SelectCourier),
    ("доставь предметы", Command::DeliverItems),
    ("открой магазин", Command::OpenShop),
    ("закрой магазин", Command::CloseShop),
    ("таблица счета", Command::Scoreboard),
    ("камера вверх", Command::PanCamera(Direction::Up)),
    ("камера вниз", Command::PanCamera(Direction::Down)),
    ("камера влево", Command::PanCamera(Direction::Left)),
    ("камера вправо", Command::PanCamera(Direction::Right)),
];

pub const SLOT_WORDS: &str = "способность предмет нейтральный телепорт атакуй иди цель ячейка";
pub const SLOT_PREFIXES: &[&str] = &["способность", "предмет"];

fn slot(word: &str) -> Option<u8> {
    match word {
        "один" | "1" => Some(1),
        "два" | "2" => Some(2),
        "три" | "3" => Some(3),
        "четыре" | "4" => Some(4),
        "пять" | "5" => Some(5),
        "шесть" | "6" => Some(6),
        _ => None,
    }
}

pub fn parse(parser: &Interpreter, words: &[&str]) -> Option<Result<Command, ParseError>> {
    if let Some((_, command)) = FIXED.iter().find(|(phrase, _)| phrase.split_whitespace().eq(words.iter().copied())) {
        return Some(Ok(command.clone()));
    }
    let result = match words {
        ["иди", rest @ ..] if !rest.is_empty() => parser.target(rest).map(|target| Command::Move { target }),
        ["атакуй", rest @ ..] => parser.target(rest).map(|target| Command::Attack { target }),
        ["способность", number, rest @ ..] => slot(number)
            .ok_or(ParseError::InvalidTarget)
            .and_then(|slot| parser.target(rest).map(|target| Command::AbilitySlot { slot, target })),
        ["предмет", number, rest @ ..] => slot(number)
            .ok_or(ParseError::InvalidTarget)
            .and_then(|slot| parser.target(rest).map(|target| Command::UseItem { slot: InventorySlot::Main(slot), target })),
        ["нейтральный", rest @ ..] => parser.target(rest).map(|target| Command::UseItem { slot: InventorySlot::Neutral, target }),
        ["телепорт", rest @ ..] => parser.target(rest).map(|target| Command::UseItem { slot: InventorySlot::Teleport, target }),
        ["способность" | "предмет" | "иди"] => Err(ParseError::InvalidTarget),
        _ => return None,
    };
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{AddressMode, Target};

    #[test]
    fn universal_works_without_any_hero_module() {
        let p = Interpreter { hero_spells: &[], address: AddressMode::Required, ..Interpreter::default() };
        for (phrase, expected) in FIXED {
            assert_eq!(p.parse_final(&format!("ада {phrase}")), Ok(expected.clone()));
        }
        assert_eq!(p.parse_final("ада способность два"), Ok(Command::AbilitySlot { slot: 2, target: Target::CurrentCursor }));
        assert_eq!(p.parse_final("ада предмет шесть"), Ok(Command::UseItem { slot: InventorySlot::Main(6), target: Target::CurrentCursor }));
        assert!(p.parse_final("ада способность семь").is_err());
        assert!(p.parse_final("ада предмет").is_err());
        assert!(p.parse_final("ада камера вправо потом влево").is_err());
        assert!(p.parse_final("надо атакуй").is_err());
        assert!(p.parse_final("ада атакуй шесть два").is_ok());
        for phrase in ["ада кура", "ада курьер", "ада курьерчик", "ада купи куру", "ада не выбирай куру", "ада выбери куру потом", "выбери куру"] {
            assert!(p.parse_final(phrase).is_err(), "{phrase}");
        }
    }
}
