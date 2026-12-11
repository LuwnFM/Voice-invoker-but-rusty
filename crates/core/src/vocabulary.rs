//! Read-only inspection of a Vosk/Kaldi words.txt symbol table.
use crate::{catalog::SPELLS, command::{ADDRESS, PREPARE_PREFIXES}};
use std::{collections::BTreeSet, io::{self, Read}};

const MAX_BYTES: u64 = 32 * 1024 * 1024;
const MAX_GRAPH_BYTES: u64 = 64 * 1024 * 1024;
const SYMBOL_MAGIC: [u8; 4] = [0x74, 0xfb, 0xb2, 0x7e];

fn invalid_graph() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid or truncated OpenFst word symbol table")
}

fn take_bytes<'a>(input: &mut &'a [u8], length: usize) -> io::Result<&'a [u8]> {
    let (head, tail) = input.split_at_checked(length).ok_or_else(invalid_graph)?;
    *input = tail;
    Ok(head)
}

fn read_string<'a>(input: &mut &'a [u8]) -> io::Result<&'a str> {
    let length = i32::from_le_bytes(take_bytes(input, 4)?.try_into().unwrap());
    if !(1..=4096).contains(&length) {
        return Err(invalid_graph());
    }
    std::str::from_utf8(take_bytes(input, length as usize)?).map_err(|_| invalid_graph())
}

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

    /// OpenFst symbol table embedded in the legacy V2 Gr.fst graph.
    /// Strictly bounds bytes, counts and string lengths; never evaluates model code.
    pub fn read_graph(reader: impl Read) -> io::Result<Self> {
        let mut bytes = Vec::new();
        reader.take(MAX_GRAPH_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_GRAPH_BYTES {
            return Err(invalid_graph());
        }
        let start = bytes.windows(SYMBOL_MAGIC.len()).position(|w| w == SYMBOL_MAGIC)
            .ok_or_else(invalid_graph)?;
        let mut input = &bytes[start + SYMBOL_MAGIC.len()..];
        if !read_string(&mut input)?.ends_with("words.txt") {
            return Err(invalid_graph());
        }
        // OpenFst: available key (i64), number of symbol entries (i64).
        take_bytes(&mut input, 8)?;
        let count = i64::from_le_bytes(take_bytes(&mut input, 8)?.try_into().unwrap());
        if !(1..=1_000_000).contains(&count) || count as usize > input.len() / 13 {
            return Err(invalid_graph());
        }
        let mut words = BTreeSet::new();
        for _ in 0..count {
            let word = read_string(&mut input)?;
            take_bytes(&mut input, 8)?;
            if word.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || ('а'..='я').contains(&c) || ('А'..='Я').contains(&c) || c == 'ё' || c == 'Ё') {
                words.insert(word.to_lowercase());
            }
        }
        if words.is_empty() {
            return Err(invalid_graph());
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
            .chain([ADDRESS, UNIVERSAL, crate::universal::SLOT_WORDS])
            .chain(crate::universal::FIXED.iter().map(|(phrase, _)| *phrase))
            .flat_map(str::split_whitespace)
            .filter(|word| !self.contains(word))
            .map(str::to_string)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn graph_fixture() -> Vec<u8> {
        fn string(bytes: &mut Vec<u8>, value: &str) {
            bytes.extend_from_slice(&(value.len() as i32).to_le_bytes());
            bytes.extend_from_slice(value.as_bytes());
        }
        let mut graph = b"FST header".to_vec();
        graph.extend_from_slice(&SYMBOL_MAGIC);
        string(&mut graph, "graph/words.txt");
        graph.extend_from_slice(&3_i64.to_le_bytes());
        graph.extend_from_slice(&3_i64.to_le_bytes());
        for (i, word) in ["<eps>", "ада", "метеор"].iter().enumerate() {
            string(&mut graph, word);
            graph.extend_from_slice(&(i as i64).to_le_bytes());
        }
        graph
    }

    #[test]
    fn embedded_graph_symbols_and_truncation() {
        let graph = graph_fixture();
        let vocab = Vocabulary::read_graph(graph.as_slice()).unwrap();
        assert_eq!(vocab.len(), 2);
        assert!(vocab.contains("ада"));
        assert!(!vocab.contains("<eps>"));
        assert!(Vocabulary::read_graph(&graph[..graph.len() - 1]).is_err());
        assert!(Vocabulary::read_graph("bad graph".as_bytes()).is_err());
    }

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
