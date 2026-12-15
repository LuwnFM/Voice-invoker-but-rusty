#![forbid(unsafe_code)]

use ada_core::{command::{AddressMode, Interpreter}, vocabulary::Vocabulary};
use std::{fs::File, io::{self, BufRead}, path::PathBuf};

fn main() -> io::Result<()> {
    let mut args = std::env::args_os().skip(1);
    let mut parser = Interpreter::default();
    let mut sequences = false;
    let mut profile = ada_core::user_alias::Profile::default();
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--aliases") => {
                let path = args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected alias TSV path"))?;
                profile = ada_core::user_alias::Profile::read(File::open(path)?)?;
            }
            Some("--check-pronunciation-phones") => {
                let path = args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected base phone symbol table path"))?;
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                let inventory = std::fs::read_to_string(path)?;
                let unknown = ada_core::adaptation::unknown_candidate_phones(&inventory);
                println!("Unknown candidate phone symbols: {}", unknown.len());
                for phone in &unknown { println!("{phone}"); }
                if !unknown.is_empty() { return Err(io::Error::new(io::ErrorKind::InvalidData, "phonetic candidates need review")); }
                return Ok(());
            }
            Some("--check-user-aliases") => {
                let graph = args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected graph path"))?;
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                let vocab = Vocabulary::read_graph(File::open(graph)?)?;
                let missing = profile.missing_words(&vocab);
                println!("USER_ALIASES rows={} missing_words={}", profile.len(), missing.len());
                for word in missing { println!("OOV {word}"); }
                return Ok(());
            }
            Some("--check-words" | "--check-graph") => {
                let path = PathBuf::from(args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected word table or graph path"))?);
                if args.next().is_some() {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument"));
                }
                let file = File::open(path)?;
                let words = if arg == "--check-graph" { Vocabulary::read_graph(file)? } else { Vocabulary::read(file)? };
                let missing = words.missing_required();
                println!("Vocabulary: {} entries; wake word Ada: {}", words.len(), words.contains("ада"));
                println!("Missing required words: {}", missing.len());
                for word in &missing {
                    println!("{word}");
                }
                return Ok(());
            }
            Some("--audit-hero-graph") => {
                let path = args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected graph path"))?;
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                let words = Vocabulary::read_graph(File::open(path)?)?;
                let mut total = 0;
                let mut supported = 0;
                let mut missing_words = std::collections::BTreeSet::new();
                println!("HERO\tALIASES\tSUPPORTED");
                for hero in ada_core::game_catalog::heroes() {
                    let phrases: Vec<_> = if hero.internal == "npc_dota_hero_invoker" {
                        ada_core::catalog::SPELLS.iter().flat_map(|spell| spell.phrases(true)).collect()
                    } else {
                        ada_core::hero_alias::entries().filter(|a| a.hero == hero.internal).map(|a| a.phrase).collect()
                    };
                    let mut count = 0;
                    for phrase in &phrases {
                        let missing: Vec<_> = phrase.split_whitespace().filter(|w| !words.contains(w)).collect();
                        if missing.is_empty() { count += 1; }
                        else {
                            missing_words.extend(missing.iter().copied());
                            println!("OOV\t{}\t{}\t{}", hero.internal, phrase, missing.join(", "));
                        }
                    }
                    total += phrases.len();
                    supported += count;
                    println!("HERO\t{}\t{}\t{}", hero.internal, phrases.len(), count);
                }
                println!("AUDIT total={total} supported={supported} missing={} unique_oov={}", total-supported, missing_words.len());
                println!("OOV_WORDS {}", missing_words.into_iter().collect::<Vec<_>>().join(", "));
                return Ok(());
            }
            Some("--prepare-v3") => {
                let graph = args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected graph path"))?;
                let output = PathBuf::from(args.next().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected new directory"))?);
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                let words = Vocabulary::read_graph(File::open(graph)?)?;
                let seed = ada_core::adaptation::build_with_profile(&words, &profile);
                // Never overwrite an existing compilation or model directory.
                std::fs::create_dir(&output)?;
                let text = seed.text.iter().cloned().collect::<Vec<_>>().join("\n");
                let missing = seed.missing.keys().cloned().collect::<Vec<_>>().join("\n");
                let report = seed.missing.iter().map(|(word, count)| format!("{word}\t{count}\n")).collect::<String>();
                std::fs::write(output.join("extra.txt"), format!("{text}\n"))?;
                std::fs::write(output.join("oov.txt"), format!("{missing}\n"))?;
                std::fs::write(output.join("oov-frequency.tsv"), format!("word\tseed_lines\n{report}"))?;
                std::fs::write(output.join("legacy-reviewed.dic"), ada_core::adaptation::V2_PRONUNCIATIONS)?;
                let ru = ada_core::adaptation::without_latin(&seed, &words);
                let ru_text = ru.text.iter().cloned().collect::<Vec<_>>().join("\n");
                let ru_missing = ru.missing.keys().cloned().collect::<Vec<_>>().join("\n");
                let ru_report = ru.missing.iter().map(|(word, count)| format!("{word}\t{count}\n")).collect::<String>();
                std::fs::write(output.join("extra-ru.txt"), format!("{ru_text}\n"))?;
                std::fs::write(output.join("oov-ru.txt"), format!("{ru_missing}\n"))?;
                std::fs::write(output.join("oov-ru-frequency.tsv"), format!("word\tseed_lines\n{ru_report}"))?;
                std::fs::write(output.join("pronunciation-candidates-ru.dic"), ada_core::adaptation::RU_PHONE_CANDIDATES)?;
                println!("V3_SEED lines={} missing_words={}", seed.text.len(), seed.missing.len());
                println!("V3_SEED_RU lines={} missing_words={}", ru.text.len(), ru.missing.len());
                return Ok(());
            }
            Some("--export-hotwords") => {
                let hero = args.next().and_then(|v| v.into_string().ok()).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected hero ID"))?;
                if !parser.select_hero(&hero) {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown hero"));
                }
                parser.address = match args.next().as_deref().and_then(|v| v.to_str()) {
                    None => AddressMode::Required,
                    Some("--ptt") => AddressMode::Optional,
                    _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")),
                };
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                for line in ada_core::grammar::hotwords(&parser) { println!("{line}"); }
                return Ok(());
            }
            Some("--export-aliases" | "--export-expanded-aliases") => {
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                for spell in ada_core::catalog::SPELLS {
                    for phrase in spell.phrases(true) { println!("invoker\t{}\t{phrase}", spell.id); }
                }
                let aliases: Box<dyn Iterator<Item = ada_core::hero_alias::Alias>> = if arg == "--export-expanded-aliases" {
                    Box::new(ada_core::hero_alias::runtime_entries())
                } else {
                    Box::new(ada_core::hero_alias::entries())
                };
                for alias in aliases {
                    println!("{}\t{}\t{}", alias.hero, alias.ability, alias.phrase);
                }
                return Ok(());
            }
            Some("--meaning") => {
                let term = args.next().and_then(|v| v.into_string().ok())
                    .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected term"))?;
                if args.next().is_some() {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "quote multiword terms"));
                }
                let results = ada_core::knowledge::lookup(&term);
                if results.is_empty() {
                    println!("No definition found.");
                }
                for entry in results {
                    println!("{} [{}]: {}", entry.term, entry.category, entry.explanation);
                }
                return Ok(());
            }
            Some("--catalog") => {
                if args.next().is_some() {
                    return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument"));
                }
                for hero in ada_core::game_catalog::heroes() {
                    println!("{}: {}", hero.internal, hero.name);
                    for (id, name) in ada_core::game_catalog::hero_abilities(hero.internal) {
                        println!("  {id}: {name}");
                    }
                }
                return Ok(());
            }
            Some("--universal") => parser.clear_hero(),
            Some("--hero") => {
                let hero = args.next().and_then(|v| v.into_string().ok()).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "expected hero ID"))?;
                if !parser.select_hero(&hero) { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown hero ID")); }
            }
            Some("--required-address") => parser.address = AddressMode::Required,
            Some("--draft-preview") => parser.phase = ada_core::intent::Phase::Draft,
            Some("--sequence-preview") => sequences = true,
            Some("--export-intent-seed") => {
                if args.next().is_some() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "unexpected argument")); }
                for phrase in ada_core::intent::seed() { println!("{phrase}"); }
                return Ok(());
            }
            Some("--grid") => {
                let size = args.next().and_then(|v| v.into_string().ok()).and_then(|v| v.parse::<u8>().ok());
                parser.grid_size = size.filter(|n| [3, 5, 7, 9].contains(n)).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "grid must be 3, 5, 7 or 9"))?;
            }
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, "unknown argument")),
        }
    }
    if sequences && !profile.is_empty() { return Err(io::Error::new(io::ErrorKind::InvalidInput, "custom aliases do not support sequence preview yet")); }
    println!("Ada — text preview only. No microphone or game input.");
    for line in io::stdin().lock().lines() {
        let line = line?;
        if sequences { println!("{:?}", ada_core::sequence::preview(&parser, &line)); }
        else { println!("{:?}", profile.parse(&parser, &line)); }
    }
    Ok(())
}
