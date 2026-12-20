//! Integration tests for the character-level tokenizer.

#[test]
fn test_round_trip() {
    let mut tokenizer = blankgpt::tokenizer::BpeTokenizer::new();
    let text = "hello world!";
    tokenizer.train_bpe(text);
    let tokens = tokenizer.encode(text);
    let decoded = tokenizer.decode(&tokens);
    assert_eq!(text, decoded);
}
