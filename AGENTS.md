# Contributing to agentui-nsh

`agentui-nsh` ports [agentui](https://github.com/Bowl42/agentui) (React) to
[Native Shell](https://nsh.dev) (nsh).

## Architecture

- The component library is written in Rust on `nsh-core` and `nsh-base`.
  The root `Cargo.toml` (`agentui-nsh`, `keywords = ["nshm"]`) owns the library
  at `crates/agentui/src/library.rs` (`agentui/native`), and `crates/agentui`
  (`agentui-tests`) holds its integration tests.
- `src/` contains only TypeScript type contracts and gallery test helpers;
  new component work belongs in Rust under `crates/agentui/src/`.
- Root `nsh.json` keeps matching `name`, `version`, `nsh` (`=0.8.1`), and an
  empty `exports` map (`{}`); release tags match `version`.
- `agentui` is the design source of truth. Compare observable behavior, states,
  and accessibility against it rather than porting React code line by line.
- Follow nsh's [Design Guides](https://nsh.dev/docs/design-guides.md): each `ui`
  control under `crates/agentui/src/ui/` wraps its `nsh-base` element, uses
  theme tokens only, and keeps agentui's grayscale palette, 4px grid, 32pt
  desktop controls, radii, and motion scale.
- Mobile layouts are chosen by `platform.idiom`, not window width.
- Components are general patterns with no application business logic.

## Standards

- **English throughout:** code, identifiers, comments, documentation, and
  samples (localized test strings for IME/layout/i18n tests are allowed).
- **Synthetic sample data only:** use placeholder names (`acme`, `example.com`,
  `sam`, `~/code/app`, `linux-box`). Never commit real people, machines, local
  paths, hosts, IDs, tickets, or text from real conversations or other projects.
- **No secrets or private data:** never commit tokens, credentials, `.env`
  files, or private information.
- **No transient test artifacts:** screenshots, logs, and traces stay untracked.
- **Platforms:** macOS is the verified native platform; iOS, Android, physical
  devices, and VoiceOver are not yet verified as a whole. TUI is out of scope.

## Formatting and testing

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
(cd gallery && nsh check)
(cd gallery && nsh test)
```

For native macOS runs, wrap commands in `scripts/native.sh` so window tests
serialize focus, keyboard, and clipboard access:

```sh
(cd gallery && ../scripts/native.sh nsh test --target macos)
```

For `tools/tsx2rs` tests (with TypeScript available via `TSX2RS_TYPESCRIPT` or
`tools/tsx2rs/node_modules`):

```sh
(cd tools/tsx2rs && node --test test/*.test.ts)
```

See [docs/porting.md](docs/porting.md) and
[docs/porting-rust.md](docs/porting-rust.md) for component porting guidelines
and [docs/publish.md](docs/publish.md) for package consumption.
