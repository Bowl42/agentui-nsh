// React's hooks and the run-once scheme each compiles to. A React component
// runs again on every render; an nsh component runs once and binds signals.
// The scheme: state becomes signals, everything the body derives from props
// and state becomes closures (or memos) read where they are used, effects
// track exactly their deps, and the returned JSX becomes bindings. See
// rules.md for when this is sound.
import type { HookRule } from "./pack.ts";

export const reactHooks: Record<string, HookRule> = {
  useState: { scheme: "signal", sound: true, note: "value reads become `.get()`, the setter `.set` or `.update` for a function argument" },
  useReducer: { scheme: "signal+reducer", sound: true, note: "a signal and a dispatch closure calling the reducer in `update`" },
  useMemo: { scheme: "memo", sound: true, note: "computed (or a closure when cheap); the deps array is dropped, reads are tracked; sound when deps are exhaustive" },
  useCallback: { scheme: "closure", sound: true, note: "a plain closure reading accessors at call time: React's latest-render values" },
  useEffect: { scheme: "effect-on-deps", sound: true, note: "effect that reads its deps, runs its body untracked, and returns its cleanup to `cleanup`" },
  useLayoutEffect: { scheme: "effect-on-deps", sound: true, note: "as useEffect: nsh's effects run after the pass's elements exist; DOM measurement inside is a blocker" },
  useInsertionEffect: { scheme: "drop", sound: false, note: "style injection: no equivalent" },
  useRef: { scheme: "ref", sound: true, note: "an element ref when given to `ref=`; else a non-reactive cell (StoredValue); reading `.current` in render is a blocker" },
  useImperativeHandle: { scheme: "component-ref", sound: false, note: "a component ref API (`#[methods]`): hand-written" },
  useContext: { scheme: "use-context", sound: true, note: "use_context::<T>() in the body; a provided value that changes must be a signal" },
  use: { scheme: "use-context", sound: false, note: "`use(promise)` suspends: no equivalent; `use(Context)` as useContext" },
  useId: { scheme: "id", sound: true, note: "an id made once (accessibility relations are props in nsh, ids are rarely needed)" },
  useSyncExternalStore: { scheme: "external-signal", sound: false, note: "a signal fed by the store's subscription in an effect, or the nsh environment accessor it reads (window size, color scheme)" },
  useTransition: { scheme: "drop-transition", sound: true, note: "isPending is false, startTransition runs its function" },
  useDeferredValue: { scheme: "identity", sound: true, note: "the value itself" },
  useDebugValue: { scheme: "drop", sound: true },
  useOptimistic: { scheme: "signal", sound: false, note: "optimistic state: hand-written" },
  useActionState: { scheme: "signal", sound: false, note: "form actions: hand-written" },
  useEffectEvent: { scheme: "closure", sound: true, note: "a closure reading accessors at call time" },
};

/** React's APIs that are not hooks and how they lower. */
export const reactApis: Record<string, { scheme: string; sound: boolean; note?: string }> = {
  forwardRef: { scheme: "unwrap", sound: true, note: "the inner function is the component; the ref is an element_ref prop" },
  memo: { scheme: "unwrap", sound: true, note: "components run once: nothing to memoize" },
  createContext: { scheme: "context", sound: true, note: "a context type; Provider value → provide_context" },
  createPortal: { scheme: "overlay", sound: true, note: "an Overlay element, or the primitive's own layer" },
  cloneElement: { scheme: "none", sound: false, note: "elements are not values to clone in nsh: hand-written" },
  isValidElement: { scheme: "none", sound: false },
  Children: { scheme: "none", sound: false, note: "children are not inspectable in nsh" },
  Fragment: { scheme: "fragment", sound: true },
  startTransition: { scheme: "call", sound: true },
  flushSync: { scheme: "batch", sound: true, note: "writes are applied at once in nsh" },
  lazy: { scheme: "none", sound: false },
  Suspense: { scheme: "none", sound: false },
};
