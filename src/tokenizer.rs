//! The standard tokenizer for the project.
//!

use std::collections::HashMap;

/// The index of a token in a tokenizer's vocabulary.
pub type TokenId = usize;

/// A byte-pair encoding (BPE) tokenizer that works on characters.
#[derive(Debug, Clone)]
pub struct BpeTokenizer {
    vocab_size: usize,
    vocab: Vec<String>,
    token_id_map: std::collections::HashMap<String, TokenId>,
    /// The merges learned in training, in order: a pair and the id replacing it.
    merges: Vec<((TokenId, TokenId), TokenId)>,
}

impl BpeTokenizer {
    // TODO
    // - Consider pre toxenization
    /// Creates an empty tokenizer with no trained vocabulary.
    pub fn new() -> Self {
        Self {
            vocab_size: 2048,
            vocab: Vec::new(),
            token_id_map: std::collections::HashMap::new(),
            merges: Vec::new(),
        }
    }

    /// Trains the vocabulary.
    /// Starts from the distinct characters, then keeps merging the most
    /// frequent pair of adjacent tokens until the vocabulary is full or no pair
    /// occurs more than once.
    pub fn train_bpe(&mut self, text: &str) {
        self.vocab.clear();
        self.token_id_map.clear();
        self.merges.clear();

        // Start from single characters, so that any training text can be encoded.
        let mut ids: Vec<TokenId> = Vec::new();
        for c in text.chars() {
            let id = self.add_token(c.to_string());
            ids.push(id);
        }

        while self.vocab.len() < self.vocab_size {
            // Count how often each pair of adjacent tokens occurs.
            let mut counts: HashMap<(TokenId, TokenId), usize> = HashMap::new();
            for i in 1..ids.len() {
                let pair = (ids[i - 1], ids[i]);
                // Same as `counts[pair] += 1` in C++.
                *counts.entry(pair).or_insert(0) += 1;
            }

            // Find the most frequent pair. On a tie, take the smallest pair,
            // because a HashMap has no fixed order.
            let mut best_pair = (0, 0);
            let mut best_count = 0;
            for (pair, count) in counts {
                if count > best_count || (count == best_count && pair < best_pair) {
                    best_pair = pair;
                    best_count = count;
                }
            }
            if best_count < 2 {
                break;
            }

            // Add the pair to the vocabulary, then rewrite the text with it.
            let left = &self.vocab[best_pair.0];
            let right = &self.vocab[best_pair.1];
            let token = format!("{left}{right}");
            let id = self.add_token(token);
            self.merges.push((best_pair, id));
            ids = merge_pair(&ids, best_pair, id);
        }
    }

    /// Returns the id of `token`, adding it to the vocabulary if it is new.
    fn add_token(&mut self, token: String) -> TokenId {
        if self.token_id_map.contains_key(&token) {
            return self.token_id_map[&token];
        }
        let id = self.vocab.len();
        self.vocab.push(token.clone());
        self.token_id_map.insert(token, id);
        id
    }

    /// Converts `text` into token ids by replaying the merges learned in
    /// training, in the same order.
    pub fn encode(&self, text: &str) -> Vec<TokenId> {
        let mut ids: Vec<TokenId> = Vec::new();
        for c in text.chars() {
            let token = c.to_string();
            if !self.token_id_map.contains_key(&token) {
                panic!("character {c:?} is not in the vocabulary");
            }
            ids.push(self.token_id_map[&token]);
        }

        for (pair, id) in &self.merges {
            ids = merge_pair(&ids, *pair, *id);
        }
        ids
    }

    /// Converts token ids back into the text they stand for.
    pub fn decode(&self, tokens: &[TokenId]) -> String {
        let mut text = String::new();
        for id in tokens {
            text.push_str(&self.vocab[*id]);
        }
        text
    }

    /// Returns the text of each token separately, to show where the splits are.
    pub fn decode_tokens(&self, tokens: &[TokenId]) -> Vec<String> {
        let mut pieces: Vec<String> = Vec::new();
        for id in tokens {
            pieces.push(self.vocab[*id].clone());
        }
        pieces
    }
}

impl Default for BpeTokenizer {
    fn default() -> Self {
        Self::new()
    }
}

/// Replaces every occurrence of `pair` in `ids` with `merged`, left to right.
fn merge_pair(ids: &[TokenId], pair: (TokenId, TokenId), merged: TokenId) -> Vec<TokenId> {
    let mut result = Vec::with_capacity(ids.len());
    let mut i = 0;
    while i < ids.len() {
        if i + 1 < ids.len() && (ids[i], ids[i + 1]) == pair {
            result.push(merged);
            i += 2;
        } else {
            result.push(ids[i]);
            i += 1;
        }
    }
    result
}
