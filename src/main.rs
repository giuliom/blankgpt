//! Command-line entry point for blankgpt.

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let text =
        "Never gonna give you up, never gonna let you down, never gonna run around and desert you";
    let mut tokenizer = blankgpt::tokenizer::BpeTokenizer::new();
    tokenizer.train_bpe(text);
    let encoded = tokenizer.encode(text);
    let decoded_tokens = tokenizer.decode_tokens(&encoded);
    let decoded = tokenizer.decode(&encoded);
    println!("Encoded: {:?}", encoded);
    println!("Decoded tokens: {:?}", decoded_tokens);
    println!("Decoded: {}", decoded);
    Ok(())
}
