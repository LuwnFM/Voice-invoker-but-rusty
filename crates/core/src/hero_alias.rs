//! Curated spoken aliases scoped to an explicitly selected hero.
//! Named ability intents do not imply availability, cast behavior or a key binding.
use crate::game_catalog;
const ALIASES: &str = include_str!("../../../assets/dota/ability-aliases-ru.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alias {
    pub hero: &'static str,
    pub ability: &'static str,
    pub phrase: &'static str,
}

pub fn entries() -> impl Iterator<Item = Alias> {
    ALIASES.lines().filter_map(|line| {
        let mut f = line.split('\t');
        Some(Alias { hero: f.next()?, ability: f.next()?, phrase: f.next()? })
    })
}
pub fn for_hero(hero: &str) -> impl Iterator<Item = Alias> + '_ {
    entries().filter(move |a| a.hero == hero)
}
pub fn hero_id(value: &str) -> Option<&'static str> {
    game_catalog::heroes().find(|h| h.internal == value || h.internal.strip_prefix("npc_dota_hero_") == Some(value)).map(|h| h.internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn aliases_are_unique_per_hero_and_refer_to_snapshot() {
        let mut seen = BTreeSet::new();
        for a in entries() {
            assert!(seen.insert((a.hero, a.phrase)), "duplicate {a:?}");
            assert!(game_catalog::hero_abilities(a.hero).any(|(id, _)| id == a.ability), "{a:?}");
        }
        assert_eq!(seen.len(), 600);
        assert!(game_catalog::heroes().all(|hero| hero.internal == "npc_dota_hero_invoker" || for_hero(hero.internal).next().is_some()));
        assert_eq!(hero_id("pudge"), Some("npc_dota_hero_pudge"));
        assert!(hero_id("invalid").is_none());
    }
}
