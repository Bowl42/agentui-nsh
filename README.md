# agentui-nsh

A port of [agentui](https://github.com/Bowl42/agentui) (React, shadcn/ui
registry) to [Native Shell](https://nsh.dev) (nsh). `agentui` stays the design
source of truth; this repository follows it one way.

## Status

- **Release:** `0.1.41` (all 142 components implemented in Rust; see
  [parity.json](parity.json) and [CHANGELOG.md](CHANGELOG.md)).
- **Source baselines:**
  - Component parity records ([parity.json](parity.json) and `parity/*.json`)
    track `agentui` `v0.1.59` (`7ef9e71`).
  - The evaluated theme snapshot ([theme.json](theme.json) and
    `crates/agentui/src/theme/tokens.rs`) was generated from `agentui`
    `af666c4`.
  - Generated Rust module headers in `crates/agentui/src/` record the specific
    `agentui` source revision each file was last generated against for diffing.
- **Platform support:** macOS is the verified native platform; headless tests
  run anywhere `nsh` runs. Full iOS, Android, physical-device, and VoiceOver
  verification are not yet complete. Component-level differences and native
  `nsh` limitations are documented per component in [parity.json](parity.json).

## Use the package

### From GitHub (recommended)

**TSX apps:**

```sh
nsh add github:Bowl42/agentui-nsh --tag 0.1.41
```

Copy `theme.json` from this repository into your app and set
`"theme": "theme.json"` in its `nsh.json`, then import from `agentui/native`:

```tsx
import { Button, Markdown } from "agentui/native";
```

**Rust apps:** add to `Cargo.toml`:

```toml
[dependencies]
agentui = { package = "agentui-nsh", git = "https://github.com/Bowl42/agentui-nsh", tag = "0.1.41" }
```

This exposes `agentui::ui`, `agentui::components`, `agentui::theme`, and
`agentui::scroll` with no JavaScript runtime.

### From a local checkout

- **TSX apps:** `nsh add --path ../agentui-nsh`
- **Rust apps:** `agentui = { package = "agentui-nsh", path = "../agentui-nsh" }`

See [the package guide](docs/publish.md), [the Rust chat example](examples/chat-rs),
and [the TSX consumer example](examples/consumer-app). `src/` contains only
TypeScript type contracts and gallery test helpers; the library implementation
lives in Rust under `crates/agentui/src/`.

## Requirements

- The `nsh` CLI `0.8.1` (`nsh.json` and `Cargo.toml` pin `=0.8.1`).
- Rust with edition 2024 support.
- Node.js 22.6+ (24+ recommended, for native TypeScript type stripping) when
  running repository `.ts` scripts or `tools/tsx2rs` tests.
- macOS for running native platform tests and the interactive gallery. Headless
  tests run anywhere `nsh` runs.

## Development commands

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace

(cd gallery && nsh check)
(cd gallery && nsh test)  # headless
(cd gallery && ../scripts/native.sh nsh test --target macos)
node scripts/test-composer-drop.ts  # native file access after a drop
(cd gallery && ../scripts/native.sh nsh run)  # interactive gallery

# Benchmarks and scroll checks (native runs serialize via scripts/native.sh)
(cd bench && ../scripts/native.sh nsh test --target macos)
(cd spike/scroll && nsh test)
(cd spike/scroll && ../../scripts/native.sh nsh test --target macos)
```

For targeted iOS simulator suites, follow the Xcode and simulator setup in
[docs/porting.md](docs/porting.md), then run `node scripts/test-ios.ts`.
Headless phone fixtures are not a substitute for simulator or device
verification.

### Maintainer generator scripts

The generator scripts below are for maintainers syncing against an `agentui`
checkout (defaulting to a sibling `../agentui` directory, or pass a path as the
first argument):

```sh
node scripts/theme.ts [path/to/agentui]   # regenerates theme.json and Rust theme tokens
node scripts/icons.ts [path/to/agentui]   # regenerates icons.rs (requires @hugeicons/core-free-icons in agentui's node_modules)
node scripts/index.ts                     # regenerates gallery adapters, page index, and parity.json
```

See [docs/porting.md](docs/porting.md) and
[docs/porting-rust.md](docs/porting-rust.md) for porting rules.

## License

MIT, see [LICENSE](LICENSE). Third-party licenses and copyright notices
(Hugeicons Free Icons, shadcn/ui, uqr / Project Nayuki QR, and agentui) are
listed in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
