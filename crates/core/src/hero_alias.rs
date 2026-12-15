//! Curated spoken aliases scoped to an explicitly selected hero.
//! Named ability intents do not imply availability, cast behavior or a key binding.
use crate::game_catalog;
const ALIASES: &str = include_str!("../../../assets/dota/ability-aliases-ru.tsv");
const EXPANDED: &str = include_str!("../../../assets/dota/ability-aliases-expanded.tsv");
const SPOKEN: &str = include_str!("../../../assets/dota/ability-aliases-spoken-ru.tsv");
const LANGUAGE_ONLY: &str = include_str!("../../../assets/dota/ability-language-only.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Alias {
    pub hero: &'static str,
    pub ability: &'static str,
    pub phrase: &'static str,
}

fn read_rows(source: &'static str) -> impl Iterator<Item = Alias> {
    source.lines().filter_map(|line| {
        let mut f = line.split('\t');
        Some(Alias { hero: f.next()?, ability: f.next()?, phrase: f.next()? })
    })
}
/// Frozen 600-row benchmark; do not extend this iterator.
pub fn entries() -> impl Iterator<Item = Alias> { read_rows(ALIASES) }
pub fn runtime_entries() -> impl Iterator<Item = Alias> { entries().chain(read_rows(EXPANDED)).chain(read_rows(SPOKEN)) }
/// Lexical adaptation only: passive/contextual names are not new cast aliases.
pub fn language_only() -> impl Iterator<Item = Alias> { read_rows(LANGUAGE_ONLY) }
pub fn for_hero(hero: &str) -> impl Iterator<Item = Alias> + '_ {
    runtime_entries().filter(move |a| a.hero == hero)
}
pub fn hero_id(value: &str) -> Option<&'static str> {
    game_catalog::heroes().find(|h| h.internal == value || h.internal.strip_prefix("npc_dota_hero_") == Some(value)).map(|h| h.internal)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;
    #[test]
    fn expanded_active_coverage_and_exact_intents() {
        use crate::command::{Command, Interpreter};
        let coverage = include_str!("../../../assets/dota/ability-coverage-online.tsv");
        let mut seen = BTreeSet::new();
        let mut covered = BTreeSet::new();
        for a in runtime_entries() {
            assert!(seen.insert((a.hero, a.phrase)), "duplicate {a:?}");
            assert!(game_catalog::hero_abilities(a.hero).any(|(id, _)| id == a.ability), "{a:?}");
            covered.insert((a.hero, a.ability));
            let mut parser = Interpreter::default();
            assert!(parser.select_hero(a.hero));
            assert!(matches!(parser.parse_final(&format!("ада примени {}", a.phrase)),
                Ok(Command::NamedAbility { hero, ability, .. }) if hero == a.hero && ability == a.ability), "{a:?}");
        }
        let mut active = 0;
        for line in coverage.lines().skip(1) {
            let f: Vec<_> = line.split('\t').collect();
            if f[4] == "active_candidate" {
                assert!(covered.contains(&(f[0], f[1])), "missing {}", f[1]);
                active += 1;
            }
        }
        assert_eq!(active, 506);
        assert_eq!(seen.len(), 1391);
        let mut p = Interpreter::default();
        assert!(p.select_hero("pudge"));
        assert!(matches!(p.parse_final("ада примени вонючки"),
            Ok(Command::NamedAbility { ability: "pudge_rot", .. })));
        assert!(p.parse_final("ада не примени вонючки").is_err());
        assert!(p.select_hero("skywrath_mage"));
        assert!(p.parse_final("ада примени вонючки").is_err());
        for a in language_only() {
            assert!(game_catalog::hero_abilities(a.hero).any(|(id, _)| id == a.ability), "{a:?}");
        }
        let mut p = Interpreter::default();
        assert!(p.select_hero("faceless_void"));
        assert!(p.parse_final("ада примени обратный тайм волк").is_err());
        assert!(p.parse_final("ада примени reverse time walk").is_err());
        assert!(p.select_hero("visage"));
        assert!(p.parse_final("ада примени stone form").is_err());
        assert!(p.select_hero("nevermore"));
        assert!(p.parse_final("ада примени shadowraze").is_err());
        p.clear_hero();
        assert!(p.parse_final("ада примени глейшер").is_err());
    }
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
