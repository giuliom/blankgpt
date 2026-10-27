//! Command-line entry point for blankgpt.

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let text = "hello, world!";
    println!("{}", text);
    Ok(())
}
