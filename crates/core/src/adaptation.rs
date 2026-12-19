//! Deterministic text seed for external Kaldi graph adaptation. Not acoustic training.
use crate::{catalog::SPELLS, command::{AddressMode, Interpreter}, game_catalog, grammar, hero_alias, vocabulary::Vocabulary};
use std::collections::{BTreeMap, BTreeSet};

pub const V2_EXTRA: &str = include_str!("../../../model-tools/legacy-v2/extra.txt");
pub const V2_PRONUNCIATIONS: &str = include_str!("../../../model-tools/legacy-v2/reviewed-stress-additions.dic");

/// Hand-authored proposals, not reviewed phonetic data. Experimental graph only.
pub const RU_PHONE_CANDIDATES: &str = include_str!("../../../model-tools/pronunciation-candidates-ru.dic");

/// Check raw candidate phones against an explicitly supplied symbol table.
/// This checks spelling/inventory only, not pronunciation quality.
pub fn unknown_candidate_phones(inventory: &str) -> BTreeSet<String> {
    let phones: BTreeSet<_> = inventory.lines().filter_map(|line| line.split_whitespace().next()).collect();
    RU_PHONE_CANDIDATES.lines().flat_map(|line| line.split_whitespace().skip(1))
        .filter(|phone| !phones.contains(phone)).map(str::to_owned).collect()
}

pub struct Seed {
    pub text: BTreeSet<String>,
    /// Word -> number of unique seed lines containing this word.
    pub missing: BTreeMap<String, usize>,
}
pub fn build(vocab: &Vocabulary) -> Seed {
    build_with_profile(vocab, &crate::user_alias::Profile::default())
}

pub fn build_with_profile(vocab: &Vocabulary, profile: &crate::user_alias::Profile) -> Seed {
    let mut text: BTreeSet<String> = V2_EXTRA.lines().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
    text.extend(SPELLS.iter().flat_map(|s| s.intent_phrases(true)).map(str::to_owned));
    text.extend(hero_alias::runtime_entries().map(|a| a.phrase.to_owned()));
    // Include non-executable terms as ordinary vocabulary, never command templates.
    text.extend(hero_alias::language_only().map(|a| a.phrase.to_owned()));
    // Conversation, map calls, and ambiguous nicknames: LM only.
    text.extend(include_str!("../../../assets/dota/gameplay-language-ru.txt").lines().map(str::to_owned));
    for hero in game_catalog::heroes() {
        let mut parser = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        if parser.select_hero(hero.internal) {
            text.extend(grammar::candidates(&parser));
        }
    }
    // New intent phrases are offline LM candidates, not a live grammar expansion.
    for phrase in crate::intent::seed() {
        text.insert(format!("ада {phrase}"));
        text.insert(phrase);
    }
    text.insert("айс волл".into());
    text.insert("ада айс волл".into());
    // Preserve each word as a unigram in the seed, including numbers needed by larger grids.
    text.extend(vocab.missing_required());
    text.extend(profile.seed_lines());
    summarize(text, vocab)
}

/// Separate complete lines for a Russian-first graph review. Do not silently
/// drop individual English words from mixed-language commands.
pub fn without_latin(seed: &Seed, vocab: &Vocabulary) -> Seed {
    let text = seed.text.iter().filter(|line| !line.chars().any(|c| c.is_ascii_alphabetic())).cloned().collect();
    summarize(text, vocab)
}

fn summarize(text: BTreeSet<String>, vocab: &Vocabulary) -> Seed {
    let mut missing = BTreeMap::new();
    for phrase in &text {
        let unique: BTreeSet<_> = phrase.split_whitespace().filter(|word| !vocab.contains(word)).collect();
        for word in unique {
            *missing.entry(word.to_owned()).or_insert(0) += 1;
        }
    }
    Seed { text, missing }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn phonetic_candidates_are_distinct_and_stress_matches_token_class() {
        let mut seen = BTreeSet::new();
        for row in RU_PHONE_CANDIDATES.lines() {
            assert!(seen.insert(row));
            let mut fields = row.split_whitespace();
            let word = fields.next().unwrap();
            let phones: Vec<_> = fields.collect();
            assert!(!phones.is_empty());
            let expected = match word {
                "бкб" | "тхд" => 3,
                "т1" | "т2" | "т3" | "т4" | "цм" | "шб" => 2,
                _ => 1,
            };
            assert_eq!(phones.iter().filter(|p| p.ends_with('1')).count(), expected, "{word}");
        }
        let inventory = RU_PHONE_CANDIDATES.lines().flat_map(|l| l.split_whitespace().skip(1)).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("\n");
        assert!(unknown_candidate_phones(&inventory).is_empty());
        assert!(unknown_candidate_phones("a0 1\na1 2\n").contains("g"));
    }
    #[test]
    fn preserves_legacy_and_every_hero_without_treating_seed_as_test_data() {
        let vocab = Vocabulary::read("ада 1\nметеор 2\n".as_bytes()).unwrap();
        let seed = build(&vocab);
        assert!(V2_EXTRA.lines().all(|l| seed.text.contains(l)));
        assert_eq!(V2_PRONUNCIATIONS.lines().count(), 44);
        assert!(seed.text.contains("ада примени хук"));
        assert!(seed.text.contains("ада примени хекс"));
        assert!(seed.text.contains("метеор"));
        assert!(seed.text.contains("ада примени глейшер"));
        assert!(seed.text.contains("ада примени глейсир"));
        assert!(seed.text.contains("ада примени вонючки"));
        assert!(seed.text.contains("ада пикни петуха"));
        assert!(seed.text.contains("ада купи лотар"));
        assert!(seed.text.contains("тильтанул"));
        assert!(seed.text.contains("молнии"));
        assert!(!seed.text.contains("ада купи молнии"));
        assert!(seed.text.contains("ада купи дайгон второй"));
        assert!(RU_PHONE_CANDIDATES.lines().filter(|l| l.starts_with("глейсир ")).count() == 2);
        assert!(seed.text.contains("ада примени glacier"));
        assert!(seed.text.contains("reverse time walk"));
        assert!(!seed.text.contains("ада примени reverse time walk"));
        assert!(seed.missing.contains_key("glacier"));
        assert!(seed.text.contains("ада подготовь метеор"));
        assert!(!seed.missing.contains_key("ада"));
        assert!(seed.missing.contains_key("хук"));
        assert!(seed.missing.contains_key("курьерчика"));
        assert!(seed.text.len() < 30_000);
        let ru = without_latin(&seed, &vocab);
        assert!(ru.text.contains("ада примени глейшер"));
        assert!(!ru.text.contains("ада примени glacier"));
        assert!(!ru.text.contains("ада примени"));
        assert!(!ru.missing.contains_key("glacier"));
        assert!(ru.text.is_subset(&seed.text));
        assert!(ru.text.iter().all(|line| !line.chars().any(|c| c.is_ascii_alphabetic())));
    }
}
