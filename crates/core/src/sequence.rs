//! Preview only. Explicit delimiters or unique complete segmentation of combat intents.
//! Never produces a partial plan; stop/cancel are standalone, not steps.
use crate::command::{AddressMode, Command, Interpreter, ParseError, ADDRESS};
pub const MAX_STEPS: usize = 8;
const MAX_WORDS: usize = 48;

fn step(command: &Command) -> bool {
    matches!(command, Command::Cast { .. } | Command::Prepare { .. } | Command::NamedAbility { .. } | Command::AbilitySlot { .. } | Command::NamedItem { .. } | Command::UseItem { .. })
}

pub fn preview(parser: &Interpreter, text: &str) -> Result<Vec<Command>, ParseError> {
    if let Ok(single) = parser.parse_final(text) { return Ok(vec![single]); }
    if text.len() > 1024 { return Err(ParseError::TooLong); }
    let normalized = text.to_lowercase().replace([',', '.', '!', '?', ':'], " ");
    let mut words: Vec<_> = normalized.split_whitespace().collect();
    if words.first() == Some(&ADDRESS) { words.remove(0); }
    else if parser.address == AddressMode::Required { return Err(ParseError::MissingAddress); }
    if words.is_empty() || words.len() > MAX_WORDS { return Err(ParseError::TooLong); }
    if words.iter().any(|w| matches!(*w, "не" | "нельзя" | "или" | "[unk]" | "отмена" | "стоп")) {
        return Err(ParseError::UnknownCommand);
    }
    let local = Interpreter { address: AddressMode::Optional, grid_size: parser.grid_size, expanded_model: parser.expanded_model, selected_hero: parser.selected_hero, phase: parser.phase };
    // Explicit separators are mandatory boundaries, including repeated/empty segments.
    if words.iter().any(|w| matches!(*w, "потом" | "затем")) {
        let mut commands = Vec::new();
        for part in words.split(|w| matches!(*w, "потом" | "затем")) {
            let command = local.parse_final(&part.join(" "))?;
            if !step(&command) || commands.len() == MAX_STEPS { return Err(ParseError::UnknownCommand); }
            commands.push(command);
        }
        return Ok(commands);
    }
    // Count complete paths (saturated at two), retaining a witness only for unique segmentation.
    let mut dp: Vec<(u8, Vec<Command>)> = vec![(0, Vec::new()); words.len()+1];
    dp[0].0 = 1;
    for end in 1..=words.len() {
        for start in 0..end {
            if dp[start].0 == 0 { continue; }
            let Ok(command) = local.parse_final(&words[start..end].join(" ")) else { continue; };
            if !step(&command) { continue; }
            let count = dp[start].0;
            if dp[end].0 == 0 {
                let mut witness = dp[start].1.clone();
                witness.push(command);
                dp[end].1 = witness;
            }
            dp[end].0 = (dp[end].0 + count).min(2);
        }
    }
    let (count, plan) = dp.pop().unwrap();
    if count > 1 { return Err(ParseError::AmbiguousSequence); }
    if count != 1 || !(2..=MAX_STEPS).contains(&plan.len()) { return Err(ParseError::UnknownCommand); }
    Ok(plan)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_sequences_only() {
        let mut p = Interpreter { address: AddressMode::Required, ..Interpreter::default() };
        assert!(p.select_hero("invoker"));
        let plan = preview(&p, "ада подготовь метеор потом санстрайк шесть два потом айс волл").unwrap();
        assert_eq!(plan.len(), 3);
        assert!(matches!(plan[0], Command::Prepare { .. }));
        assert!(matches!(plan[1], Command::Cast { .. }));
        assert_eq!(preview(&p, "ада метеор санстрайк инвиз").unwrap().len(), 3);
        for text in ["метеор санстрайк", "ада метеор потом", "ада метеор потом не кастуй", "ада метеор потом стоп", "ада метеор или санстрайк", "ада метеор потом непонятно", "ада метеор потом потом инвиз"] { assert!(preview(&p, text).is_err(), "{text}"); }
        assert!(p.parse_final("ада метеор санстрайк инвиз").is_err());
    }
}
