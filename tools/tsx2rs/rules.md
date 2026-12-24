# tsx2rs rules: React TSX → nsh Rust

Compiler rules for lowering `agentui` React TSX components to Rust on
`nsh-core` and `nsh-base`. The tool is organized into three layers:

| Layer | Location | Responsibility |
| --- | --- | --- |
| Core: React → nsh | `src/core/` | Program loading, IR, hook lowering, JSX tree, TS→Rust types, blocker classification, overrides, and Rust code generation |
| shadcn/ui pack | `src/packs/shadcn/` | Tailwind tokens → typed styles (`tailwind.ts`, `lower.ts`, `nsh-styles.json`), `cva`, `cn`, Radix/base-ui primitives and DOM tags → `nsh-base` elements (`pack.json`, `elements.json`) |
| agentui pack | `src/packs/agentui/` | Hugeicons, `agentui` hooks, `@utility` classes, custom variants/theme tokens (`pack.json`), API shapes (`api.json`), lowering rules (`lowering.json`), and generation targets (`generate.json`) |

Packs are data-first (`*.json`), with code only where declarative data cannot
express a rule.

## 1. Re-render to run-once compilation scheme

A React component re-executes `render(props, state) -> tree` on every update.
An `nsh` component runs once and binds reactive expressions:

1. **Reactive roots.** Props (`Prop<T>`, read with `.get()` inside bindings),
   `useState` values (`signal`), `useContext` values, and project hook outputs
   (compiled as functions returning signals and closures).
2. **Derivations.** A body binding `const x = f(roots...)` becomes
   `let x = move || f(...)`, transitively. `useMemo` lowers to `computed`.
   Locals are classified in IR as `derived`, `static`, `element`, `handler`, or
   `mutable`.
3. **Render-time `let` bindings.** `let content; if (a) content = <X/> else ...`
   lowers to a single closure over its branches.
4. **Writes.** `setX(v)` → `x.set(v)`; `setX(prev => f(prev))` →
   `{ let prev = x.get_untracked(); x.set(f(prev)) }`. State structs derive
   `Clone + PartialEq` so equal writes do not notify subscribers.
5. **Effects.** `useEffect(f, [a, b])` and `useLayoutEffect` lower to
   `effect(move || { (a(), b()); untracked(|| body) })` with returned cleanups
   registered via `cleanup(..)`. Empty deps `[]` run once with unmount cleanup.
6. **Refs.** `useRef` attached to `ref=` lowers to `element_ref()`; other refs
   lower to non-reactive cells. Reading `ref.current` during render is an
   override blocker.
7. **Other hooks.** `useCallback` and `useEffectEvent` become closures; `useId`
   creates an id once; `useContext` lowers to `use_context`; known
   `useSyncExternalStore` stores map to environment signals (`color_scheme()`,
   `reduce_motion()`, `idiom()`).
8. **The tree.** Built once. Conditional JSX (`cond ? a : b`, `a && b`) lowers
   to `when(..).otherwise(..)` (or `dynamic`); keyed `.map(...)` lowers to
   `each(list, key, row)`.
9. **Early returns.** Guard returns (`if (!x) return null`) wrap the remaining
   body in `when`/`dynamic` and narrow guarded options below the check.
10. **State set during render.** React's previous-value pattern lowers to an
    effect writing signals untracked inside a `batch`.
11. **Remount keys.** `key={id}` outside a list lowers to `dynamic` reading `id`.

### Hook mapping

| Hook | Lowering | Notes |
| --- | --- | --- |
| `useState` | `signal` | Always sound |
| `useRef` | `element_ref()` / cell | Sound when not read during render |
| `useEffect` / `useLayoutEffect` | `effect` + `cleanup` | Sound when body has no DOM blocker |
| `useContext` | `use_context` | Provided value uses a signal/memo when reactive |
| `useCallback` / `useEffectEvent` | closure | Always sound |
| `useMemo` | `computed` or closure | Depends on exhaustive deps |
| `useId` | one-time id | Always sound |
| `useSyncExternalStore` | environment signal | For pack-recognized stores |
| `useImperativeHandle` | hand-written `#[methods]` | Override boundary |
| `useDeferredValue` | pass-through | Always sound |
| `useReducer` | `signal` + dispatch | Always sound |

## 2. Props, events, and component API

- **Props struct.** Declared props become `Prop<T>` fields on a `#[derive(Props)]`
  struct; defaults become `#[prop(default = ...)]`; optional props become
  `Option<T>`.
- **Inherited host props.** From `...rest`, only supported `nsh` props survive
  (`aria-label` → `accessibility_label`, `role`, `id`/`testID`, `disabled`,
  `title` → tooltip). Styling-only `data-*` attributes are resolved into class
  conditions and dropped.
- **Events.** Lower to `#[derive(Event)]` enums emitted via `cx.emit(..)`
  (`onClick` → `Press`, `onChange` → value event, `onOpenChange`/`onValueChange`/
  `onSelect` keep their names). Testing whether a callback prop was passed
  lowers to an explicit boolean flag (e.g., `pressable`).
- **Children and slots.** `children` → `Prop<Children>` (or `Prop<SharedString>`
  for string children); `ReactNode` props → `Prop<Option<Slot>>`; render
  functions → `Renderer<T>`.
- **`cva` and `cn`.** `cva` lowers to `#[derive(PropEnum)]` enums with
  `#[default]` and per-property `match` methods. `cn(...)` lowers to a typed
  style chain with conditional `style_with` branches.
- **Polymorphic elements.** Base-ui `useRender` (`render` prop) and Radix
  `asChild` (`Slot`) lower to explicit branches chosen by props (`href` → link,
  `pressable` → button, else view).

## 3. Type mapping

| TypeScript | Rust |
| --- | --- |
| `string` | `SharedString` |
| `number` | `f64` (`f32` for lengths/opacity, `usize` for indices/counts) |
| `boolean` | `bool` |
| `T \| undefined` / optional | `Option<T>` |
| String literal union `"a" \| "b"` | `PropEnum` (variants in written order) |
| Discriminated / general union | Rust `enum` |
| `(a: A) => R` | `Callback` / `Event` / `crate::func::Func` |
| `(a: A) => ReactNode` | `Renderer<A>` |
| `ReactNode` / `JSX.Element` | `Children`, `Slot`, or `crate::node::Content` |
| `T[]` / `readonly T[]` | `Vec<T>` |
| `Record<string, V>` / `Map` / `Set` | `HashMap` / `HashSet` |
| Object types / `Partial<T>` | `JsObject` structs |
| `Promise<T>` | `async` task / `crate::answer::Reply` |
| `Ref<T>` | `ElementRef` |

DOM types (`HTMLElement`, `File`), opaque library types, inline `CSSProperties`,
`any`/`unknown`, and recursive JSON remain unresolved and mark an override or
`todo!()`.

## 4. Primitives → `nsh-base`

`src/packs/shadcn/pack.json` and `elements.json` map base-ui/Radix parts and
DOM tags using four strategies:

- **element:** 1-to-1 mapping (`MenuItem` → `nsh_base::menu_item()`, `button` →
  `nsh_base::button()`, `a` → `nsh_base::link()`, `div` → `view()`).
- **merge:** fold multi-part wrappers into a single `nsh-base` element (e.g.,
  `Tooltip`, `Popover`, `Dialog`, `AlertDialog`, `Sheet`, `Drawer`, `Menu`).
- **drop:** remove wrapper-only primitives while keeping children (`Portal`,
  `Provider`, indicators).
- **manual:** components without a direct `nsh-base` primitive (implemented via
  hand-written runtime helpers or overrides).

## 5. Classes

Typed Tailwind utilities lower to `nsh_core::element::Styled` calls validated
against `nsh-styles.json` (generated by `tools/tsx2rs/scripts/nsh-styles.ts`). CSS-only
constructs follow fixed rules:

- **Arbitrary child selectors** (`[&_svg]:size-4`, `*:`, `[a]:`): moved onto
  known child elements; arbitrary caller `children` require an override or
  context.
- **`data-*` / `aria-*` variants:** map to `nsh-base` state methods
  (`.expanded`, `.selected`, `.disabled_style`) or `style_with` conditions.
- **`group-data-*` / `has-*` / `peer-*`:** tracked via group memos, prop checks,
  or `crate::has` / `crate::slot` / `crate::siblings` / `crate::places` helpers.
- **Media & breakpoints** (`sm:`, `max-sm:`, `motion-reduce:`, `pointer-coarse:`,
  `rtl:`): lower to `platform::idiom()` (never window width), `reduce_motion()`,
  and layout direction.
- **Pseudo-elements** (`before:`, `after:`): become real child views or
  `hit_slop` (`placeholder:` becomes an input prop).
- **Container queries** (`@md/x:`): read `on_layout` width from a signal.
- **Fallback:** valid `nsh` classes without a typed builder call may stay on
  `.app_class(...)`.

## 6. DOM APIs and override boundary

DOM uses are partitioned into rule-lowered APIs vs. overrides:

- **Rule-lowered:** event fields (`key`, `target.value`), timers (`set_timeout`,
  `set_interval`), key listeners (`on_key_with`), `ResizeObserver` (`on_layout`),
  focus (`ElementRef::focus`), clipboard (`set_clipboard`), and environment
  queries (`window_size()`, `color_scheme()`, `reduce_motion()`, `idiom()`).
- **Override boundary:** synchronous DOM tree traversal (`querySelector`,
  `closest`), synchronous measurement (`getBoundingClientRect`, `getComputedStyle`),
  imperative scroll control, native selection ranges, canvas/media/PDF engines,
  `React.Children`/`cloneElement`/`isValidElement`, `useImperativeHandle`,
  `ref.current` read during render, and unported third-party JS libraries
  (Lexical, Shiki, Streamdown, TanStack Virtual).

## 7. Overrides

Hand-written Rust overrides live beside generated modules in
`crates/agentui/src/` and carry a header pinning the `agentui` declaration hash:

```rust
// tsx2rs-override: src/components/ui/tooltip.tsx#TooltipContent
// source-sha256: <sha256>
// source-rev: <agentui-rev>
```

`node tools/tsx2rs/src/cli.ts overrides` checks every override against the
current `agentui` checkout and reports `current`, `stale`, `orphaned`, or
`missing` entries. `src/core/rust/hand.ts` reads Rust props, events, enums,
structs, and hooks from hand-written modules so generated modules can call them.

## 8. Backend lowering rules

`src/core/rust/` generates Rust modules driven by `Target`
(`src/packs/agentui/target.ts`), `api.json`, `lowering.json`, and
`generate.json`:

- **API policy:** Match `agentui`'s look (tokens, styles, variants) and
  observable interaction (states, keyboard, focus, accessibility). Use the
  lowest-overhead idiomatic `nsh` API shape (for example, trigger-held popups,
  dialogs, sheets, drawers, tooltips, and menus so closed overlays mount zero
  content nodes).
- **Labels:** Label records compile to a `JsObject` struct with `Default`
  values; function labels use `crate::func::Func`. Partial overrides merge via
  `Partial<X>Labels::merged`.
- **Awaited callbacks:** Async callback props lower to `Event` variants carrying
  `crate::answer::Reply<T>`; the component spawns a task awaiting `Replied<T>`.
- **Statement-built lists:** Imperative `parts.push(<X />)` loops lower to a
  `computed` `Vec<(crate::keyed::Key, Enum)>` rendered with `each`.
- **Slots and node contexts:** Conditional JSX passed into another component's
  slots uses `crate::node::{Node, Nodes, Target, Content}`.
- **HTML forms:** `<form onSubmit>` provides `crate::form`; Return in single-line
  inputs and `type="submit"` buttons submit the enclosing or `form=`-referenced
  form.
- **Regular expressions:** Module regexes lower to `crate::js::Pattern` with
  UTF-16 index/length semantics via `crate::js`.
- **Fixtures and tests:** Generic lowering rules are tested against self-contained
  React fixtures under `tools/tsx2rs/test/fixtures/react` (`node --test test/*.test.ts`
  and `cli.ts fixtures` → `crates/agentui/src/fixtures/`).
