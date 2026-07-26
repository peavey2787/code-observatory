# Fuzzing

```bash
cargo install cargo-fuzz
cargo fuzz --manifest-path qa/fuzz/Cargo.toml run parse-source
```

The target feeds arbitrary source text through every built-in Tree-sitter query pack. It must never panic regardless of malformed or partial input.
