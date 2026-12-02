# Connector plugin

This project scans and reads a host-authorized directory. This file is the entry
point for developing a plugin from the template; it requires no parent repository.

## Setup

From the project directory, use rustup and install `jq`. Install the CLI and
component tool matching this project's SDK pin.

```bash
rustup show active-toolchain # installs the toolchain and target from rust-toolchain.toml
cargo install relune-plugin-sdk --version 1.1.4 --locked --features tools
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
2. Align manifest config fields, capability declarations, and locale entries with
   the implementation, including configuration change impact and data-access policy.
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

For authorized publication, use the [SDK release commands](https://docs.rs/crate/relune-plugin-sdk/1.1.4/source/README.md).

## Implementation rules and references

- Directory access uses SDK host capabilities. Declare origin ids in
  `hostCapabilities.directoryReadAccess` before using them; the baseline `source`
  origin is bound to the `folder` config field.
- Keep one bounded host page per scan call and forward the cursor through
  `ScanProgress::More`. Full enumerations use `Snapshot`, including rescans with a
  historical baseline, so the host can reconcile removals. Use `Delta` only when
  implementing change tracking with deletion records.
- Keep entry fingerprints pure, content-independent, and stable across rescans;
  changed source metadata must affect the fingerprint.
- Preserve host failures as `ConnectorError::Host`, including codes and retryability;
  use dedicated variants for plugin-domain errors.
- Stream the whole file to `ContentOutput` in one `read_content` call. Bound each
  directory read by `MAX_CONTENT_CHUNK_BYTES` and enforce `request.max_bytes` across
  the entire file. Return success only after reaching EOF.
- Use the same carrier URI prefix in scan, read, and target resolution. Reject empty
  ids on reads; return no original target for foreign or empty carrier URIs.
- Contract questions: consult the [SDK 1.1.4 reference](https://docs.rs/relune-plugin-sdk/1.1.4/relune_plugin_sdk/).
  The SDK bundles schema, WIT, and signature contracts; the CLI validates them.
  Keep those sources in the SDK. If docs disagree with the compiled contract,
  trust the compiled contract and report the drift.
- Adding origins, child listing, delta scans, or original targets: read the
  [Connector Guest API](https://docs.rs/relune-plugin-sdk/1.1.4/relune_plugin_sdk/guest/connector/index.html)
  and [Test API source](https://docs.rs/crate/relune-plugin-sdk/1.1.4/source/src/testing/).
  Default rustdoc omits `test-support`; use the published source for that API.
- Adding remote requests: read `httpAccess` in the [manifest schema](https://docs.rs/crate/relune-plugin-sdk/1.1.4/source/schema/plugin-manifest.schema.json),
  the [shared WIT](https://docs.rs/crate/relune-plugin-sdk/1.1.4/source/wit/host-common.wit)
  and the [Remote Mock](https://docs.rs/crate/relune-plugin-sdk/1.1.4/source/src/testing/host/remote.rs).
- Changing configuration: consult the bundled manifest schema, align config fields
  with locale entries and capability bindings, and declare their change impact.
