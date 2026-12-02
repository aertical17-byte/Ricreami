# Contributing to Ricreami

Thanks for taking a look. This is a small project, so the rules are short.

## Before you start

- For anything larger than a typo, open an issue first and describe what you want
  to change and why. It avoids two people building the same thing.
- Bug reports are most useful with: what you did, what you expected, what
  happened, and the contents of `scene.ric.json` if the scene is involved.

## Development

```bash
git clone https://github.com/aertical17-byte/Ricreami.git
cd Ricreami
cargo check --workspace --all-targets
cargo test -p ricreami-core
cargo run -p ricreami-app
```

Useful checks before opening a pull request:

```bash
cargo check -p ricreami-wasm --target wasm32-unknown-unknown
cargo clippy --workspace --all-targets
```

## Code guidelines

- Follow the existing style: 4 spaces, `snake_case` functions, `CamelCase` types,
  module-level doc comments only where they earn their place.
- Keep the core free of UI concerns. Anything the editor can do must be expressible
  as a `Command` in `ricreami-core::commands`, because the MCP server and the WASM
  build go through the same door.
- Do not add a dependency for something the standard library or an existing crate
  already covers. New crates need a reason in the pull request.
- Public API changes need the matching documentation update in `docs/` and a
  `CHANGELOG.md` entry.

## Commit messages

Short imperative subject line, blank line, then the reason for the change.

```
Add torus primitive with configurable ring counts

The torus is generated from a major/minor loop pair. Keeping the counts
fixed for now; exposing them needs a primitive-parameters field on Command.
```

## Pull requests

- One topic per pull request.
- Say what you verified (`cargo check`, `cargo test`, running the app, trying the
  MCP server) and what you could not verify.
- CI must be green before merge.

## License

By contributing you agree that your work is licensed under MIT OR Apache-2.0,
the same terms as the project.
