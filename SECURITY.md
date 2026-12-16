# Privacy and security

Twig processes files locally in your terminal. The current Rust release line
receives security fixes; the historical Python branch is not actively maintained
here.

## Local data

Twig makes no network or telemetry requests. Parsed document data
is stored in local, unencrypted SQLite caches; input snapshots and temporary
storage are also unencrypted. Unix cache permissions are restricted to the user;
Windows uses the user's profile permissions.

Use `--no-cache` to avoid publishing a persistent cache. This still uses temporary
disk storage, and abrupt termination can leave temporary files. Close other Twig
processes and use `twig --clear-cache` to remove stored caches. Neither command
promises secure erasure from disks or backups. Configuration is stored separately.
See [configuration and local data](README.md#configuration-and-local-data).

## Clipboard and output

Copying places data on the system clipboard, where other software may retain it.
CLI output can contain the complete input or selected data. Review where you
pipe, save, or share it, especially when working with HAR files or credentials.
The interactive TUI does not edit the original file; CLI output commands can
replace a destination you explicitly choose.

## Release verification

Release archives include SHA-256 checksums and GitHub provenance attestations.
Native OS code signing and notarization are not configured. Checksums verify
consistency with the published archive; trust still depends on its source and
distribution channel. The installers verify checksums and the executable version.

## Report a vulnerability

Use [GitHub private vulnerability reporting](https://github.com/workdone0/twig/security/advisories/new)
if available. If it is unavailable, open a minimal issue asking for a private
contact without disclosing exploitation details or sensitive data.

Include the Twig version, operating system, terminal emulator, steps to reproduce,
and expected behavior. Use a small synthetic example. Never
attach production secrets, private HAR files, or customer records to a public issue.
