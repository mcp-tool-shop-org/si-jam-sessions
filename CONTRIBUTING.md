# Contributing to si-jam-sessions

Thank you for contributing to `si-jam-sessions`. Because the grading law is a deterministic, integer-only WebAssembly module whose output hashes are pinned across native and JavaScript engines, changes are verified by strict automated gates.

## Prerequisites

- **Rust toolchain:** pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`1.98.1`, `rustfmt`, `clippy`, and `wasm32-unknown-unknown`). `rustup` installs it automatically.
- **Linux audio headers (Linux builds only):** `libasound2-dev` and `pkg-config` so `crates/host` links ALSA cleanly during headless compilation and tests.
- **Node.js 22+:** required only when working on [`site/`](site) or running `@dogfood-lab/atlas@1.28.0`.
- **`cargo-deny` (`0.20.2`):** used by `verify.sh` and CI to check licences and RustSec advisories.

## Build, Lint, and Test

Run all local checks from the repository root:

```bash
# 1. Formatting check
cargo fmt --all -- --check

# 2. Strict compiler and Clippy lints (zero warnings allowed)
cargo clippy --workspace --all-targets --locked -- -D warnings

# 3. Full workspace unit, integration, float-free, and seed-corpus tests
cargo test --workspace --locked

# 4. WebAssembly law build (imports nothing, contains zero float instructions)
cargo build -p law --target wasm32-unknown-unknown --release --locked

# 5. Golden hash verification against committed golden files
cargo run --locked -p golden --bin write-golden -- --check
```

On POSIX shells with `cargo-deny` installed, `./verify.sh` runs all of the above plus `cargo deny --locked check licenses advisories`.

If you add, rename, or remove files or directories, update [`atlas/boundaries.yaml`](atlas/boundaries.yaml) if needed and regenerate the repository map:

```bash
npx --yes @dogfood-lab/atlas@1.28.0 map
npx --yes @dogfood-lab/atlas@1.28.0 check
```

## Fuzzing

The standalone [`fuzz/`](fuzz) crate exercises SMF ingestion (`crates/ingest`), receipt and licence parsing (`crates/provenance`), and wire decoders (`crates/law`) via `cargo-fuzz` / `libFuzzer`, while [`crates/law/tests/fuzz_corpus.rs`](crates/law/tests/fuzz_corpus.rs) runs deterministic seed-corpus and mutation regressions during `cargo test`.

To run continuous fuzzing locally (requires `cargo-fuzz` and a nightly toolchain on a `libFuzzer`-supported target):

```bash
cd fuzz
cargo +nightly fuzz run fuzz_target_1
```

Do not commit `fuzz/Cargo.lock` or `fuzz/target/`.

## Design & Pull Request Expectations

- **Keep the law float-free and total:** `crates/law`, `crates/score-model`, `crates/ingest`, and `crates/provenance` forbid floating-point types/instructions (`crates/law/tests/no_float.rs`, `crates/law/tests/wasm_artifact.rs`) and unchecked arithmetic or panicking unwrap paths in `crates/law`.
- **Golden invariance:** any change to what the law computes, admits, refuses, or hashes requires an explicit `LAW_VERSION` (or `PREDICATE_VERSION`) bump and updated golden proofs as documented in [`docs/PHASE-0.md`](docs/PHASE-0.md).
- **Licence & provenance discipline:** scores enter `scores/` only with a complete [`provenance::Receipt`](crates/provenance/src/lib.rs) and primary public-domain / CC0 / CC BY 4.0 evidence that passes `Law::ingest`.
- **Focused pull requests:** open a pull request against `main` with a clear summary of what changed and why. All CI jobs (Rust lint/test/deny, native x86_64 & ARM64 goldens, V8/SpiderMonkey/JavaScriptCore wasm goldens, container smoke, Windows host checks, and CodeQL) must pass before merge.
- **Security issues:** never report security vulnerabilities in public issues or pull requests; follow [`SECURITY.md`](SECURITY.md).
