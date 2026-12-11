//! Read-only glossary lookup, never converted into a Command.
const GLOSSARY: &str = include_str!("../../../datasets/ru-dota/glossary.tsv");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Definition {
    pub id: &'static str,
    pub category: &'static str,
    pub term: &'static str,
    pub explanation: &'static str,
}

pub fn entries() -> impl Iterator<Item = Definition> {
    GLOSSARY.lines().filter_map(|line| {
        let mut parts = line.splitn(4, '\t');
        Some(Definition {
            id: parts.next()?,
            category: parts.next()?,
            term: parts.next()?,
            explanation: parts.next()?,
        })
    })
}

/// Exact normalized lookup; all meanings are retained for ambiguous terms.
pub fn lookup(term: &str) -> Vec<Definition> {
    let normalized = term.trim().to_lowercase().replace('ё', "е");
    entries().filter(|entry| entry.term.replace('ё', "е") == normalized).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn corpus_lookup_is_read_only_and_preserves_ambiguity() {
        let all: Vec<_> = entries().collect();
        assert_eq!(all.len(), 358);
        for term in ["кура", "КУРУ", "курица", "курьер", "курьерчик"] {
            assert_eq!(lookup(term).len(), 1, "{term}");
        }
        assert_eq!(all.iter().map(|e| e.id).collect::<HashSet<_>>().len(), all.len());
        assert_eq!(lookup("БКБ")[0].explanation, "Black King Bar.");
        assert_eq!(lookup("четверка").len(), 1);
        assert_eq!(lookup("хекс").len(), 2);
        assert!(lookup("неизвестное слово").is_empty());
    }
}
