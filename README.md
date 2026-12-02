# Relune Plugin Templates

Official starting points for building [Relune](https://github.com/relune-me/relune)
plugins in Rust. Each template includes self-contained instructions for coding
agents and Mock Host acceptance tests over a real compiled WebAssembly component.

| Template | Behavior | Development instructions |
| --- | --- | --- |
| [Rust processor](templates/rust-processor/) | Host-supplied UTF-8 text → paragraph blocks | [Processor AGENTS.md](templates/rust-processor/AGENTS.md) |
| [Rust connector](templates/rust-connector/) | Paginated directory snapshots and streamed file reads | [Connector AGENTS.md](templates/rust-connector/AGENTS.md) |

## Start a project

Copy either template to your project location, including its hidden files:

```bash
cp -R templates/rust-processor ../my-plugin
cd ../my-plugin
```

Follow the copied `AGENTS.md` to set up tools, rename the project, implement the
plugin and run `scripts/check-plugin`. The copied directory includes the check
script and its own `.gitignore`.

Templates use the published SDK from crates.io and pin their SDK and Rust toolchain
in project configuration. The SDK is the source for schema, WIT, and signature
contracts; templates keep these in the SDK rather than vendoring copies. API and
extension pointers in each project's `AGENTS.md` target the matching SDK version.

## Publishing

For authorized publication, follow the [SDK release commands](https://docs.rs/crate/relune-plugin-sdk/1.1.4/source/README.md)
using the author's designated signing key and account. The template check uses a
disposable key for package validation.
