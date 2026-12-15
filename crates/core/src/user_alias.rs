//! Bounded user-defined aliases for text preview. Never alter native bindings or model files.
use crate::{catalog::SPELLS, command::{Command, Interpreter, ParseError, PREPARE_PREFIXES}, hero_alias, intent, vocabulary::Vocabulary};
use std::{collections::BTreeSet, io::{self, Read}};

const MAX_BYTES: u64 = 128 * 1024;
const MAX_ROWS: usize = 512;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind { Ability, Item, Spell }

#[derive(Debug, Clone)]
struct Entry {
    kind: Kind,
    hero: Option<&'static str>,
    canonical: &'static str,
    phrase: String,
}

#[derive(Debug, Default)]
pub struct Profile { entries: Vec<Entry> }

fn invalid(line: usize, message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("alias line {line}: {message}"))
}

fn overlaps(a: &str, b: &str) -> bool {
    a == b || a.strip_prefix(b).is_some_and(|s| s.starts_with(' '))
        || b.strip_prefix(a).is_some_and(|s| s.starts_with(' '))
}

fn normalize(text: &str) -> String {
    text.to_lowercase().replace([',', '.', '!', '?', ':'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn valid_phrase(phrase: &str) -> bool {
    let reserved = ["ада", "не", "нет", "нельзя", "отмена", "стоп", "или", "потом", "затем", "и", "примени", "прожми", "нажми", "используй", "купи", "купить", "подготовь", "подготовить", "готовь", "готовить", "запиши", "записать", "фолиант", "ячейка", "взгляд", "взгляду", "один", "два", "три", "четыре", "пять", "шесть", "семь", "восемь", "девять", "десять", "одиннадцать", "двенадцать", "тринадцать", "четырнадцать", "пятнадцать", "шестнадцать", "семнадцать", "восемнадцать", "девятнадцать", "двадцать", "тридцать", "сорок", "пятьдесят", "шестьдесят", "семьдесят", "восемьдесят"];
    !phrase.is_empty() && phrase.len() <= 160 && phrase.split_whitespace().count() <= 6
        && phrase.chars().all(|c| c == ' ' || c.is_ascii_lowercase() || ('а'..='я').contains(&c) || c == 'ё')
        && !phrase.split_whitespace().any(|w| reserved.contains(&w))
}

impl Profile {
    /// TSV: kind, hero (or - for item), existing catalog ID, spoken phrase.
    /// All rows are validated before the profile is returned; no partial import.
    pub fn read(reader: impl Read) -> io::Result<Self> {
        let mut bytes = Vec::new();
        reader.take(MAX_BYTES + 1).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES { return Err(invalid(0, "profile too large")); }
        let text = std::str::from_utf8(&bytes).map_err(|_| invalid(0, "not UTF-8"))?;
        let mut profile = Self::default();
        for (index, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
            let n = index + 1;
            if line.trim().is_empty() || line.starts_with('#') { continue; }
            if profile.entries.len() >= MAX_ROWS { return Err(invalid(n, "too many entries")); }
            let f: Vec<_> = line.split('\t').collect();
            if f.len() != 4 { return Err(invalid(n, "expected four tab-separated columns")); }
            let phrase = normalize(f[3]);
            if !valid_phrase(&phrase) { return Err(invalid(n, "invalid or reserved phrase")); }
            let (kind, hero, canonical, builtins): (Kind, Option<&'static str>, &'static str, Vec<&'static str>) = match f[0] {
                "ability" => {
                    let hero = hero_alias::hero_id(f[1]).ok_or_else(|| invalid(n, "unknown hero"))?;
                    let aliases: Vec<_> = hero_alias::for_hero(hero).collect();
                    let canonical = aliases.iter().find(|a| a.ability == f[2]).map(|a| a.phrase)
                        .ok_or_else(|| invalid(n, "ability has no existing named preview intent for hero"))?;
                    (Kind::Ability, Some(hero), canonical, aliases.iter().map(|a| a.phrase).collect())
                }
                "item" if f[1] == "-" => {
                    let canonical = intent::item_names().find(|(id, _)| *id == f[2]).map(|(_, p)| p)
                        .ok_or_else(|| invalid(n, "item has no existing named preview intent"))?;
                    (Kind::Item, None, canonical, intent::item_names().map(|(_, p)| p).collect())
                }
                "spell" if hero_alias::hero_id(f[1]) == Some("npc_dota_hero_invoker") => {
                    let canonical = SPELLS.iter().find(|s| s.id == f[2]).and_then(|s| s.phrases(false).next())
                        .ok_or_else(|| invalid(n, "unknown Invoker spell"))?;
                    (Kind::Spell, Some("npc_dota_hero_invoker"), canonical, SPELLS.iter().flat_map(|s| s.intent_phrases(true)).collect())
                }
                _ => return Err(invalid(n, "unknown kind or invalid scope")),
            };
            if builtins.iter().any(|old| overlaps(old, &phrase)) || profile.entries.iter().any(|e| e.kind == kind && e.hero == hero && overlaps(&e.phrase, &phrase)) {
                return Err(invalid(n, "duplicate or prefix conflict"));
            }
            if kind == Kind::Spell {
                let mut parser = Interpreter::default();
                parser.select_hero("invoker");
                if crate::universal::FIXED.iter().any(|(p, _)| overlaps(p, &phrase)) || crate::universal::SLOT_WORDS.split_whitespace().any(|p| overlaps(p, &phrase)) || ["пикни", "пикнуть", "хочу", "блайндпик", "блайндпикни", "какие", "какой"].iter().any(|p| overlaps(p, &phrase)) || parser.parse_final(&phrase).is_ok() { return Err(invalid(n, "conflicts with built-in command")); }
            }
            profile.entries.push(Entry { kind, hero, canonical, phrase });
        }
        Ok(profile)
    }

    pub fn len(&self) -> usize { self.entries.len() }
    pub fn is_empty(&self) -> bool { self.entries.is_empty() }

    pub fn missing_words(&self, vocabulary: &Vocabulary) -> BTreeSet<String> {
        self.entries.iter().flat_map(|e| e.phrase.split_whitespace()).filter(|w| !vocabulary.contains(w)).map(str::to_owned).collect()
    }

    /// Offline seed only. Personal profiles must not be published.
    pub fn seed_lines(&self) -> BTreeSet<String> {
        let mut lines = BTreeSet::new();
        for e in &self.entries {
            let verbs: &[&str] = match e.kind { Kind::Ability => &["примени"], Kind::Item => &["купи", "прожми"], Kind::Spell => &["", "подготовь"] };
            lines.insert(e.phrase.clone());
            for verb in verbs {
                let body = format!("{verb} {}", e.phrase).trim().to_owned();
                lines.insert(format!("ада {body}"));
                lines.insert(body);
            }
        }
        lines
    }

    pub fn parse(&self, parser: &Interpreter, text: &str) -> Result<Command, ParseError> {
        let base = parser.parse_final(text);
        // Existing commands/errors concerning address or invalid input cannot be overridden.
        if !matches!(&base, Err(ParseError::UnknownCommand | ParseError::InvalidTarget)) { return base; }
        let normalized = normalize(text);
        let (address, body) = normalized.strip_prefix("ада ").map_or(("", normalized.as_str()), |b| ("ада ", b));
        if address.is_empty() && parser.address == crate::command::AddressMode::Required { return Err(ParseError::MissingAddress); }
        for e in &self.entries {
            if e.hero.is_some() && e.hero != parser.selected_hero { continue; }
            let prefixes: &[&str] = match e.kind {
                Kind::Ability => &["примени"],
                Kind::Item => &["купи", "купить", "прожми", "используй", "нажми"],
                Kind::Spell => PREPARE_PREFIXES,
            };
            let (verb, rest) = prefixes.iter().find_map(|p| body.strip_prefix(*p).and_then(|s| s.strip_prefix(' ')).map(|r| (*p, r)))
                .unwrap_or(("", body));
            if e.kind != Kind::Spell && verb.is_empty() { continue; }
            let Some(tail) = rest.strip_prefix(e.phrase.as_str()) else { continue; };
            if !tail.is_empty() && !tail.starts_with(' ') { continue; }
            let rewritten = format!("{address}{verb} {}{tail}", e.canonical);
            return parser.parse_final(rewritten.trim());
        }
        base
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::{AddressMode, Target};
    #[test]
    fn exact_user_aliases_preserve_scope_verbs_targets_and_prepare() {
        let profile = Profile::read("ability\tdrow_ranger\tdrow_ranger_glacier\tледышка\nitem\t-\tblink\tпрыгалка\nspell\tinvoker\tinvoker_sun_strike\tсолнцепек\n".as_bytes()).unwrap();
        assert_eq!(profile.len(), 3);
        let mut p = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        p.select_hero("drow_ranger");
        assert!(matches!(profile.parse(&p, "ада примени ледышка"), Ok(Command::NamedAbility { ability: "drow_ranger_glacier", .. })));
        assert!(profile.parse(&p, "примени ледышка").is_err());
        assert!(profile.parse(&p, "ада не примени ледышка").is_err());
        assert!(profile.parse(&p, "ада примени ледышка потом").is_err());
        p.select_hero("pudge");
        assert!(profile.parse(&p, "ада примени ледышка").is_err());
        assert_eq!(profile.parse(&p, "ада прожми прыгалка"), Ok(Command::NamedItem { item: "blink", target: Target::CurrentCursor }));
        p.select_hero("invoker");
        assert_eq!(profile.parse(&p, "ада подготовь солнцепек"), Ok(Command::Prepare { ability: "invoker_sun_strike" }));
        assert!(profile.parse(&p, "ада подготовь солнцепек шесть").is_err());
        p.clear_hero();
        assert!(profile.parse(&p, "ада солнцепек").is_err());
        let vocab = Vocabulary::read("прыгалка 1\n".as_bytes()).unwrap();
        assert!(profile.missing_words(&vocab).contains("ледышка"));
        assert!(!profile.missing_words(&vocab).contains("прыгалка"));
    }
    #[test]
    fn rejects_conflicts_and_unavailable_ids_atomically() {
        for data in [
            "ability\tdrow_ranger\tdrow_ranger_glacier\tглейсир",
            "ability\tdrow_ranger\tpudge_meat_hook\tледышка",
            "item\t-\tunknown\tпрыгалка",
            "item\t-\tblink\tне прыгай",
            "item\t-\tblink\tдагер",
            "item\t-\tblink\tпрыгалка\nitem\t-\tdagon\tпрыгалка дальняя",
            "spell\tinvoker\tinvoker_sun_strike\tстоп",
        ] { assert!(Profile::read(data.as_bytes()).is_err(), "{data}"); }
    }
}
