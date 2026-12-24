// The typed intermediate representation the front end writes per file, as
// JSON. It records what each construct is and how the back end is meant to
// lower it; anything the front end cannot place is an `UnknownIR` with its
// source text, so the back end emits `todo!()` with that text as a comment.

export interface Loc {
  line: number;
  end: number;
}

/** A Rust type proposed for a TS type, or why there is none. */
export interface RustType {
  rust: string;
  /** Set when the type has no sound mapping: the reason. */
  unresolved?: string;
  /** Extra items to emit (an enum for a literal union, a struct for an object). */
  /** `literals`: an enum's TS string literals, member by member. */
  defines?: { kind: "enum" | "struct"; name: string; members: string[]; literals?: string[] }[];
  /** A struct's members' own types (an enum a field is), for code that reads its fields. */
  nested?: { kind: "enum" | "struct"; name: string; members: string[]; literals?: string[] }[];
}

export interface UnknownIR {
  what: string;
  text: string;
  loc: Loc;
}

export interface ImportIR {
  module: string;
  /** The pack category of the module: "react", "primitive", "icons", "class-helper", "local", ... */
  category: string;
  names: string[];
  typeOnly: boolean;
}

export interface PropIR {
  name: string;
  ts: string;
  type: RustType;
  optional: boolean;
  /** Its default, from a destructuring default or `defaultVariants`. */
  default?: string;
  /** value, callback, slot (an element), render (a function returning one), class, style, ref, children. */
  role: "value" | "callback" | "slot" | "render" | "class" | "style" | "ref" | "children";
  /** Comes from a spread type (`React.ComponentProps<"div">`): passed through, not declared. */
  inherited?: string;
  /** Required, but its type takes `undefined` (`status: Status | undefined`). */
  undefinable?: boolean;
  /** The name the body reads it by, where the destructuring renames it (`labels: labelsProp`). */
  local?: string;
}

/** How a hook call compiles to the run-once model, and whether that is sound here. */
export interface HookUseIR {
  hook: string;
  /** `useRender(..)` bound to a name: the element it renders (as a returned `useRender` is). */
  jsx?: JsxIR;
  /** Where it comes from: "react", a module, or "local" for the file's own. */
  from: string;
  /** Names it binds (`[open, setOpen]`, `ref`). */
  binds: string[];
  /** The deps array's names: null without one, [] for an empty one. */
  deps: string[] | null;
  scheme: string;
  sound: boolean;
  /** Why it is not sound, or what the back end must take care of. */
  note?: string;
  /** Its arguments' full source texts (the initial value, the callback, the deps). */
  args?: string[];
  /** The bound names' types (a ref's: its `current`'s), for the back end's expressions. */
  types?: Record<string, RustType & { ts: string }>;
  /** An object pattern it is destructured by (`{ phone, book: wide }`). */
  pattern?: string;
  loc: Loc;
}

/** A body-level `const` of a component that is not a hook. */
export interface LocalIR {
  name: string;
  /** derived: reads reactive values (a closure or computed); static: set once; element: JSX; handler: a function; mutable: a `let`. */
  form: "derived" | "static" | "element" | "handler" | "mutable";
  /** The reactive names it reads. */
  reads: string[];
  text: string;
  /** The initializer's full source text (a function declaration's whole text). */
  init?: string;
  /** Its type, for the back end's expressions. */
  type?: RustType & { ts: string };
  /** A destructuring's pattern (`{ a, b: c }`), its bound names' types and its value's type. */
  pattern?: string;
  types?: Record<string, RustType & { ts: string }>;
  initType?: RustType & { ts: string };
  /** An element local's JSX (`menu && <ViewerMenu/>`), placed where a child names the local. */
  jsx?: JsxIR;
  loc: Loc;
}

export type ClassIR =
  | { k: "lit"; v: string }
  | { k: "cn"; fn: string; args: ClassIR[] }
  | { k: "cond"; test: string; then: ClassIR; else?: ClassIR }
  | { k: "variants"; fn: string; args: string }
  | { k: "map"; map: string; key: string }
  | { k: "tpl"; parts: ClassIR[] }
  | { k: "ref"; name: string }
  | { k: "dyn"; text: string };

export interface AttrIR {
  name: string;
  /** literal: a constant; reactive: reads reactive values; static: an expression set once. */
  form: "literal" | "static" | "reactive" | "handler" | "class" | "style" | "spread" | "ref" | "data" | "aria" | "key" | "render" | "hint";
  value?: string;
  class?: ClassIR;
  /** The value is a string literal's text (`role="status"`), not an expression. */
  str?: boolean;
  /** A `render` attribute holding JSX (`render={<Button />}`): the element, with the children of
   * the element it is on merged into it (base-ui's render composition, done at compile time). */
  jsx?: JsxIR;
  /** A library's class map (`classNames={{ root: cn(..), day: cn(..) }}`, react-day-picker's style
   * hooks): each key's classes. */
  classes?: Record<string, ClassIR>;
}

export type JsxIR =
  | {
      k: "el";
      tag: string;
      /** host: a DOM tag; component: the project's; primitive: a pack's primitive; external: another library's. */
      tagKind: "host" | "component" | "primitive" | "external" | "fragment" | "provider" | "dynamic";
      module?: string;
      /** The pack rule that lowers it (a primitive's nsh element). */
      rule?: string;
      attrs: AttrIR[];
      children: JsxIR[];
      loc: Loc;
    }
  | { k: "text"; v: string }
  | {
      k: "expr";
      /** value/reactive: a child expression; cond/and/or: control flow; map: a list; children: props.children; call: a render call. */
      form: "value" | "reactive" | "cond" | "and" | "or" | "map" | "children" | "call" | "unknown";
      text: string;
      then?: JsxIR;
      else?: JsxIR;
      body?: JsxIR;
      key?: string;
      /** A map's callback parameters (`item`, `index`). */
      params?: string[];
      loc: Loc;
    };

export interface ReturnIR {
  /** The condition of an early return (`if (!x) return null`), none for the last. */
  when?: string;
  jsx: JsxIR | null;
  loc: Loc;
}

export interface ComponentIR {
  kind: "component";
  name: string;
  exported: boolean;
  loc: Loc;
  /** forwardRef / memo wrappers. */
  wrappers: string[];
  props: PropIR[];
  /** The `...rest` of the props, spread onto an element. */
  rest?: string;
  hooks: HookUseIR[];
  locals: LocalIR[];
  returns: ReturnIR[];
  /** Body statements that are none of the above (loops, mutation, effects in the body). */
  unknown: UnknownIR[];
  /** Reasons it cannot be compiled soundly (the override boundary). */
  blockers: Blocker[];
  /** A list of elements its render builds by statements (`parts.push(<X/>)`). */
  build?: BuildIR;
}

/**
 * The statements of a render that build lists of elements: from the first
 * list's declaration (`const parts: ReactNode[] = []`) to the statement
 * before the final return, which shows them (`{parts}`). The back end
 * computes the lists in a memo and shows each as keyed rows.
 */
export interface BuildIR {
  /** The lists of elements (`parts`). */
  lists: string[];
  /** The statements' source, as written. */
  source: string;
  /** The JSX the statements push or return, by its offset in `source`. */
  jsx: { at: number; jsx: JsxIR }[];
  loc: Loc;
}

export interface HookIR {
  kind: "hook";
  name: string;
  exported: boolean;
  loc: Loc;
  params: { name: string; ts: string; type: RustType }[];
  hooks: HookUseIR[];
  locals: LocalIR[];
  returns: string;
  unknown: UnknownIR[];
  blockers: Blocker[];
  /** Its one return's full source (none where it returns early). */
  source?: string;
  returnType?: RustType & { ts: string };
  /** The conditions of its `if (..) throw` guards (a context read outside its provider). */
  throws?: string[];
}

export interface VariantsIR {
  kind: "variants";
  name: string;
  fn: string;
  loc: Loc;
  base: string;
  variants: Record<string, Record<string, string>>;
  defaults: Record<string, string>;
  compound: string[];
}

export interface ConstIR {
  kind: "const";
  name: string;
  exported: boolean;
  loc: Loc;
  /** class: a class string; class-map: a record of class strings; value: anything else. */
  form: "class" | "class-map" | "value" | "context" | "mutable";
  ts: string;
  type: RustType;
  text: string;
  /** Its initializer's full source text. */
  init?: string;
  /** A React context (`createContext<T>(d)`): its value's type and its default's source. */
  context?: { value: RustType & { ts: string }; default: string };
}

export interface FunctionIR {
  kind: "function";
  name: string;
  exported: boolean;
  loc: Loc;
  params: { name: string; ts: string; type: RustType }[];
  returns: RustType;
  /** Language features it uses, for the inventory and the back end. */
  features: string[];
  /** Hooks used in a function that is neither a component nor a hook (a render helper). */
  hooks: HookUseIR[];
  blockers: Blocker[];
  /** Its source as an arrow function (`(a: T) => body`). */
  source?: string;
}

export interface TypeIR {
  kind: "type";
  name: string;
  exported: boolean;
  loc: Loc;
  ts: string;
  type: RustType;
}

export type DeclIR = ComponentIR | HookIR | VariantsIR | ConstIR | FunctionIR | TypeIR | ({ kind: "unknown" } & UnknownIR);

export interface Blocker {
  /** A stable key: "dom-measure", "render-phase-set-state", ... */
  key: string;
  /** "rule": a rule the compiler can add; "override": needs a hand-kept override. */
  severity: "rule" | "override";
  detail: string;
  loc: Loc;
  /** The function in the body it sits in (an effect, a handler), when it is not in render itself. */
  /** sha256 is of the unit's own text: a unit override is checked against it. */
  unit?: { label: string; loc: Loc; sha256: string };
}

export interface FileIR {
  file: string;
  /** sha256 of the source, which overrides are checked against. */
  sha256: string;
  lines: number;
  imports: ImportIR[];
  decls: DeclIR[];
  /**
   * Per top-level declaration: sha256 of its source and of the same file's
   * declarations it names (its variants, class maps, helpers), so an
   * override goes stale only when what it was written against changes.
   */
  declHashes: Record<string, string>;
  /** Components known by another name in the file (`MemoLine = React.memo(Line)`): that name → the
   * component's (as emitted). */
  aliases?: Record<string, string>;
  stats: { nodes: number; recognised: number; unknown: number; byKind: Record<string, number> };
}
