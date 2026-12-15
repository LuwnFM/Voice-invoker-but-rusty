//! Candidate language-model phrases, not an authorization or execution grammar.
use crate::{command::{AddressMode, Interpreter, PREPARE_PREFIXES, ADDRESS}, universal::FIXED};
use std::collections::{BTreeSet, BTreeMap};

#[derive(Debug)]
pub struct GrammarPlan {
    pub phrases: Vec<String>,
    /// Entire phrases omitted if any constituent word is unavailable.
    pub omitted: BTreeMap<String, Vec<String>>,
}

const NUMBERS: &[&str] = &["один", "два", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять"];

/// Generate bounded candidates from the same interpreter configuration.
/// This is an n-gram bias, not a strict language: FinalGate must still validate output.
/// Initially cover a single grid cell, gaze, and untargeted casts/preparations.
/// Multi-level targets remain supported by the full graph and parser.
pub fn candidates(parser: &Interpreter) -> BTreeSet<String> {
    let mut bodies = BTreeSet::new();
    bodies.insert("отмена".to_owned());
    bodies.extend(FIXED.iter().map(|(phrase, _)| (*phrase).to_owned()));
    for spell in parser.invoker_spells() {
        for phrase in spell.intent_phrases(parser.expanded_model) {
            bodies.insert(phrase.to_owned());
            for prefix in PREPARE_PREFIXES {
                bodies.insert(format!("{prefix} {phrase}"));
            }
            if spell.target {
                bodies.insert(format!("{phrase} по взгляду"));
                for target in NUMBERS {
                    bodies.insert(format!("{phrase} {target}"));
                }
            }
        }
    }
    if let Some(hero) = parser.selected_hero {
        for alias in crate::hero_alias::for_hero(hero) {
            bodies.insert(format!("примени {}", alias.phrase));
            bodies.insert(format!("примени {} по взгляду", alias.phrase));
            for target in NUMBERS {
                bodies.insert(format!("примени {} {target}", alias.phrase));
            }
        }
    }
    for prefix in ["способность", "предмет"] {
        for number in &NUMBERS[..6] {
            bodies.insert(format!("{prefix} {number}"));
        }
    }
    for prefix in ["иди", "атакуй", "нейтральный", "телепорт"] {
        bodies.insert(prefix.to_owned());
        bodies.insert(format!("{prefix} по взгляду"));
        for number in NUMBERS {
            bodies.insert(format!("{prefix} {number}"));
        }
    }
    let mut phrases = BTreeSet::new();
    for body in bodies {
        let addressed = format!("{ADDRESS} {body}");
        if parser.parse_final(&addressed).is_ok() {
            phrases.insert(addressed);
        }
        if (parser.address == AddressMode::Optional || body == "отмена") && parser.parse_final(&body).is_ok() {
            phrases.insert(body);
        }
    }
    phrases
}

/// Compact contextual bias seed: full addressed casts, not a Cartesian product of targets.
pub fn hotwords(parser: &Interpreter) -> BTreeSet<String> {
    let mut phrases = BTreeSet::new();
    let mut add = |body: &str| {
        let addressed = format!("{ADDRESS} {body}");
        if parser.parse_final(&addressed).is_ok() { phrases.insert(addressed); }
        if parser.address == AddressMode::Optional && parser.parse_final(body).is_ok() {
            phrases.insert(body.to_owned());
        }
    };
    for (phrase, _) in FIXED { add(phrase); }
    add("отмена");
    for spell in parser.invoker_spells() {
        for phrase in spell.intent_phrases(parser.expanded_model) { add(phrase); }
    }
    if let Some(hero) = parser.selected_hero {
        for alias in crate::hero_alias::for_hero(hero) {
            add(&format!("примени {}", alias.phrase));
        }
    }
    phrases
}

pub fn plan(parser: &Interpreter, mut known: impl FnMut(&str) -> bool) -> GrammarPlan {
    let mut phrases = Vec::new();
    let mut omitted = BTreeMap::new();
    let mut cache = BTreeMap::new();
    for phrase in candidates(parser) {
        let missing: BTreeSet<_> = phrase.split_whitespace()
            .filter(|word| !*cache.entry((*word).to_owned()).or_insert_with(|| known(word)))
            .map(str::to_owned).collect();
        if missing.is_empty() {
            phrases.push(phrase);
        } else {
            omitted.insert(phrase, missing.into_iter().collect());
        }
    }
    GrammarPlan { phrases, omitted }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn candidate_modes_and_whole_phrase_oov_filtering() {
        let parser = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        let all = candidates(&parser);
        assert!(all.contains("ада выбери куру"));
        assert!(!all.contains("выбери куру"));
        assert!(!all.contains("ада метеор"));
        assert!(all.contains("отмена"));
        assert!(all.iter().all(|p| parser.parse_final(p).is_ok()));
        let filtered = plan(&parser, |word| word != "куру");
        assert!(!filtered.phrases.iter().any(|p| p.contains("куру")));
        assert_eq!(filtered.omitted["ада выбери куру"], ["куру"]);
        assert!(filtered.phrases.iter().any(|p| p == "ада выбери курьера"));
        let mut invoker = Interpreter::default();
        assert!(invoker.select_hero("invoker"));
        let all = candidates(&invoker);
        assert!(all.contains("метеор шесть"));
        assert!(all.contains("ада подготовь метеор"));
        assert!(all.len() < 5000);
        let mut pudge = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        assert!(pudge.select_hero("pudge"));
        let all = candidates(&pudge);
        assert!(all.contains("ада примени хук шесть"));
        assert!(!all.contains("ада метеор"));
        assert!(!all.contains("ада примени хекс"));
        let bias = hotwords(&pudge);
        assert!(bias.contains("ада примени хук"));
        assert!(!bias.contains("ада примени хекс"));
        assert!(!bias.contains("ада метеор"));
        assert!(bias.iter().all(|p| pudge.parse_final(p).is_ok()));
        assert!(bias.len() < all.len());
        pudge.address = AddressMode::Optional;
        assert!(hotwords(&pudge).contains("примени хук"));
        assert!(!hotwords(&pudge).contains("примени хекс"));
    }
}
