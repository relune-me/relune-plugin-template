# Connector plugin

This project scans and reads a host-authorized directory. This file is the entry
point for developing a plugin from the template; it requires no parent repository.

## Setup

Install Rust through rustup, then install the tools matching this project's SDK pin:

```bash
rustup show active-toolchain # installs the toolchain and target from rust-toolchain.toml
cargo install relune-plugin-sdk --version 1.1.0 --locked --features tools
cargo install wasm-tools --version 1.254.0 --locked
```

Use the published SDK as the contract source. Keep its exact dependency pins and
the Rust toolchain unless an upgrade is requested; upgrade SDK, CLI, manifest
`specVersion`, and toolchain together with the acceptance workflow passing. Use
public artifacts only.

## Start a plugin

Before implementing a new plugin, update all identity surfaces:

1. `Cargo.toml`: package name and version; retain `publish = false`.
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
4. Run `cargo fmt --check`, `relune-plugin build`, and `relune-plugin test`.
   Tests must actually run and pass; retain meaningful Mock Host assertions.
5. Complete the temporary package smoke below. Report test results and any blocked
   checks accurately; a blocked check does not satisfy acceptance.

Direct `cargo test` requires `RELUNE_PLUGIN_COMPONENT` pointing to a freshly built
component; prefer `relune-plugin test`, which orchestrates the build and tests.

## Package smoke and release

For acceptance, use a disposable, unencrypted smoke key outside the project:

```bash
(
set -eu
smoke_dir=$(mktemp -d "${TMPDIR:-/tmp}/relune-connector-smoke.XXXXXX")
relune-plugin key generate --out "$smoke_dir/smoke.key" --insecure-no-password
relune-plugin package \
  --manifest manifest.json \
  --component target/relune-plugin/plugin.wasm \
  --key "$smoke_dir/smoke.key" \
  --locale en=locales/en.json \
  --out "$smoke_dir/smoke.relune-plugin"
test -s "$smoke_dir/smoke.relune-plugin"
rm "$smoke_dir/smoke.key" "$smoke_dir/smoke.relune-plugin"
rmdir "$smoke_dir"
)
```

Run these commands in order, stopping on failure. A successful package command and
nonempty package complete the smoke. Remove these temporary files after inspection
if a command fails. Smoke packages are disposable validation artifacts.

For a release, reuse the author's designated signing key and keep keys, passphrases,
and packages outside the project. First publication binds ownership to that key.
Encrypted keys support `--passphrase-env <VAR>` for automated input. Publishing is
a separate author action through the official CLI; add no publishing automation,
credential handling, marketplace, or telemetry code to the template.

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
- Use the same carrier URI prefix in scan, read, and target resolution. Reject empty
  ids on reads; return no original target for foreign or empty carrier URIs.
- Contract questions: consult the [SDK 1.1.0 reference](https://docs.rs/relune-plugin-sdk/1.1.0/relune_plugin_sdk/).
  The SDK bundles schema, WIT, and signature contracts; the CLI validates them.
  Keep those sources in the SDK. If docs disagree with the compiled contract,
  trust the compiled contract and report the drift.
- Adding origins, child listing, delta scans, or original targets: read the
  [Connector Guest API](https://docs.rs/relune-plugin-sdk/1.1.0/relune_plugin_sdk/guest/connector/index.html)
  and [Test API source](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/src/testing/).
  Default rustdoc omits `test-support`; use the published source for that API.
- Adding remote requests, media, OCR, or embeddings: read the relevant capability
  under the [Guest API](https://docs.rs/relune-plugin-sdk/1.1.0/relune_plugin_sdk/guest/index.html),
  its declaration in the [bundled manifest contract](https://docs.rs/crate/relune-plugin-sdk/1.1.0/source/),
  and the Test API source linked above.
- Changing configuration: consult the bundled manifest schema, align config fields
  with locale entries and capability bindings, and declare their change impact.
