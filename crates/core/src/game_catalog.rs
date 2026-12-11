//! Read-only catalog. Names are metadata, not executable commands or bindings.
const HEROES: &str = include_str!("../../../assets/dota/heroes.tsv");
const ABILITIES: &str = include_str!("../../../assets/dota/hero-abilities.tsv");
const ITEMS: &str = include_str!("../../../assets/dota/items.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hero {
    pub id: u32,
    pub internal: &'static str,
    pub name: &'static str,
}

pub fn heroes() -> impl Iterator<Item = Hero> {
    HEROES.lines().filter_map(|line| {
        let mut fields = line.split('\t');
        Some(Hero {
            id: fields.next()?.parse().ok()?,
            internal: fields.next()?,
            name: fields.next()?,
        })
    })
}

pub fn hero_abilities(hero: &str) -> impl Iterator<Item = (&'static str, &'static str)> + '_ {
    ABILITIES.lines().filter_map(move |line| {
        let mut fields = line.split('\t');
        let owner = fields.next()?;
        let ability = fields.next()?;
        let name = fields.next()?;
        (owner == hero).then_some((ability, name))
    })
}

pub fn items() -> impl Iterator<Item = (&'static str, &'static str)> {
    ITEMS.lines().filter_map(|line| {
        let mut fields = line.split('\t');
        let key = fields.next()?;
        fields.next()?;
        Some((key, fields.next()?))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn pinned_snapshot_covers_all_heroes() {
        let all: Vec<_> = heroes().collect();
        assert_eq!(all.len(), 128);
        assert_eq!(all.iter().map(|h| h.internal).collect::<HashSet<_>>().len(), all.len());
        assert!(all.iter().all(|hero| hero_abilities(hero.internal).next().is_some()));
        assert!(hero_abilities("npc_dota_hero_pudge").any(|(id, _)| id == "pudge_meat_hook"));
        assert!(hero_abilities("not_a_hero").next().is_none());
        assert_eq!(items().count(), 522);
    }
}
