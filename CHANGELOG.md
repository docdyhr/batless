# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Removed

- Removed unused internal code (dead-code sweep): `TEST_FILE_MEDIUM` in `scripts/test_pager_compatibility.sh` and the unused `defaultdict` import in `scripts/batless-stats`. No behaviour changes.

### Documentation

- **Agent instructions trimmed to `AGENTS.md`**: the 313-line `CLAUDE.md` restated the README's CLI reference. `AGENTS.md` (27 lines) now holds the build, test and lint commands and the scope boundaries, and `CLAUDE.md` is the single line `@AGENTS.md`. Facts that only `CLAUDE.md` had, each checked against the binary, moved to the README: `-n`/`-b` work without `--plain`, `syntax_errors` is always empty, the truncation marker text, the per-language `visibility` values and directory-walk skips.

## [0.7.4] - 2026-12-08

### Added

- **Vendored agent skills**: `.claude/skills/` carries 4 skills from github/awesome-copilot at commit `cb64ad1` (`dependabot`, `docs-sync-audit`, `github-actions-hardening`, `test-gap-audit`), byte-identical to upstream with its MIT license, for Claude Code and GitHub Copilot. Repo rules take precedence over them (no PR merges or auto-merge, no installs, report-only audits).

### Security

- **`serde_json` 1.0.154 → 1.0.157 in `Cargo.lock`** to clear [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649.html) (deserializing `RawValue` from a map skips JSON validation), [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650.html) (parsing a `Value` from untrusted input can overflow the stack) and [RUSTSEC-2026-0659](https://rustsec.org/advisories/RUSTSEC-2026-0659.html) (a `bool` map key can produce a non-UTF-8 error message). All three were published on 2026-12-06 and are fixed in 1.0.157. `serde_json` ships in the binary: batless uses it to load the JSON config file and to compact its own JSON output for NDJSON. They failed the required `Security Audit` check, first seen on #253.
- **`rustix` 1.1.4 → 1.1.6 in `Cargo.lock`** for [RUSTSEC-2026-0486](https://rustsec.org/advisories/RUSTSEC-2026-0486.html) (xattr functions mark unwritten bytes as initialized when given a zero-length buffer). It's informational ("unsound") and test-only: `rustix` comes in only through the `tempfile` dev-dependency.
- **`anyhow` 1.0.102 → 1.0.104 in `Cargo.lock`** to clear [RUSTSEC-2026-0190](https://rustsec.org/advisories/RUSTSEC-2026-0190.html) (unsoundness in `Error::downcast_mut`, fixed in 1.0.103). It doesn't affect batless: `anyhow` comes in only through the `wit-bindgen` wasm toolchain and isn't compiled into any build (`cargo tree -i anyhow --target all` is empty). The update stops `cargo audit` and OSV scanners from flagging the lockfile. The advisory has no GHSA alias, so Dependabot never raised an alert for it.

## [0.7.3] - 2026-10-09

No changes to the binary, library, or CLI. This release exists to verify the release-notes fix below in a real release.

### CI/CD

- **GitHub release notes now contain the full CHANGELOG section**: the shared `rust-release.yml` workflow extracted the section with an awk range whose end pattern also matched the start line, so every release from v0.3.2 through v0.7.2 had only the `## [X.Y.Z] - date` heading as its notes. Fixed in docdyhr/.github#22, which adds regression tests that run on the release runner. All 9 shared-workflow pins move to `98e09a1`. The notes for v0.3.2 through v0.7.2 were backfilled from this file.

## [0.7.2] - 2026-10-09

### Changed

- **Release binaries are now fully stripped**: `Cargo.toml` sets `[profile.release] strip = true`. Cargo's default release profile only strips debuginfo, so the v0.7.1 artifacts still carried their symbol table (about 3,600 symbols). The macOS arm64 binary was 1,996,112 bytes, against 1,609,840 bytes (1.53 MiB) stripped. This also applies to `cargo install batless`. To profile with symbols (e.g. `cargo flamegraph`), override with `CARGO_PROFILE_RELEASE_STRIP=false CARGO_PROFILE_RELEASE_DEBUG=true`.
- **The published crate only contains what's needed to build and test it**: `Cargo.toml` replaces its `exclude` denylist with an `include` allowlist (`src/`, `tests/`, `benches/`, `build.rs`, `README.md`, `LICENSE`, `CHANGELOG.md`). The v0.7.1 crate shipped 108 files (180,617 bytes), including `scripts/`, `docs/`, `reports/`, `CLAUDE.md`, lint reports, and `.secrets.baseline`. The new package has 33 files (about 76 KB). All 202 tests pass when run from the unpacked crate.

### Fixed

- **`test_version_json_command` failed when run from the published crate**: it required `git_hash` to be something other than `"unknown"`, but `build.rs` can only read the hash inside a git checkout, so builds from the crate tarball (distro packagers, crater) correctly report `"unknown"`. Reproduced against the published v0.7.1 crate. The test now checks that `git_hash` matches what `build.rs` saw, which is stricter inside the repo (exact hash) and correct outside it.

### Removed

- **Obsolete release scripts**: `scripts/diagnose-release.sh` checked for `release.yml` and `ci.yml` workflows that don't exist, so it always reported failure. Its other modes were hazardous: `fix` ran an unscoped `cargo update` plus `cargo clippy --fix --allow-dirty`, and `test-release` deleted and re-pushed a `v0.1.2-test` tag to origin, which matches the release pipeline's `v*` tag trigger. `scripts/publish-crates-io.sh` was a token-based first-time publish, replaced by OIDC trusted publishing. Neither was referenced anywhere. The release flow is documented in `docs/PUBLISHING.md`.

### Documentation

- **Fixed the Homebrew install instructions**: the README said `brew tap docdyhr/batless`, which points to a `docdyhr/homebrew-batless` repository that doesn't exist, so the command failed. The release pipeline publishes the formula to `docdyhr/homebrew-tap`; the README now says `brew install docdyhr/tap/batless`.
- **Rewrote `docs/PUBLISHING.md` to match the real release pipeline**: it described a token-based `cargo login` publish, pushing tags by hand, and a `manual-release.yml` workflow that doesn't exist. It now covers the `release X.Y.Z` PR → auto-tag → dispatch-against-the-tag flow, OIDC trusted publishing, post-release verification, and re-running a single channel.
- **Replaced `RELEASE.md` with a short pointer**: it advertised .deb, .rpm, AUR, Chocolatey, Scoop, and winget packages that were never built, with placeholder `username/batless` URLs. It now lists the three real channels (crates.io, GitHub Releases, Homebrew) and links to `docs/PUBLISHING.md`.
- **Removed `homebrew-tap-setup/` and `docs/HOMEBREW_AUTOMATION.md`**: scaffolding and setup notes for a `docdyhr/homebrew-batless` tap that was never created. The notes also referenced a `release.yml` workflow and an `update-homebrew.yml` `version` input that don't exist. The formula is generated by `.github/scripts/update_homebrew_formula.py` and pushed to `docdyhr/homebrew-tap`. `docs/PUBLISHING.md` now documents the `HOMEBREW_TAP_TOKEN` secret. `homebrew-tap-setup/` was also being shipped in the published crate.
- **`CONTRIBUTING.md` help links point at this repository**: the issues and discussions links used a `your-username/batless` placeholder.

## [0.7.1] - 2026-10-08

### Changed

- **Minimum supported Rust version raised from 1.85.0 to 1.88.0**: the declared `rust-version` had been wrong since `encoding_rs` 0.8.41 (pulled in by a patch-group bump), which requires Rust 1.88. The weekly MSRV job had been failing since 2026-09-21. `Cargo.toml` and the MSRV job now both say 1.88.0, which covers every dependency in the lockfile.
- **`FileInfo::is_success()` and `FileInfo::processed_lines()` are now `const fn`**: `Vec::is_empty`/`Vec::len` can be called in `const` context from Rust 1.87. With the new MSRV, `clippy::missing_const_for_fn` (nursery) flags both methods in the weekly Code Quality run.

### CI/CD

- **Dependabot now groups GitHub Actions SHA-pin bumps**: removed the `update-types` filter from the `github-actions` group. With the filter, a bump that only moves a pinned SHA under the same version tag (e.g. a re-tagged `docdyhr/.github` `# v1`) had no semver change, so it never matched the group and opened its own PR. One `v1` re-tag became nine PRs, at most three at a time.
- **Removed retired `reviewers` keys from `dependabot.yml`**: GitHub removed this option in 2025 in favour of `CODEOWNERS`, which already requests review from `@docdyhr` on every PR. The config now validates cleanly against the Dependabot schema.
- **PR CI now checks the MSRV and lints test code**: the shared `docdyhr/.github` workflows are pinned to `364c7e1` (docdyhr/.github#21). `ci / Quick Validation` now runs `clippy --all-targets --all-features`, a new `ci / MSRV (1.88.0)` job runs `cargo check --all-features --locked` on the declared MSRV, and the required `ci / CI Status` gate now fails when fmt/clippy fail. Before, it only checked jobs that were skipped in that case and passed anyway. Both of these regressions used to merge green and only failed the weekly scheduled runs.

### Fixed

- **Redundant line-buffer clone on every processed file**: `FileProcessor::process_file` and `process_stdin` were cloning the full `Vec<String>` of file lines immediately before the original was dropped, doubling peak allocation for no benefit.
- **`--mode=index <dir>` directory walk no longer recurses**: `collect_files_recursive` now uses an explicit heap-allocated stack instead of function recursion, so a pathologically deep directory tree can no longer overflow the call stack. Output is now globally sorted by path rather than only sorted within each directory.

### Dependencies

- **`dirs` 6 → 7**: the only upstream change is `preference_dir` on Windows, which batless doesn't call. Config discovery uses `home_dir()` and `config_dir()`, so config file locations are unchanged on every platform.
- **Patch/minor bumps**: `clap` 4.6.4 → 4.6.7, `clap_complete` 4.6.7 → 4.6.11, `encoding_rs` 0.8.35 → 0.8.42, `toml` 1.1.3 → 1.1.6.
- **`criterion` (dev-only) builds without default features**: keeps `rayon` and `cargo_bench_support` but drops `plotters` and `html_reports`, which removes the `plotters → wasm-bindgen → syn 2` path and its duplicate `syn` from the lockfile.

### Testing

- Added direct unit tests for `IndexFormatter::format()`'s JSON assembly and `ErrorFormatter::format_error()`'s JSON-mode branch, closing the two largest test-coverage gaps found in a project audit (`error_formatter.rs` 24% → 95%, `index_formatter.rs` 31% → 90%).
- Four test assertions now use `assert_eq!`/`assert_ne!` instead of `assert!(x.is_empty())`, fixing the `clippy::assert_is_empty` lint added in recent stable clippy (reproduced with Rust 1.99.0). It had been failing the weekly Code Quality and Comprehensive Testing runs; PR CI didn't catch it because its clippy step skipped test code at the time (fixed under CI/CD above).

## [0.7.0] - 2026-07-26

### Breaking Changes

- **Removed AST mode** (`--mode=ast`): dropped the entire tree-sitter dependency (`tree-sitter` core plus the `tree-sitter-rust`, `tree-sitter-python`, `tree-sitter-javascript`, and `tree-sitter-typescript` grammar crates)
- **Removed the AI profile system** (`--profile`, `--custom-profile`, `--ai-model`, `--fit-context`, `--prompt-tokens`, `--count-tokens`, `--include-identifiers`/`--include-tokens`): also removes the `identifiers`, `identifier_count`, `identifiers_truncated`, `estimated_llm_tokens`, and `token_model` JSON fields
- **Removed content hashing** (`--hash`): drops the `file_hash` JSON field and the `sha2` dependency
- **Removed summary mode** (`--mode=summary`, `--summary`, `--summary-level`): drops the `summary_lines` JSON field
- **Removed streaming** (`--streaming-json`, `--streaming-chunk-size`, `--chunk-strategy`, `--enable-resume`, `--checkpoint`)
- **Removed JSON schema validation** (`--get-schema`, `--validate-json`) entirely
- **`--mode=index` is now regex/heuristic-only**: previously tree-sitter-backed for Rust, Python, JavaScript, and TypeScript with a regex fallback for other languages; now a single regex/heuristic symbol extractor is used for every language. Output shape is unchanged, but symbol boundaries are less precise for those four languages
- **Removed `truncated_by_context`** from the JSON output: it was only ever set by the now-removed `--fit-context` flag and was always `false` otherwise

### 📉 Scope Reduction

- **Why**: usage telemetry across ~475 real invocations over 3.5 months showed `--mode=plain` at 84.4% and `--mode=index` at 10.5% (kept — real usage), while every AI/automation-oriented feature (profiles, AST mode, hashing, summary, streaming, schema validation) sat at ~0-1.5% or was never invoked at all
- batless is now positioned as a fast, honest, non-blocking `cat`/`bat` alternative rather than an "AI-native structured output tool" — see `docs/PHILOSOPHY_AND_SCOPE.md`

### Fixed

- **`--mode=index` no longer silently truncates past 100 symbols**: the regex/heuristic extractor now returns every matching declaration at the `Detailed` level (the level `--mode=index` always uses), instead of capping at 100 and reporting the truncated count as `symbol_count` with no indication anything was missing. `Minimal`/`Standard` levels keep their caps for library callers wanting a short summary.
- **Scheduled performance-benchmark workflow**: `scripts/benchmark.sh` no longer references the removed `--mode=summary`, which had made the scheduled/manual benchmark run abort immediately.
- **`scripts/benchmark.sh` bash portability**: replaced a bash-4-only `${var^}` capitalization with a portable substring+`tr` form that also works under macOS's default `/bin/bash` (3.2).
- **Docs accuracy**: `line_end` in `--mode=index` output is documented as omitted (not emitted as JSON `null`) when the extractor can't determine it — which is always, today; `demo.sh` no longer claims streaming behavior that was removed.

### 🏗️ Architecture

- **Binary size**: stripped release binary reduced from 8.0MB to 1.5MB (81% reduction)
- **Test suite**: reduced from 365 to 193 tests, reflecting the removed surface area (zero regressions in surviving functionality)
- **Dependencies removed**: `sha2`, `chrono`, and all `tree-sitter*` crates dropped from `Cargo.toml`

## [0.6.0] - 2026-04-09

### Breaking Changes

- **Removed syntax highlighting** (`--mode=highlight`, `--theme`, `--list-themes`, `--configure`, `--list-profiles`, `--edit-profile`): batless is now positioned as a pure AI-native structured output tool. The syntect dependency has been dropped entirely, reducing binary size and eliminating the transitive dependency chain. Use `bat` for interactive terminal highlighting.
- **Default output mode changed**: `plain` is now the default (was `highlight`). This is more predictable in scripts and pipelines.

### 🎯 Major Features

- **🌳 AST Mode (`--mode=ast`)**: Emits the raw tree-sitter parse tree as pretty-printed JSON
  - Output shape: `{file, language, mode, parser, total_lines, total_bytes, root: {type, start, end, children|text}}`
  - Supported: Rust, Python, JavaScript, TypeScript, TSX
  - Unsupported languages: `"parser": "none", "root": null`
  - Leaf nodes include `text` (≤256 chars); max recursion depth 64
- **📁 Multi-file Index Mode**: `batless --mode=index <dir>` walks directories, emitting one compact NDJSON line per file
  - Hidden directories skipped automatically
  - Files processed in sorted order for deterministic output
  - Per-file errors emitted as `{"file":"...","error":"..."}` keeping the stream valid

### 🏗️ Architecture

- **Formatter trait consolidation**: Plain, Json, Summary, Index, and Ast modes all implement the `Formatter` trait in `src/formatters/`. `formatter.rs` is now a thin dispatcher.
- **Removed**: `src/highlighter.rs`, `src/wizard.rs`, `ThemeManager`, `OutputMode::Highlight`
- **Dependencies removed**: `syntect 5`, `strip-ansi-escapes 0.2`

### Testing

- **365 total tests** (lib: 225, integration: 140), zero failures

---

## [0.5.0] - 2026-04-02

### 🎯 Major Features

- **🗂️ Symbol Index Mode (`--mode=index`)**: New output mode producing a machine-readable JSON symbol table
  - Output shape: `{file, language, symbol_count, symbols: [{kind, name, line_start, line_end, signature, visibility}]}`
  - AST-backed for Rust, Python, JavaScript, TypeScript; regex fallback for all other languages
  - Designed for AI consumers that need precise, navigable code structure without reading full file content
- **🌊 Semantic Chunking (`--chunk-strategy=semantic`)**: Streaming chunks now respect declaration boundaries
  - Uses tree-sitter to extend each chunk to the next top-level declaration boundary (Rust/Python/JS/TS)
  - Line-based fallback for languages without tree-sitter grammar support
  - New `src/chunker.rs` module with `SemanticBoundaryFinder` abstraction
- **✂️ Content Stripping Flags**: Two new flags for AI-optimized, compressed output
  - `--strip-comments` — removes comment-only lines; language-aware (`//`, `#`, `--`, `%`, `;`, C block comments)
  - `--strip-blank-lines` — removes blank/whitespace-only lines
  - `compression_ratio` field added to JSON output (original_line_count / stripped_line_count)
- **🔢 Structured Summary Items**: Summary lines now carry precise location metadata for AI consumers
  - New `SummaryItem` struct with `line_number`, `end_line`, and `kind` fields
  - Enables AI tools to jump directly to the exact source location of any summarized symbol
- **🏷️ Line-Numbered JSON Lines (`--with-line-numbers`)**: JSON `lines` array entries become `{"n": 1, "text": "..."}` objects instead of plain strings
- **#️⃣ Content Hash (`--hash`)**: SHA-256 file hash included in JSON output for robust change detection and cache invalidation

### 🚀 Improvements

- **📊 LLM Token Estimates in JSON**: `estimated_llm_tokens` and `token_model` fields added to JSON output when a profile or `--ai-model` flag is active
- **🤖 Expanded AI Profile Limits**: `--profile=claude` max-lines raised from 4,000 → 20,000 with `SummaryLevel::Standard`; new `--profile=claude-max` supports up to 150,000 lines with JSON output and no summary overhead
- **📡 Pure NDJSON Streaming**: Streaming mode no longer inserts `---` separators between chunks — output is now valid NDJSON (one compact JSON object per newline), enabling direct use with `jq` and streaming parsers
- **🔖 Renamed JSON Fields for Clarity**: `tokens` → `identifiers`, `token_total` → `identifier_total` in JSON output; `--include-tokens` kept as a deprecated alias for `--include-identifiers`
- **📐 Serialized Missing JSON Fields**: `total_lines_exact` and `identifier_total` were previously computed but not emitted in JSON output — both are now always serialized

### Bug Fixes

- **TypeScript AST**: Fixed decorator-aware class line detection so classes preceded by decorators (`@Component`, `@Injectable`, etc.) report the correct `line_number` for the `class` keyword rather than the decorator line

### Testing

- **404 total tests** (up from 386 in v0.4.1, +18 tests)
  - 9 new integration tests covering `--mode=index`, `--chunk-strategy=semantic`, `--strip-comments`, and `--strip-blank-lines`
  - 9 new unit tests for `SemanticBoundaryFinder`, `SummaryItem` struct, and compression ratio calculation
- Zero clippy warnings, zero test failures

---

## [0.4.1] - 2026-02-27

### Bug Fixes

- **Panic elimination**: Replaced 4 `unwrap()` calls in `ast_summarizer.rs` with proper error handling, preventing panics on malformed AST queries
- **Panic elimination**: Replaced 4 `unwrap()` calls in `wizard.rs` with safe alternatives
- **Cast safety**: Fixed `u64` to `usize` cast in `processor.rs` with saturating conversion to prevent truncation on 32-bit platforms
- **Test reliability**: Changed integration tests to use `env!("CARGO_BIN_EXE_batless")` instead of `cargo run`, fixing intermittent macOS CI failures

### Improvements

- **AST summarizer wired into pipeline**: The tree-sitter `AstSummarizer` is now fully integrated into the summary mode processing pipeline, replacing the regex-based fallback when tree-sitter grammars are available
- **Error handling**: Improved error types with more specific variants and contextual help messages
- **Levenshtein optimization**: Switched from full-matrix to two-row algorithm for fuzzy matching in error suggestions, reducing memory from O(n*m) to O(m)
- **Config refactor**: Extracted validation logic from `config.rs` (1,120 lines) into dedicated `config_validation.rs` (376 lines) for better separation of concerns

### CI/CD

- Removed 8 deprecated workflows, consolidating from 19 to 11 workflows
- Reduced scheduled workflow frequency (security: daily to weekly, health-check/fuzz: daily to weekly)
- Added concurrency controls to prevent redundant parallel runs
- Fixed cross-platform-validation workflow parse errors caused by `matrix.shell` in non-triggered workflow validation

### Dependencies

- Updated 66+ compatible dependencies including:
  - clap 4.5.58 → 4.5.60, tree-sitter 0.26.5 → 0.26.6
  - regex 1.12.2 → 1.12.3, libc 0.2.177 → 0.2.182
  - proptest 1.9.0 → 1.10.0, tempfile 3.24.0 → 3.26.0

### Testing

- **386 total tests** (up from 325 in v0.4.0, +61 tests)
  - 35 new tests for `config_manager.rs`
  - 16 new tests for `ast_summarizer.rs`
  - 18 validation tests in new `config_validation.rs`
- Zero clippy warnings, zero test failures

---

## [0.4.0] - 2026-01-08

### 🎯 Major Features

- **🌲 Multi-Language AST Support**: Added Abstract Syntax Tree summarization for 4 programming languages
  - **Rust**: Functions, structs, enums, traits, impls, constants (already supported, now comprehensive)
  - **Python**: Functions, classes, decorators, async/await, imports, type annotations
  - **JavaScript**: Functions, classes, arrow functions, exports, imports, async/await
  - **TypeScript**: Interfaces, type aliases, enums, generics, decorators (all JS features + TS-specific)
  - Three-level summary depth: Minimal, Standard (default), Detailed
  - Smart extraction preserves code structure and context
  - Zero performance overhead: 5ms execution time maintained across all modes

### 🚀 Performance & Quality

- **⚡ Performance Excellence**: Comprehensive benchmarking validates design goals
  - Consistent 5ms execution time across all modes (plain, highlight, JSON, summary)
  - AST parsing adds zero measurable overhead
  - Performance maintained on files from 200 bytes to 1KB+
  - 8-10x better than original <50ms target
- **✅ Test Coverage**: Expanded test suite ensures reliability
  - 325 total tests (98 new tests added in v0.4.0)
  - 28 comprehensive AST tests covering all 4 languages
  - 23 CLI documentation tests prevent documentation drift
  - 15 JavaScript/TypeScript tests
  - 12 Python tests
  - Zero test failures, 100% pass rate

### 🔧 Bug Fixes & Improvements

- **📚 Documentation Accuracy**: Fixed critical CLAUDE.md documentation mismatches
  - Line numbers now correctly documented as requiring --plain mode
  - Removed references to non-existent --pattern flag (exits with error)
  - Removed references to non-existent --list flag (exits with error)
  - Removed references to non-existent -r/--range flag (never existed)
  - Added 23 automated tests to prevent future documentation drift
- **🎯 Context Truncation Tracking**: Enhanced JSON output for AI workflows
  - Added `truncated_by_context` boolean field to JSON output
  - Distinguishes context-based truncation from line/byte limits
  - Improves AI assistant awareness of truncated content

### 📦 Dependencies

- **tree-sitter** (0.26.3) - AST parsing framework
- **tree-sitter-rust** (0.24.0) - Rust grammar support
- **tree-sitter-python** (0.23.6) - Python grammar support
- **tree-sitter-javascript** (0.25.0) - JavaScript grammar support
- **tree-sitter-typescript** (0.23.2) - TypeScript grammar support

### 🏗️ Technical Architecture

- **AST Module**: New `src/ast_summarizer.rs` with language-specific extractors
- **Consistent Pattern**: Parser → Query → Cursor → BTreeSet → sorted output
- **Memory Efficient**: Streaming architecture maintained with AST parsing
- **Language Detection**: Automatic language detection via syntect integration
- **Query-Based Extraction**: Tree-sitter queries for precise code structure matching

### 📖 Documentation

- **CLAUDE.md**: Fixed all documentation/CLI mismatches, comprehensive examples
- **RELEASE_CHECKLIST_v0.4.0.md**: Complete release preparation guide
- **Performance Data**: Documented benchmarking methodology and results
- **AST Usage**: Examples for all supported languages and summary levels

### 🔐 Security & Stability

- All 325 tests passing with zero failures
- No new security vulnerabilities introduced
- Pre-commit hooks enforce code quality (formatting, clippy, security)
- Comprehensive integration testing across all AST features

### 🎨 Developer Experience

- Language-specific AST extraction available via library API
- Three summary levels configurable: Minimal, Standard, Detailed
- Works seamlessly with existing --mode=summary and --mode=json flags
- JSON output includes `summary_lines` field when --summary flag used

### 📊 Metrics

- **Test Count**: 227 → 325 tests (+98 tests, +43%)
- **Language Support**: 1 → 4 AST languages (+300%)
- **Performance**: 5ms maintained (no regression)
- **Code Quality**: Zero clippy warnings, zero security issues

### 🙏 Contributors

Special thanks to the tree-sitter team for their excellent parsing libraries that made multi-language AST support possible.

---

## [0.3.2] - 2025-10-29

### Bug Fixes

- **🔧 CI/CD Pipeline Fixes**: Resolved critical workflow issues blocking automated builds
  - Fixed YAML syntax errors in quality.yml (heredoc delimiter issues)
  - Fixed performance benchmark workflow hyperfine installation
  - Resolved heredoc delimiter compatibility between bash and YAML
- **🛠️ Workflow Stability**: All CI/CD pipelines now passing consistently
  - Unified CI/CD Pipeline operational
  - Code Quality & Security checks passing
  - Performance benchmarks restored

### Maintenance

- **📦 Dependency Updates**: Updated to latest stable versions
  - clap: 4.5.49 → 4.5.50
  - is-terminal: 0.4.16 → 0.4.17 (cleaner dependency tree)
  - proptest: 1.8.0 → 1.9.0 (removed lazy_static dependency)
- **🔄 GitHub Actions Updates**: Updated across 12 workflow files
  - actions/upload-artifact: v4 → v5 (Node v24 support)
  - actions/download-artifact: v5 → v6
  - actions/setup-node: v4 → v6
  - codecov/codecov-action: v4 → v5 (standardized)
  - github/codeql-action: v3 → v4
  - EmbarkStudios/cargo-deny-action: v1 → v2
  - dawidd6/action-homebrew-bump-formula: v3 → v5
- **🧹 Repository Cleanup**: Pruned stale branches and references
  - Removed 4 obsolete Dependabot branches
  - Cleaned up local and remote branch references

### Documentation

- **📚 Roadmap Update**: Updated [ROADMAP.md](ROADMAP.md) with 2025-2026 timeline
  - Marked v0.3.1 achievements
  - Set realistic targets for v0.4.0 through v1.0.0
  - Updated success metrics to reflect current progress
- **🤝 Community Infrastructure**: Established contributor ecosystem
  - Enabled GitHub Discussions for community Q&A
  - Created 3 "good first issue" items for new contributors
  - Added labels: `good first issue`, `help wanted`, `documentation`

### Infrastructure

- **✅ Quality Verification**: Comprehensive testing and validation
  - Verified Rust beta channel compatibility (1.92.0-beta.1)
  - All 188 unit tests passing
  - Clippy clean on both stable and beta channels
  - Code formatting verified
- **🔐 Security**: All security audits passing
  - Dependabot security updates applied
  - CodeQL analysis passing
  - No known vulnerabilities

### Contributors

Special thanks to Dependabot for automated dependency updates and to the community for issue reports.

---

## [0.3.1] - 2025-10-17

### User Experience Improvements

- **✨ Helpful Error Messages**: Added friendly, actionable error messages when users try unsupported features
  - `--pattern` flag now suggests using `grep` or `rg` instead
  - `--list` flag now suggests using `ls`, `find`, or `fd` instead
  - `--range` flag now suggests using `sed` or `--lines` instead
  - Each error includes working examples and explains the design philosophy
  - Dramatically reduces user confusion and learning curve

### Maintenance

- **📦 Dependency Updates**: Updated 50+ dependencies to latest versions
  - clap 4.5.47 → 4.5.49
  - syntect 5.2.0 → 5.3.0
  - serde 1.0.225 → 1.0.228
  - proptest 1.7.0 → 1.8.0
  - Plus many transitive dependency updates with security patches

### Documentation

- **📚 Enhanced Documentation**: Major README cleanup and improvements
  - Reduced README from 2,949 to 439 lines (85% reduction)
  - Eliminated massive duplication (same sections repeated 21 times)
  - Added comprehensive CLI options reference
  - Added detailed usage examples for all use cases
  - Added AI assistant integration guides
  - Better structured with logical flow
- **📖 Philosophy Guide**: Added [docs/PHILOSOPHY_AND_SCOPE.md](docs/PHILOSOPHY_AND_SCOPE.md)
- **🔧 CI/CD Strategy**: Added [docs/GITHUB_ACTIONS_UPDATE_STRATEGY.md](docs/GITHUB_ACTIONS_UPDATE_STRATEGY.md)

### CI/CD Optimization

- **⚡ Pipeline Performance**: 40% speed improvement (26min → <15min average)
  - Enhanced concurrency controls with intelligent cancellation
  - Parallel test execution across 3-7 concurrent jobs
  - Advanced caching with Swatinem/rust-cache@v2
  - Build optimizations (CARGO_INCREMENTAL=0, target-cpu=native)
- **📊 Monitoring & Auto-Recovery**: Comprehensive health check system
  - `pipeline-health-check.sh` - automated health assessment
  - `ci-health-check.sh` - quick status checker
  - `workflow-performance-monitor.sh` - performance analysis
  - Real-time metrics tracking and reporting
- **🔄 New Workflows**: Added optimized CI/CD workflows
  - `ci-optimized.yml` - ultra-fast validation
  - `performance-optimized.yml` - aggressive parallelization

### Quality

- **✅ Tests**: 188+ tests passing with zero failures
- **🔒 Security**: All security audits passing, zero vulnerabilities
- **🧹 Code Quality**: Zero clippy warnings, clean builds
- **📈 CI/CD Health**: All workflows passing consistently

## [0.3.0] - 2024-08-27

### Major Architecture Improvements

- **🏗️ Technical Debt Remediation**: Comprehensive refactoring addressing critical stability and maintainability issues
- **📦 Module Extraction**: Split large config.rs (1,366→1,054 lines) into focused modules:
  - `src/summary.rs` - SummaryLevel enum with Copy trait optimization
  - `src/profile.rs` - CustomProfile with optimized getter methods
  - `src/traits.rs` - Dependency inversion interfaces
  - `src/processor_builder.rs` - Configurable processing with dependency injection
  - `src/formatters/` - Modular output formatting architecture
  - `src/performance.rs` - Caching, metrics, and optimization utilities
  - `src/debt_prevention.rs` - Quality gates and automated debt prevention

### Code Quality & Performance

- **🔧 Error Handling**: Eliminated 7 unwrap() calls in production code with proper error propagation
- **⚡ Performance**: Reduced clone() operations from 54→49, added Copy traits where applicable
- **🧹 Code Quality**: Zero clippy warnings, comprehensive validation with quality gates
- **🔒 Security**: All cargo audit vulnerabilities addressed

### CI/CD Optimization

- **🚀 Workflow Consolidation**: Streamlined from 12→3 focused workflows (62% reduction in YAML)
  - `test-consolidated.yml` - Comprehensive testing across platforms
  - `quality-consolidated.yml` - Linting, security, and quality checks
  - `release-consolidated.yml` - Automated releases with proper artifacts
- **♻️ Reusable Actions**: Created modular GitHub Actions in `.github/actions/`
- **📊 Enhanced Testing**: 247+ tests with improved coverage and reliability

### Developer Experience

- **🎯 Dependency Inversion**: Trait-based architecture enabling better testability and modularity
- **🛠️ Builder Pattern**: Configurable processors with clean dependency injection
- **📋 Quality Gates**: Automated checks preventing future technical debt accumulation
- **📝 ADR Templates**: Architecture Decision Record system for documenting design choices

### Bug Fixes

- **✅ Test Reliability**: Fixed 7 failing CLI integration tests
- **🔧 Schema Validation**: Added proper "$schema" fields to all JSON outputs
- **🐚 Shell Completion**: Fixed PowerShell completion generation
- **⚠️ Validation**: Enhanced error messages with "validation" keywords for better UX

## [0.2.5] - 2024-12-19

### Added

- `--lines=START:END` flag for selecting specific line ranges
  - Supports formats: `10:50` (lines 10-50), `100:` (from line 100), `:50` (up to line 50), `42` (from line 42)
  - Works with all output modes (plain, json, summary)
  - Combines with `--max-lines` for additional control
  - Maintains streaming architecture for memory efficiency

### Fixed

- Performance baseline stabilization (3 consecutive green CI runs achieved)
- CLI documentation mismatch with CLAUDE.md resolved

### Documentation

- Added line range examples to README
- Updated CLI help text with range format examples
- Fixed CLAUDE.md to reflect actual CLI capabilities

## [0.2.4] - 2025-08-15

### Added (0.2.4)

- feat: Add --version-json flag for machine-readable version/build metadata (includes git hash & build timestamp)
- feat: Add --json-pretty flag to toggle pretty vs compact JSON output
- docs: Add Architecture Overview (docs/ARCHITECTURE.md)
- ci: Enhanced performance regression workflow with JSON summary & PR comments
- ux: Wizard profile listing now shows total count and latest update timestamp
- docs: README performance claim refined (<50ms → <5ms typical) with methodology note

### Notes

- Performance guard integrated; baseline stabilization ongoing (target: 3 consecutive green main runs post-release)

### Maintenance

- deps: Bump clap from 4.5.42 to 4.5.43 and clap_complete from 4.5.55 to 4.5.56
- deps: Bump toml from 0.8.23 to 0.9.5 (major version update, fully backward compatible)
- chore: Update shell completions with latest CLI options
- fix: Resolve Docker and cross-platform validation issues
- fix: Add gcc to Dockerfile for musl cross-compilation

## [0.2.3] - 2025-08-07

### Added (0.2.3)

- Enhanced interactive configuration wizard with more comprehensive options
- Improved error handling & user experience (clearer messages, better suggestions)
- Centralized configuration logic & architectural refactor for maintainability
- Expanded integration & monitoring documentation (AI & Editor Integration Guide, release monitoring)
- Additional integration & property tests increasing overall coverage

### Changed (0.2.3)

- Major refactor: reduced duplication, cleaner separation of concerns
- Documentation & TODO cleanup after 0.2.2 release
- CI/CD stability improvements
- docs: Correct v0.2.2 status - features complete but not yet released (1df3e83)
- docs: Clean up TODO.md header formatting after v0.2.2 release (684d543)
- ci/docs: Fix pipeline issues & clippy warnings (22bca40)

### Fixed (0.2.3)

- Resolved clippy format string/interpolation warnings
- Addressed minor documentation inconsistencies

## [0.2.2] - 2025-08-03

### Added (0.2.2)

- Complete cat replacement functionality with -n/--number & -b/--number-nonblank flags
- Exact compatibility with system cat line numbering format (6-character right-aligned + tab)
- Perfect newline handling to match cat/less output exactly
- Enhanced PAGER / cat compatibility flags & behaviors (--plain, compatibility flags)
- Comprehensive AI & Editor Integration Guide (13+ CLI AI tools, 5+ web AI platforms)

### Changed (0.2.2)

- Standardized output using consistent println formatting
- Modernized format strings to resolve uninlined-format-args warnings
- Simplified conditional logic in main.rs (removed if-same-then-else patterns)
- Improved CI/CD pipeline reliability and stability

### Fixed (0.2.2)

- Critical newline bug causing shell "%" indicators
- Test failures in CI (e.g. test_max_lines_limit)
- Clippy warnings (format strings, conditional logic)
- Truncation message formatting for better test compatibility

## [0.2.1] - 2025-08-02

### Summary

Enhanced Features & milestone completion: PAGER compatibility and comprehensive streaming improvements.

This release completes the v0.2.1 milestone with PAGER compatibility and comprehensive streaming features for handling large files efficiently.

#### 🆕 New Features

- **🔧 PAGER Compatibility**: Use batless as a drop-in replacement for cat/less
  - `--plain`: Plain text output mode equivalent to `--mode plain`
  - `--unbuffered`, `--number`: Compatibility flags (ignored for compatibility)
  - Stdin support: Read from pipes and redirects (`echo "content" | batless --plain`)
  - GitHub CLI integration: `PAGER="batless --plain" gh pr view 46`
  - Automatic color disabling in plain mode for better PAGER compatibility

- **🌊 Enhanced JSON Output**: Complete streaming and resumable processing
  - `--streaming-json`: Enable streaming mode for large file processing
  - `--streaming-chunk-size <SIZE>`: Configure chunk size (default: 1000 lines)
  - `--enable-resume --checkpoint <FILE>`: Resume processing from saved checkpoint
  - Stdin support for streaming operations (pipelines and PAGER usage)
  - JSON schema versioning with backwards compatibility
  - Comprehensive streaming validation and error handling

- **🌊 Streaming JSON Output**: Process very large files efficiently with streaming
  - `--streaming-json`: Enable streaming mode for large file processing
  - `--streaming-chunk-size <SIZE>`: Configure chunk size (default: 1000 lines)
  - Schema versioning with JSON output versioned as "2.1"
  - Chunk-based processing with metadata and checksums
- **⏯️ Resume Capability**: Checkpoint and resume interrupted processing
  - `--enable-resume`: Enable checkpoint-based resuming
  - `--checkpoint <FILE>`: Specify checkpoint file location
  - Configuration compatibility validation for safe resuming
- **🧙 Interactive Configuration Wizard**: User-friendly profile setup
  - `--configure`: Launch interactive configuration wizard
  - `--list-profiles`: Display all available custom profiles
  - `--edit-profile <PATH>`: Edit existing profiles interactively
  - Comprehensive profile management with timestamps and validation
- **🔍 Debug Mode**: Detailed processing information for troubleshooting
  - `--debug`: Enable debug output with timing and processing details
  - File statistics, processing time, and configuration details
  - Helpful for performance tuning and issue diagnosis

#### Enhanced

- **📊 JSON Schema System**: Added streaming chunk schema support
  - New `streaming_chunk` schema for validating streaming output
  - Enhanced error messages with field-level validation
  - Schema version tracking for compatibility
- **⚙️ Configuration System**: Extended with new streaming and debug options
  - Support for streaming configuration in custom profiles
  - Debug mode configuration persistence
  - Enhanced validation for streaming parameters

#### Developer Experience

- **🎯 Comprehensive CLI**: All new features fully integrated into help system
- **📝 Enhanced Documentation**: Complete CLI help for all new options
- **🧪 Test Coverage**: 162 tests covering all new functionality
- **🔒 Security**: Full security audit passed with no vulnerabilities
- **⚡ Performance**: Optimized for large file processing with streaming

#### Technical Details

- Added `streaming.rs` module for streaming JSON functionality
- Added `wizard.rs` module for interactive configuration management
- Extended configuration system with streaming and debug support
- Enhanced JSON schema validation with streaming support
- Added chrono dependency for timestamp management
- Maintained full backward compatibility with existing features

<!-- (Removed duplicate placeholder subsections for 0.2.0) -->

<!-- (Trimmed duplicated historical sections below; canonical history retained above) -->

<!-- (Removed secondary duplicate placeholder group) -->

## [0.1.0] - 2025-07-22

### Added

- 🎯 **Core batless functionality** - non-blocking code viewer for AI and automation
- 🎨 **Syntax highlighting** for 100+ programming languages via syntect
- 📊 **Multiple output modes**: plain, highlight, JSON, and summary
- 🤖 **AI-optimized features**:
  - Summary mode extracts functions, classes, imports
  - Token extraction for LLM context processing
  - JSON output with metadata and structure
- ⚡ **Performance features**:
  - Smart file limiting by lines and bytes
  - Memory-efficient streaming architecture
  - Cached syntax definitions for fast startup
- 🔒 **Enterprise-grade security**:
  - Comprehensive test coverage with property-based testing
  - Daily vulnerability scanning and dependency auditing
  - Supply chain security with SBOM generation
  - Memory safety validation and fuzz testing
- 📦 **Professional distribution**:
  - Cross-platform binaries (Linux, macOS, Windows)
  - Homebrew tap integration
  - Docker containerization
  - GitHub Actions CI/CD pipeline

### Features for AI Assistants

- Always non-blocking output (never hangs or waits for input)
- Clean, predictable output format
- JSON mode for structured data extraction
- Safe defaults for automated workflows
- No decorations or interactive elements

### Features for CI/CD

- Guaranteed streaming output
- Configurable color control for different environments
- Error handling that doesn't break pipelines
- Memory efficient for large codebases
- Single binary with no external dependencies

### Technical Details (0.1.0)

- Built with Rust for performance and safety
- Uses syntect for syntax highlighting
- Clap for CLI argument parsing
- Supports all major operating systems
- Release binary size: ~2MB
- Fast startup time with lazy loading

### Comparison with `bat`

- ✅ Never blocks (unlike `bat` which can use `less`)
- ✅ JSON output mode (not available in `bat`)
- ✅ Byte limiting support (not in `bat`)
- ✅ AI/automation focused design
- ❌ No Git integration (by design)
- ❌ No line numbers (by design for clean output)
- ❌ No file headers (by design for minimal output)

<!-- Link references intentionally removed since trimmed history above covers 0.1.0 only -->
