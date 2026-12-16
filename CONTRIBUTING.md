# Contributing to Twig

Help make Twig a reliable terminal data explorer. Bugs, documentation,
accessibility improvements, and well-tested code changes are welcome. Please
keep discussions constructive and explain the user problem before proposing a
large feature or new dependency.

## Setup

Twig uses Rust 1.88+, Cargo, rustfmt, Clippy, and a C compiler for bundled
SQLite. ShellCheck, Python 3.10+, and PowerShell are used for installer and
benchmark scripts.

```bash
git clone https://github.com/workdone0/twig.git
cd twig
cargo build --locked --all-targets
cargo run --locked -- samples/cloud_infrastructure.json
```

## Project structure

| Location | Responsibility |
| --- | --- |
| `src/main.rs`, `src/cli/` | CLI arguments, output, terminal lifecycle |
| `src/adapters/` | Native file loading, immutable cache publication, cancellation |
| `crates/twig-core/` | Core parsers, node model, exploration algorithms, palettes, and in-memory store |
| `src/core/` | Native SQLite adapter, cache/config paths, configuration, repair |
| `src/tui/` | Event loop, themes, paginated navigation, inspector and modals |
| `schema.sql` | Node table and navigation indexes |
| `tests/` | Integration, process-level CLI, data and lifecycle regressions |
| `scripts/` | Offline installer tests and benchmarks |
| `docs/` | Architecture, migration, audit resolution |
| `.github/workflows/` | CI and release automation |

See [architecture](docs/ARCHITECTURE.md) before changing ingestion or storage.
Keep widgets independent from parsing. Preserve scalar types, sibling order,
source-path uniqueness, atomic publication, and cancellation checkpoints.

## Required checks

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace --all-targets
cargo test --locked --workspace --doc
shellcheck install.sh
bash -n install.sh
python3 scripts/test_installer.py
```

CI runs stable and minimum-supported Rust on Linux, macOS, and Windows. Test
caches and config must use `tempfile`, loader options/`with_cache_dir`, and
`App::with_config`; never mutate a contributor's profile. Tests must not require
a real clipboard, GUI, network service, or existing configuration.

For CLI changes, spawn the executable and assert stdout, stderr, exit status,
and output-file contents. For storage changes, compare reconstructed values,
including mixed containers/scalars, unsigned integers, duplicate/special keys,
Unicode, cancellation, corrupted caches, and concurrent loads. Keep process and
widget coverage: testing a loader is not a substitute for testing CLI dispatch.

Manually verify JSON/HAR and multi-document YAML, scalar/empty roots, narrow and
resized terminals, mouse/keyboard navigation, search/jump, copy failures, quitting
during loading, and terminal restoration. Clipboard ownership after exit depends
on the platform manager; test Linux desktop and SSH separately when changing it.

On Windows, after `cargo build --locked`, run
`./scripts/test_windows_installer.ps1 -Binary (Resolve-Path target/debug/twig.exe)`
in both Windows PowerShell 5.1 and PowerShell 7. The tests mock release downloads
and user PATH persistence; they never change the contributor's registry PATH.

## Performance

```bash
cargo build --release --locked
python3 scripts/benchmark.py --binary target/release/twig
```

The deterministic benchmark reports cold wall time and peak RSS. CI checks a
120-second / 512-MiB budget on Ubuntu for 90,000 generated items. These are
regression budgets, not product speed guarantees. Report hardware, Rust version,
commit, bytes, nodes, cache state, and memory when comparing results.

Ingestion batches and navigation pages must remain bounded. YAML parser state,
large scalar strings, search scans, and complete exports have different resource
profiles; do not claim constant memory for all operations.

## Security and dependencies

Use [GitHub private vulnerability reporting](https://github.com/workdone0/twig/security/advisories/new)
for sensitive issues where available; do not attach real secrets or private
input files to public issues. See [SECURITY.md](SECURITY.md).

Run `cargo audit --deny warnings` when changing dependencies. Audit results are
point-in-time, not a security guarantee. The YAML parser uses `serde_norway`; do not reintroduce the retired
`serde_yml`/`libyml` dependencies. Avoid dependencies that add unused
image/desktop functionality. Keep `Cargo.lock` updated and preserve license
notices. CI checks dependencies with cargo-deny.

## Writing and maintaining copy

Describe Twig as a local data explorer for the **terminal**. Explain what the
user can do before naming the implementation. Use **terminal app** (or **TUI**
in technical docs) and **CLI commands** consistently. Dark and Light are the
only themes. Keep privacy claims specific: Twig makes no network requests, and
native caches are local and unencrypted.

Keep commands executable, limits explicit, and errors actionable. Do not describe
a preview as a complete export or promise unlimited file size. Historical
changelog entries and audit results should stay clearly dated, not be rewritten
as current guarantees.

User documentation lives in `README.md`, `docs/MIGRATION.md`, `docs/ARCHITECTURE.md`,
and `SECURITY.md`.

## Pull requests

Create a focused branch and describe the concrete problem, final behavior,
compatibility changes, and checks performed. Use conventional titles such as
`fix: preserve mixed array order`. Include a regression test for bugs. Update
README/help/migration docs when flags, keys, formats, cache/config paths, or
serialization change. Screenshots help for TUI changes.

## Releasing

The default branch is **master**, not main. A merge alone does not create a new
version: bump the version in `Cargo.toml`, update `Cargo.lock`, and add an entry
to `CHANGELOG.md`.

1. Open a PR and complete all CI jobs and relevant manual checks.
2. Merge or push the version-bump commit to `master`.
3. Successful **CI** on that exact push triggers **Auto release after CI**.
4. Automation compares `Cargo.toml` against existing `v*` tags and GitHub
   releases. If the version is newer and unpublished, it creates the `vX.Y.Z`
   tag and dispatches **Release**. Existing releases are not republished.
5. Release resolves the tag once, verifies its package version, re-runs CI at
   that commit, builds all five targets, generates `release.txt` from commits
   since the previous tag, and publishes archives, checksums, provenance,
   build metadata, and `release.txt`.

For recovery, run Release manually with an existing `vX.Y.Z` tag. Builds always
check out the resolved tag commit, independent of the dispatch ref. A tag/manifest
mismatch fails before building. A conflicting tag must be investigated, not
silently moved.

Check that the published version, archive checksums, installer, and all target
downloads match. OS signing/notarization requires maintainer credentials and is
not configured; do not claim signed native binaries. Repository-level branch
protection and private security reporting are maintainer settings, not
properties enforced by these source files.
