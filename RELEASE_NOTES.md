# Twig — Terminal data explorer

Twig is a local Rust TUI and CLI for exploring JSON, YAML, and HAR files in your
terminal.

## Highlights

- **Interactive Miller columns** with syntax-colored keys and scalar values,
  dynamic breadcrumbs, and a right-side Inspector with Details, Smart Insights
  (URLs, hex colors, ISO-8601 timestamps), Preview, and Source panels.
- **Fast local SQLite caching** with content hashing, atomic generation
  publication, `--no-cache`, `--rebuild-db`, and `--clear-cache`.
- **Two built-in themes** (`dark` and `light`), toggled with `t`.
- **CLI utilities**: `--print` formatting, `--fix` JSON repair, `--check`
  validation, and stdin support via `-`.
- **Automated releases**: pushing or merging a version bump on `master` tags the
  release after CI passes and publishes prebuilt binaries, SHA-256 checksums,
  provenance, and generated `release.txt`.

## Install or upgrade

Linux / macOS:

```bash
curl -fsSL https://raw.githubusercontent.com/workdone0/twig/master/install.sh | bash
```

Windows (PowerShell):

```powershell
Invoke-WebRequest -UseBasicParsing `
  https://raw.githubusercontent.com/workdone0/twig/master/install.ps1 `
  -OutFile install.ps1
powershell -NoProfile `
  -ExecutionPolicy Bypass `
  -File .\install.ps1
```

Or download a prebuilt binary archive from
[GitHub Releases](https://github.com/workdone0/twig/releases/latest).
Source builds require Rust 1.88+ and a C compiler.
