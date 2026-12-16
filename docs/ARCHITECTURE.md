# Architecture

Twig is a native Rust terminal application (TUI + CLI utilities) for exploring
JSON, YAML, and HAR files locally. Parsing, storage contracts, and exploration
algorithms live in `crates/twig-core`, while the root `twig` crate provides
SQLite caching, CLI formatting/repair/validation, and the Ratatui TUI.

## Core engine

`crates/twig-core` contains the JSON/YAML node-event parsers, model, storage
contracts, path resolution, lineage, preview and export algorithms. The root
crate re-exports its model and parser entry points for compatibility. SQL search
and indexed child/path lookup are native optimizations behind `NodeStore`.
`NodeSink` accepts document-order events; IDs are local to a document. Native
loading provides cancellation, 1,024-node SQL batches, snapshots, and cache
publication.

`MemoryStore` in `crates/twig-core` provides a bounded in-memory `NodeStore`
implementation used as a reference oracle in `tests/store_parity.rs` to verify
SQLite store semantics.

## Presentation contract

`crates/twig-core/themes.json` defines two palettes, Dark and Light. Ratatui
converts these colors to RGB. Dark is the default; legacy theme names resolve to
Dark, and theme toggles save `dark`/`light`.

`crates/twig-core/bindings.json` defines normal-mode key bindings. Search and
jump accept Enter then return focus to navigation; Esc dismisses entry/help
before navigating back. `q` exits the TUI.

## Native entry points

`main` parses `cli::Cli` and selects cache management, formatting/repair,
noninteractive validation, or the TUI. Clap rejects incompatible modes.
Formatting reads a whole value/document stream and bypasses the store. JSON
stdin is accepted by CLI modes; the TUI requires a terminal.

Output is plain text with consistent JSON indentation. File output is written
to a same-directory temporary file, synced, and atomically persisted only after
successful parsing. A broken stdout pipe exits quietly. A terminal guard and
panic hook restore raw mode, alternate screen, and mouse capture.

## Input snapshots and cache publication

`LoadOptions` carries cache location, ephemeral mode, and shared cancellation.
`load_cached` reads the source into a private temporary snapshot while computing
SHA-256. Parsing and the cache digest therefore refer to identical bytes even
if another process changes the original file. Opening/snapshotting errors are
reported before cache reuse.

Caches include a path-derived identifier, full content digest, and schema version.
Only a nonempty database with the completion version and passing SQLite
`quick_check` can be reused. An invalid cache is ignored. Hashing/verification
cost is included in warm-load timing; “warm” does not mean no input I/O.

Each builder owns a private staging directory/database. Indexes are deferred,
node batches are committed there, and completion metadata is written after a
successful parse/index build. A hard link publishes the finished immutable
SQLite file without overwriting another builder's result. Existing readers keep
their own generation. If publication is unsupported or another builder wins,
the completed private database remains usable and is cleaned up with the Store.
No mutable database is shared between builders.

Published files are opened read-only. The completion version is independent of
the package version and must change when stored semantics change. Legacy caches
are not reused. Unix directory/file modes are 0700/0600. New-format generations
are pruned on load by age (seven days) and existing total size (512 MiB).
`--clear-cache` removes database/sidecar files; `--no-cache` avoids publication.
Temporary storage is unencrypted; abrupt process termination can leave files.

## Node-event parsing

JSON uses a custom Serde `DeserializeSeed`/`Visitor`, emitting object/array/scalar
nodes directly into a 1,024-node insertion buffer. It never creates a full JSON
`Value` for the document. Sibling rank is assigned independently of child type.
Every scalar preserves its JSON type, including the unsigned 64-bit range.

A single JSON root is required; trailing values are rejected. Unique path indexes
reject duplicate keys. Ordinary identifier keys use dot syntax and other keys
use JSON-quoted brackets, preventing collisions between `a.b` and nested `a/b`.
Maximum nesting is 128; the parser's own recursion boundary also applies.

YAML uses `serde_norway` document deserializers with the same visitor and bounded
node buffer. Documents become children of a virtual array, in source order.
The YAML parser may buffer document state, so its memory is not guaranteed to be
bounded. The shared explorer model supports JSON-compatible values, not all
YAML tags or complex mapping keys. YAML print mode uses the YAML value model.

## Store and search

`schema.sql` contains a node table and parent/rank and path indexes. Containers
store child relationships rather than embedded JSON. Batched insertion reuses
a prepared statement. Immutable caches have no FTS table: the earlier index was
unused by the actual search implementation.

Search uses `instr(lower(...), lower(query))` against keys/values, so `%` and `_`
are literal. SQLite's ASCII case folding is matched by the UI highlighter;
non-ASCII matching is exact. Matches traverse row IDs in insertion/source order,
with wraparound. Search is a scan, and broad queries may be slow on large inputs.
Paths are exact lookups with the historical first-YAML-document fallback.

## TUI

Each column owns a page of at most 256 siblings. Movement/jumps load the relevant
page; rendering constructs only that page's items. Horizontal layout displays
the deepest columns that fit the current width. Scalar roots get a selectable
row. Mouse selection and scrolling use the most recently rendered column areas.
Keyboard handling includes arrows, Vim movement, first/last, search/jump, themes,
and clipboard actions.

Text truncation uses grapheme boundaries and terminal display widths. Search
highlighting never applies offsets from Unicode case conversion to original text.
Inspector previews have a four-level/200-node budget, with at most 30 children
per container. They are explicitly labeled as limited previews. Clipboard
export uses complete reconstruction and refuses subtrees over 10,000 nodes,
rather than silently replacing descendants with placeholder strings.

A background worker loads data. The UI initializes focused state on completion,
converts worker disconnects into errors, and propagates draw failures. A worker
guard requests cancellation and joins the worker on exit; cancellation is checked
during snapshot reads, parser reads, and node emission. Clipboard handles are
retained on the UI thread until process exit. Config save errors appear in status.

## Configuration and test boundaries

Config is JSON with unknown keys preserved. macOS imports an existing Python
XDG config only when the new Application Support config does not exist.
`App::with_config` and loader options permit tests to inject isolated temporary
state; tests do not require a user's theme/cache or real clipboard.

## Distribution

CI checks Rust stable and the 1.88 minimum across three OSes, plus installer,
dependencies, and cold-ingestion budgets. Auto-release runs after CI succeeds on
`master`, compares `Cargo.toml` against existing `v*` tags and releases, tags
any newer version, and dispatches Release. Release resolves the tag/commit,
verifies the manifest version, runs CI, builds five targets, generates
`release.txt` from commits since the previous tag, and publishes archives,
checksums, build metadata, `release.txt`, and provenance. Recovery does not
require moving a tag.
