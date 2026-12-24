# Porting a component

How `agentui` components are ported to Native Shell (`nsh`). Read
[AGENTS.md](../AGENTS.md) for repository standards and
[porting-rust.md](porting-rust.md) for the Rust implementation conventions.

## Layout

| `agentui` source | Here |
| --- | --- |
| `src/components/ui/<name>.tsx` (`registry:ui`) | `crates/agentui/src/ui/<name_snake>.rs` |
| `src/components/<name>.tsx`, `agent-app/` (`registry:component`, `registry:block`) | `crates/agentui/src/components/<name_snake>.rs` |
| `src/hooks/use-*.ts`, `src/lib/*` | `crates/agentui/src/<name_snake>.rs` or area modules (`conversation/`, `shell/`, `viewers/`) |
| Story / visual states | `gallery/pages/<name>.tsx` |
| Behavioral test | `gallery/tests/<name>.test.tsx`, `crates/agentui/tests/*.rs` |
| Parity record | `parity/<name>.json` |

Generated files:

- `node scripts/index.ts` generates `gallery/ui.ts`, `gallery/components.ts`,
  `gallery/pages/index.ts`, and `parity.json`.
- `node scripts/icons.ts [path/to/agentui]` (maintainer-only) generates
  `crates/agentui/src/icons.rs`. Extra icons go in `scripts/icons.extra`.
- `node scripts/theme.ts [path/to/agentui]` (maintainer-only) generates
  `theme.json`, the app copies, and `crates/agentui/src/theme/tokens.rs`.

## How a component is built

- **Behavior from `nsh-base`.** Each `ui` control wraps the `nsh-base` element
  that owns its behavior (`Select` wraps `Select`, `Dialog` wraps `Dialog`, a
  menu wraps `Menu`). Never rebuild a standard control from a pressable `View`.
  Consult <https://nsh.dev/llms.txt> and `.nsh/types/nsh/base.d.ts`.
- **Look from `agentui`.** Match `agentui`'s tokens, spacing, radius, sizes,
  and states. Express CSS constructs that `nsh` does not support (`has-*`,
  `in-data-*`, `[&_svg]`, `aria-*`, pseudo-elements) using element state
  methods, contexts, or props.
- **Tokens only.** Colors come from theme tokens (`bg-muted`,
  `text-subtle-foreground`, `border-field`, `bg-secondary-hover`). Radii come
  from the `radius-*` ladder (`radius-xs` … `radius-2xl`, `radius-composer`).
  Text uses `ui::text()` with `TextSize`/`TextTone` (numeric tokens so reading
  text can scale). Shadows, durations, and easing curves come from
  `crates/agentui/src/theme/tokens.rs`.
- **Icons** use `ui::icon()` (`IconName`), never literal characters.
- **A limited API.** Expose props that vary by meaning (`variant`, `size`,
  states, content slots, events). Keep layout styling on the root. Mirror
  `agentui`'s prop names where they fit `nsh`; omit React- or DOM-only props.
- **Reactivity.** Components run once: read props inside reactive closures,
  use `signal`/`computed`/`effect`, and use `when`/`each` for conditional and
  keyed content.
- **Labels.** Keep `agentui`'s `labels` keys and meanings with English defaults.
- **Accessibility.** Preserve roles, accessible names, keyboard navigation,
  focus return, and at least 44pt touch targets (`hit_slop`).
- **Platforms.** Choose mobile vs. desktop behavior by `platform.idiom`, never
  window width. Keep components portable to iOS while macOS remains the
  verified native platform.

## Show it and test it

- Add a gallery page (`gallery/pages/<name>.tsx`) showing variants, sizes, and
  states with synthetic sample data; check both light and dark modes.
- Add behavioral tests (`gallery/tests/<name>.test.tsx` and/or
  `crates/agentui/tests/*.rs`) covering interactions, keyboard/focus, and
  accessible names.
- Run from `gallery/`: `nsh check`, `nsh test` (headless), and
  `../scripts/native.sh nsh test --target macos` for layout or scrolling checks.
- Wrap every command that opens native windows (`nsh test --target macos|ios`,
  `bench/`, captures) in `scripts/native.sh` so concurrent sessions serialize
  focus, clipboard, and keyboard access. Headless runs need no lock.
- Benchmarks live in `bench/` and are kept separate from the gallery suite.
- Ensure `nsh check` and `nsh test` emit no unknown-class or theme warnings.

## Parity records

Each component has a file in `parity/<name>.json` (`node scripts/index.ts`
aggregates them into `parity.json`; never edit `parity.json` by hand). It
records the `agentui` source file, overall `status` (`ported`, `partial`,
`not-yet`), Rust status (`rust.status`), behavioral test evidence, and explicit
differences with reasons.

- `"Same"` means the same observable behavior, not identical pixels.
- Every story not covered by a test has a status: `todo` (remaining port work),
  `gap` (a concrete `nsh` or test-driver limitation), or `not-planned` (not
  used by `agentui`'s own components). Unfinished port work is never labelled
  an `nsh` gap.

## Formatting and data rules

- Rust: `cargo fmt --all` and `cargo clippy --workspace --all-targets -- -D warnings`.
- TSX fixtures/tests: Prettier (`.prettierrc.json`, width 120). Do not edit or
  format generated `gallery/ui.ts` or `gallery/components.ts`.
- Sample data must be synthetic (`acme`, `example.com`, `sam`, `~/code/app`,
  `linux-box`).
- English throughout the repository.

## Running on the iOS simulator

Install Xcode and an iOS simulator runtime. If `xcode-select -p` points to
Command Line Tools, pass `DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer`
instead of changing the global selection. `xcrun simctl list devices available`
lists available simulators; `nsh` installs its iOS host on first use.

Native iOS uses the device's real viewport, safe areas, and keyboard. Do not
pass `width`, `height`, or `modules` mocks to `open`; those reject on iOS.
Geometry suites share `openPhoneGeometry`, which reads actual window and
safe-area metrics from a fixture probe.

Run the targeted iOS simulator suites from the repository root:

```sh
DEVELOPER_DIR=/Applications/Xcode.app/Contents/Developer node scripts/test-ios.ts
```

You may pass `--device "<simulator name>"` or `--filter <pattern>`. The runner
acquires `scripts/native.sh` for each suite and cleans up its temporary file on
exit. See nsh's [iOS guide](https://nsh.dev/docs/ios.md) and
[native testing reference](https://nsh.dev/docs/testing-and-trace.md).
