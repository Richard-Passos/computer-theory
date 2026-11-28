use crate::word::Word;

pub const MAX_SIZE: usize = 50;

pub trait WordGenerator {
    fn generate(&self) -> Result<Word, GenerationError>;
}

pub enum GenerationError {
    InvalidTerminal(char),
    InvalidNonterminal(char),
}
