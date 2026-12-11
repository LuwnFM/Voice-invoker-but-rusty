use ada_core::command::{AddressMode, Interpreter};

const NEGATIVE: &str = include_str!("../../../datasets/ru-dota/noncommands.txt");

#[test]
fn jokes_questions_and_discussion_are_not_actions() {
    for mode in [AddressMode::Optional, AddressMode::Required] {
        let parser = Interpreter { address: mode, ..Interpreter::default() };
        for line in NEGATIVE.lines() {
            assert!(parser.parse_final(line).is_err(), "unexpected action: {line}");
        }
    }
}
