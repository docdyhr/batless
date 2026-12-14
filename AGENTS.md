# AGENTS.md

batless is a non-blocking `cat` alternative: plain text by default, plus `--mode=json` and
`--mode=index`. User docs: [README.md](README.md). Scope rationale:
[docs/PHILOSOPHY_AND_SCOPE.md](docs/PHILOSOPHY_AND_SCOPE.md).

## Commands

```bash
cargo build
cargo test                                                # full suite
cargo fmt -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo run -- src/main.rs                                  # smoke
```

## Hard boundaries

- Never page, prompt or wait for input, and never add syntax highlighting. `--mode` takes exactly
  `plain`, `json` and `index`.
- `--pattern`, `--list` and `--range` exist only to exit 1 with a pointer to grep, find or sed.
  Keep them that way (#57, closed as not planned).
- These features were removed for lack of use, so don't bring them back: AI profiles, token
  estimation, tree-sitter/AST parsing, streaming/chunking, content hashing, JSON schema
  validation and summary mode.
- Docs must match the CLI. When you document a command in the README, add a case to
  `tests/cli_documentation_tests.rs`.
