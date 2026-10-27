# Contributing

This is a personal learning project, but issues and pull requests are welcome.

## Workflow

1. Create a branch from `main`.
2. Make your change and add tests for it.
3. Run the checks below. CI runs the same ones and must pass before merging.
4. Open a pull request.

## Checks

```sh
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
```

## Conventions

- Format code with `rustfmt` using its default settings.
- Document every public item. The `missing_docs` lint enforces this.
- Do not use `unsafe` code. The `unsafe_code` lint forbids it.
- Put tests in the `tests/` directory, one file per component.
- Write commit summaries in the imperative mood, such as "Add BPE tokenizer", in 72 characters or fewer.
