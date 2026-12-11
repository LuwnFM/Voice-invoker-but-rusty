//! Read-only inspection of a Vosk/Kaldi words.txt symbol table.
use crate::{catalog::SPELLS, command::{ADDRESS, PREPARE_PREFIXES}};
use std::{collections::BTreeSet, io::{self, Read}};

const MAX_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug)]
pub struct Vocabulary {
    words: BTreeSet<String>,
}

impl Vocabulary {
    pub fn read(reader: impl Read) -> io::Result<Self> {
        let mut bytes = Vec::new();
        reader.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "word table too large"));
        }
        let text = std::str::from_utf8(&bytes).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let mut words = BTreeSet::new();
        for line in text.trim_start_matches('\u{feff}').lines() {
            if line.trim().is_empty() {
                continue;
            }
            let mut fields = line.split_whitespace();
            let word = fields.next().unwrap();
            let valid = fields.next().is_some_and(|id| id.parse::<u32>().is_ok()) && fields.next().is_none();
            if !valid {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid word table row"));
            }
            words.insert(word.to_string());
        }
        if words.is_empty() {
            return Err(io::Error::new(io::ErrorKind::InvalidData, "empty word table"));
        }
        Ok(Self { words })
    }

    pub fn contains(&self, word: &str) -> bool {
        self.words.contains(word)
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Check every current Invoker phrase, preparation prefix and grid/wake token.
    /// This checks exact lexicon membership, not acoustic accuracy.
    pub fn missing_required(&self) -> BTreeSet<String> {
        const UNIVERSAL: &str = "отмена стоп выбери героя камера на меня сетка иди взгляд по взгляду ячейка один два три четыре пять шесть семь восемь девять десять одиннадцать двенадцать тринадцать четырнадцать пятнадцать шестнадцать семнадцать восемнадцать девятнадцать двадцать тридцать сорок пятьдесят шестьдесят семьдесят восемьдесят";
        SPELLS.iter().flat_map(|spell| spell.phrases(true))
            .chain(PREPARE_PREFIXES.iter().copied())
            .chain([ADDRESS, UNIVERSAL])
            .flat_map(str::split_whitespace)
            .filter(|word| !self.contains(word))
            .map(str::to_string)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_membership_and_missing_commands() {
        let words = Vocabulary::read("ада 1\nметеор 2\nшесть 3\nдва 4\n".as_bytes()).unwrap();
        assert_eq!(words.len(), 4);
        assert!(words.contains("ада"));
        assert!(!words.contains("надо"));
        let missing = words.missing_required();
        assert!(!missing.contains("ада"));
        assert!(missing.contains("подготовь"));
        assert!(missing.contains("ячейка"));
        assert!(!missing.contains("метеор"));
        assert!(Vocabulary::read("bad row\n".as_bytes()).is_err());
        assert!(Vocabulary::read("".as_bytes()).is_err());
    }
}
