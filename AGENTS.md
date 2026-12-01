# Relune template repository

This file governs maintenance of the template repository. Each template's
`AGENTS.md` is the self-contained entry point for agents building plugins; read
the relevant one before changing its implementation or instructions:

- Processor: [templates/rust-processor/AGENTS.md](templates/rust-processor/AGENTS.md).
- Connector: [templates/rust-connector/AGENTS.md](templates/rust-connector/AGENTS.md).

## Template maintenance

- Keep each template usable after copying only its directory. Project instructions,
  setup, tests, and ignore rules must travel with it; links to repository ancestors
  cannot be required for plugin development.
- Keep contract sources in the published SDK. Templates depend only on public
  crates.io artifacts and docs.rs; report missing SDK APIs rather than copying
  schema, WIT, signature fixtures, or canonicalization code into templates.
- Publishing belongs to the official CLI and Relune services. Keep templates free
  of upload, marketplace, telemetry, credential handling, and publishing automation.
- Preserve the SDK and toolchain pins unless an upgrade is requested. Upgrade them
  together, including each manifest's `specVersion` and world references, the
  matching CLI installation in CI, and project setup docs.
- Keep each template's `AGENTS.md` as its development entry. CI runs the same
  `scripts/check-plugin` shipped with each standalone copy. Keep the two script
  copies in sync when changing their shared workflow.

## Acceptance

Run `scripts/check-plugin` from each affected standalone copy. Behavior changes
require acceptance assertions in the same change. For shared setup or workflow
changes, validate both copies. See [CI](.github/workflows/ci.yml).

Verify template portability from a copy outside this repository when changing
onboarding, file layout, or context pointers. Keep build artifacts outside commits;
include `Cargo.lock` changes only when related to dependency edits.
