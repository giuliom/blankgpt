//! The standard tokenizer for the project.
//!

/// The index of a token in a tokenizer's vocabulary.
pub type TokenId = usize;

/// A tokenizer that maps every distinct character of a text to one token.
///
/// Token ids are assigned in ascending character order, so the same text
/// always produces the same vocabulary.
#[derive(Debug, Clone)]
pub struct CharTokenizer {
    // TODO
}

impl CharTokenizer {
    // TODO
}
