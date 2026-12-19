//! Exact, context-scoped semantic intents. No state mutation or execution.
use crate::{command::{Command, Interpreter, ParseError}, game_catalog};
const HEROES: &str = include_str!("../../../assets/dota/hero-names-ru.tsv");
const ITEMS: &str = include_str!("../../../assets/dota/item-names-ru.tsv");
const SPOKEN_ITEMS: &str = include_str!("../../../assets/dota/item-aliases-spoken-ru.tsv");

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Phase { #[default] Unknown, Draft, Playing }
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side { Enemy, Ally }

pub fn hero_names() -> impl Iterator<Item = (&'static str, &'static str)> {
    HEROES.lines().filter_map(|line| line.split_once('\t'))
}
pub fn item_names() -> impl Iterator<Item = (&'static str, &'static str)> {
    ITEMS.lines().chain(SPOKEN_ITEMS.lines()).filter_map(|line| line.split_once('\t'))
}
fn exact(names: impl Iterator<Item = (&'static str, &'static str)>, words: &[&str]) -> Option<&'static str> {
    let mut found = None;
    for (id, name) in names {
        if name.split_whitespace().eq(words.iter().copied()) {
            if found.is_some_and(|old| old != id) { return None; }
            found = Some(id);
        }
    }
    found
}
fn hero(words: &[&str]) -> Option<&'static str> {
    exact(hero_names(), words).or_else(|| {
        game_catalog::heroes().find(|h| h.name.split_whitespace().map(str::to_lowercase).eq(words.iter().copied())).map(|h| h.internal)
    })
}
fn item(words: &[&str]) -> Option<&'static str> {
    exact(item_names(), words)
}
fn draft(parser: &Interpreter, command: Command) -> Result<Command, ParseError> {
    if parser.phase == Phase::Draft { Ok(command) } else { Err(ParseError::InvalidPhase) }
}
pub(crate) fn parse(parser: &Interpreter, words: &[&str]) -> Option<Result<Command, ParseError>> {
    let unknown = ParseError::UnknownCommand;
    Some(match words {
        ["хочу", "пива"] => draft(parser, Command::PickHero { hero: "npc_dota_hero_spirit_breaker" }),
        ["блайндпик"] | ["блайндпикни", "мне", "похуй", "кого"] | ["выбери", "случайного", "героя"] => draft(parser, Command::BlindPick),
        ["пикни" | "пикнуть", rest @ ..] => hero(rest).ok_or(unknown).and_then(|hero| draft(parser, Command::PickHero { hero })),
        ["купи" | "купить", rest @ ..] => item(rest).ok_or(unknown).map(|item| Command::BuyItem { item }),
        ["прожми" | "используй" | "нажми", rest @ ..] => {
            // Longest exact item name, then a fully parsed target. Never guess a slot.
            let mut matched = None;
            for (id, name) in item_names() {
                let tokens: Vec<_> = name.split_whitespace().collect();
                if rest.starts_with(&tokens) && matched.is_none_or(|(_, len)| tokens.len() > len) {
                    matched = Some((id, tokens.len()));
                }
            }
            matched.ok_or(unknown).and_then(|(item, used)| parser.target(&rest[used..]).map(|target| Command::NamedItem { item, target }))
        }
        ["какие", "предметы" | "шмотки", "у", side, rest @ ..] => {
            let side = match *side { "вражеской" | "вражеского" => Some(Side::Enemy), "союзной" | "союзного" => Some(Side::Ally), _ => None };
            side.zip(hero(rest)).ok_or(unknown).map(|(side, hero)| Command::QueryItems { hero, side })
        }
        ["какой", "счет" | "счёт"] => Ok(Command::QueryScore),
        _ => return None,
    })
}

/// Offline text adaptation seed, NOT the live command-only decoder grammar.
pub fn seed() -> Vec<String> {
    let mut result = vec!["хочу пива".into(), "блайндпик".into(), "блайндпикни мне похуй кого".into(), "выбери случайного героя".into(), "какой счет".into(), "какой счёт".into()];
    for (_, alias) in hero_names() {
        result.push(format!("пикни {alias}"));
        result.push(format!("какие предметы у вражеского {alias}"));
    }
    for (_, alias) in item_names() {
        result.push(format!("купи {alias}"));
        result.push(format!("прожми {alias}"));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn catalog_integrity_and_exact_unique_names() {
        let heroes: BTreeSet<_> = game_catalog::heroes().map(|h| h.internal).collect();
        let items: BTreeSet<_> = game_catalog::items().map(|(id, _)| id).collect();
        let mut seen = BTreeSet::new();
        for (id, alias) in hero_names() {
            assert!(heroes.contains(id));
            assert!(seen.insert(alias));
            let p = Interpreter { phase: Phase::Draft, ..Interpreter::default() };
            assert_eq!(p.parse_final(&format!("пикни {alias}")), Ok(Command::PickHero { hero: id }));
        }
        assert_eq!(hero_names().map(|(id, _)| id).collect::<BTreeSet<_>>(), heroes);
        seen.clear();
        for (id, alias) in item_names() {
            assert!(items.contains(id));
            assert!(seen.insert(alias));
            let p = Interpreter::default();
            assert_eq!(p.parse_final(&format!("купи {alias}")), Ok(Command::BuyItem { item: id }));
            assert_eq!(p.parse_final(&format!("прожми {alias}")), Ok(Command::NamedItem { item: id, target: crate::command::Target::CurrentCursor }));
        }
        assert_eq!(seen.len(), 589);
        assert_eq!(item_names().map(|(id, _)| id).collect::<BTreeSet<_>>().len(), 180);
    }
    #[test]
    fn context_and_negation() {
        let p = Interpreter::default();
        assert_eq!(p.parse_final("хочу пива"), Err(ParseError::InvalidPhase));
        assert_eq!(p.parse_final("пикни бару"), Err(ParseError::InvalidPhase));
        let p = Interpreter { phase: Phase::Draft, ..p };
        assert_eq!(p.parse_final("ада хочу пива"), Ok(Command::PickHero { hero: "npc_dota_hero_spirit_breaker" }));
        assert_eq!(p.parse_final("блайндпикни мне похуй кого"), Ok(Command::BlindPick));
        assert_eq!(p.parse_final("пикни квопу"), Ok(Command::PickHero { hero: "npc_dota_hero_queenofpain" }));
        assert_eq!(p.parse_final("купи дагер"), Ok(Command::BuyItem { item: "blink" }));
        assert_eq!(p.parse_final("ада пикни петуха"), Ok(Command::PickHero { hero: "npc_dota_hero_skywrath_mage" }));
        assert_eq!(p.parse_final("пикни фуру"), Ok(Command::PickHero { hero: "npc_dota_hero_furion" }));
        assert_eq!(p.parse_final("купи гарпун"), Ok(Command::BuyItem { item: "harpoon" }));
        assert_eq!(p.parse_final("купи лотар"), Ok(Command::BuyItem { item: "invis_sword" }));
        assert_eq!(p.parse_final("купи шб"), Ok(Command::BuyItem { item: "invis_sword" }));
        assert_eq!(p.parse_final("купи сильвер"), Ok(Command::BuyItem { item: "silver_edge" }));
        for text in ["купи молнии", "купи стики", "купи молчанку", "пикни бист", "пикни змею"] {
            assert!(p.parse_final(text).is_err(), "{text}");
        }
        assert_eq!(p.parse_final("прожми бкб"), Ok(Command::NamedItem { item: "black_king_bar", target: crate::command::Target::CurrentCursor }));
        assert_eq!(p.parse_final("какие шмотки у вражеской квопы"), Ok(Command::QueryItems { hero: "npc_dota_hero_queenofpain", side: Side::Enemy }));
        for text in ["не хочу пива", "хочу пива после игры", "пикни бару или квопу", "не прожми бкб", "купи дагер или бкб", "какие шмотки у квопы", "прожми бкб пожалуйста потом"] { assert!(p.parse_final(text).is_err(), "{text}"); }
    }
}
