# Rust processor template

A processor that reads host-supplied UTF-8 text and emits a `schemaVersion: 3`
semantic snapshot with one typed paragraph block per paragraph. It demonstrates
bounded content reads, logs, and the `blocks` output.

Start with [AGENTS.md](AGENTS.md) for setup, the identity checklist, implementation
rules, tests, and signed-package validation. All required project instructions and
ignore rules are included in this directory.

The guest implementation is in `src/lib.rs`; `tests/host_test.rs` exercises the real
compiled component through the SDK Mock Host. `manifest.json` declares the contract,
and `locales/en.json` supplies the display name, description, and data-access policy.
