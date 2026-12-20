# blankgpt

[![CI](https://github.com/giuliom/blankgpt/actions/workflows/ci.yml/badge.svg)](https://github.com/giuliom/blankgpt/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![MSRV](https://img.shields.io/badge/MSRV-1.99.1-orange.svg)](Cargo.toml)

A learning experiment LLM: a large language model built from scratch in Rust, one component at a time.

## AI use disclosure
At this stage AI tools are only used to generate documentation and the occasional bug fixing.
The code is written manually.

## Status

Early stage. The build, test and CI tooling is in place, and the character-level tokenizer is being written.

## Roadmap

- [ ] Character-level tokenizer (in progress)
- [ ] Tensors and matrix operations
- [ ] Automatic differentiation (backpropagation)
- [ ] Bigram language model
- [ ] Self-attention
- [ ] Transformer block: multi-head attention, feed-forward layer, layer normalization, residual connections
- [ ] Training loop: cross-entropy loss and the AdamW optimizer
- [ ] Text generation by sampling
- [ ] Byte-pair encoding (BPE) tokenizer

## Getting started

You need Rust 1.99.1 or newer, installed with [rustup](https://rustup.rs).

```sh
git clone https://github.com/giuliom/blankgpt.git
cd blankgpt
cargo run
```

`cargo run` builds the project and runs `src/main.rs`.

Run the tests with:

```sh
cargo test
```

## Development

CI runs these checks on every push to `main` and on every pull request. Run them locally before pushing:

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --document-private-items
```

CI also runs the tests on Linux, macOS and Windows, and checks that the project builds with the minimum supported Rust version (MSRV), 1.99.1.

### VS Code

The settings in `.vscode/` need two extensions:

- [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer), for code completion, formatting, Clippy warnings and the build tasks.
- [CodeLLDB](https://marketplace.visualstudio.com/items?itemName=vadimcn.vscode-lldb), for debugging.

The **Run and Debug** panel offers:

- **Debug blankgpt**: builds and debugs `src/main.rs`.
- **Debug tokenizer**: builds and debugs the tests in `tests/tokenizer.rs`.

Press <kbd>Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>B</kbd> (<kbd>Cmd</kbd>+<kbd>Shift</kbd>+<kbd>B</kbd> on macOS) to build. Rust files are formatted on save, and rust-analyzer shows Clippy warnings as you type.

## Project structure

```text
.
├── .github/
│   └── workflows/ci.yml          # CI: format, lint, test, docs and MSRV checks
├── .vscode/                      # debug configurations, tasks and settings
├── src/
│   ├── lib.rs                    # library root: declares the modules
│   ├── main.rs                   # command-line entry point
│   └── tokenizer.rs              # character-level tokenizer
├── tests/
│   └── tokenizer.rs              # integration tests for the tokenizer
├── Cargo.toml
├── CONTRIBUTING.md
└── LICENSE
```

## License

Licensed under the [MIT License](LICENSE).
