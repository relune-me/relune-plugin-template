# Relune Plugin Templates

Official starting points for building [Relune](https://github.com/relune-me/relune)
plugins in Rust. Each template includes self-contained instructions for coding
agents and Mock Host acceptance tests over a real compiled WebAssembly component.

| Template | Behavior | Development instructions |
| --- | --- | --- |
| [Rust processor](templates/rust-processor/) | Host-supplied UTF-8 text → paragraph blocks | [Processor AGENTS.md](templates/rust-processor/AGENTS.md) |
| [Rust connector](templates/rust-connector/) | Paginated directory snapshots and ranged reads | [Connector AGENTS.md](templates/rust-connector/AGENTS.md) |

## Start a project

Copy either template to your project location, including its hidden files:

```bash
cp -R templates/rust-processor ../my-plugin
cd ../my-plugin
```

Follow the copied `AGENTS.md` for tool installation, renaming, implementation,
testing, and temporary signed-package validation. The copied directory includes
everything needed from this repository, including its own `.gitignore`.

Templates use the published SDK from crates.io and pin their SDK and Rust toolchain
in project configuration. The SDK is the source for schema, WIT, and signature
contracts; templates keep these in the SDK rather than vendoring copies. API and
extension pointers in each project's `AGENTS.md` target the matching SDK version.

## Publishing

Release packages use the author's designated signing key. Keep keys, passphrases,
and signed packages outside the project directory. Temporary smoke keys validate
packaging and are discarded after validation.

Publishing is a separate author action through the official CLI:

```bash
relune-plugin publish ../my-plugin.relune-plugin
```

The first publication signs the author in through the browser and binds plugin
ownership to the signing key. Reuse that key for later releases. Consult the
installed CLI's `publish --help` and `auth --help` for account management. Templates
and CI contain no publishing automation.
