# Rust connector template

A connector that enumerates a host-authorized directory with paginated snapshots,
streams each file in bounded chunks, and resolves its carrier URIs to file targets. Every
scan round is a snapshot, including rescans after a previous successful scan.

Start with [AGENTS.md](AGENTS.md) for setup, the identity checklist, implementation
rules, tests, and signed-package validation. All required project instructions and
ignore rules are included in this directory.

The guest implementation is in `src/lib.rs`; `tests/host_test.rs` exercises the real
compiled component through the SDK Mock Host. `manifest.json` declares the folder
binding and directory capability, and `locales/en.json` supplies display text.
