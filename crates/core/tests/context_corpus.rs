use ada_core::command::{AddressMode, Interpreter};

const NEGATIVE: &str = include_str!("../../../datasets/ru-dota/noncommands.txt");

#[test]
fn jokes_questions_and_discussion_are_not_actions() {
    for mode in [AddressMode::Optional, AddressMode::Required] {
        let mut parser = Interpreter { address: mode, ..Interpreter::default() };
        for hero in [None, Some("invoker"), Some("pudge"), Some("queenofpain"), Some("lion")] {
            parser.clear_hero();
            if let Some(id) = hero { assert!(parser.select_hero(id)); }
            for line in NEGATIVE.lines() {
                assert!(parser.parse_final(line).is_err(), "unexpected action for {hero:?}: {line}");
            }
        }
    }
}
