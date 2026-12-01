# Processor plugin

This project turns host-supplied UTF-8 text into paragraph blocks. This file is the
entry point for developing a plugin from the template; it requires no parent repository.

## Setup

From the project directory, use rustup and install `jq`. Install the CLI and
component tool matching this project's SDK pin.

```bash
rustup show active-toolchain # installs the toolchain and target from rust-toolchain.toml
cargo install relune-plugin-sdk --version 1.1.0 --locked --features tools
cargo install wasm-tools --version 1.254.0 --locked
```

`scripts/check-plugin` resolves Cargo through rustup. For manual commands, if
`cargo fmt` cannot find `fmt`, put the directory from `rustup which cargo` first
on `PATH`. Use the pinned published SDK for Rust APIs, WIT and schemas.

## Start a plugin

Before implementing a new plugin, update all identity surfaces:

1. Update the package name and version in `Cargo.toml` and keep `publish = false`.
   Let Cargo update `Cargo.lock` during the first test run and review the diff.
2. `src/lib.rs`: a unique `FINGERPRINT_LABEL` for the implementation.
3. `manifest.json`: id, version, publisher, and release timestamp.
4. `locales/en.json`: name, description, and an accurate data-access policy.

## Implement and verify

1. Implement the requested behavior in `src/lib.rs`. Every observable requirement
   must have a corresponding assertion in `tests/host_test.rs`, including relevant
   failure paths and resource boundaries. These tests exercise the real component.
2. Align `manifest.json` with handled suffixes, input/output slots, and host
   capabilities; update locales when naming, configuration, or data access changes.
3. Change `FINGERPRINT_LABEL` for user-visible implementation changes; keep it stable
   otherwise. Its hash is configuration-independent and stable across restarts.
4. For a focused change, run `relune-plugin test --test host_test --filter <name>`.
5. Before delivery, run the same check as template CI.

```bash
scripts/check-plugin
```

The check passes after formatting, real-component Mock Host tests and signing a
temporary package with every locale declared in `manifest.json`. Report the
executed tests and any blocked checks.

For authorized publication, use the [SDK release commands](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/README.md).

## Implementation rules and references

- Keep a bound on content-sized reads; the baseline uses `utf8_content_text` with
  `MAX_TEXT_BYTES`. Access files and remote resources through SDK host capabilities.
- Return structured `ProcessorError` variants. Preserve host errors as
  `ProcessorError::Host`, including their codes and retryability.
- Contract questions: consult the [SDK 1.1.0 reference](https://docs.rs/relune-plugin-sdk/1.1.0/relune_plugin_sdk/).
  The SDK bundles schema, WIT, and signature contracts; the CLI validates them.
  Keep those sources in the SDK. If docs disagree with the compiled contract,
  trust the compiled contract and report the drift.
- Adding remote requests, media, OCR or embeddings: read the [manifest schema](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/schema/plugin-manifest.schema.json),
  [Processor WIT](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/wit/processor.wit),
  [shared WIT](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/wit/host-common.wit)
  and the [Mock Host capability sources](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/src/testing/host/).
  The published source includes the `test-support` APIs.
  Default rustdoc omits `test-support`; use the published source for that API.
- Changing products: consult the Guest API's response helpers and
  [block helpers](https://docs.rs/relune-plugin-sdk/1.1.0/relune_plugin_sdk/guest/blocks/index.html),
  and align the manifest slots with emitted products. Emit the `schemaVersion: 3`
  snapshot through `guest::blocks` (typed `FlowBlock`s plus `snapshot_json`) instead
  of hand-writing block JSON; the SDK owns and validates the wire format.
- Changing configuration: consult the bundled manifest schema, align config fields
  with locale entries and capability bindings, and declare their change impact.
