// The back end: FileIR → one Rust module (docs/porting-rust.md). Generic over
// React; what a library family knows (its primitives' nsh elements, its class
// lowering, its theme) comes from a `Target`. Whatever it cannot lower
// becomes `todo!()` with the TS source in a comment above it, and is counted.
import type { AttrIR, ClassIR, ComponentIR, FileIR, HookUseIR, JsxIR, LocalIR, PropIR, VariantsIR } from "../ir.ts";
import { pascal, rustIdent, snake } from "../types.ts";
import { ts } from "../ts.ts";
import type { Call, Lowered } from "../../packs/shadcn/lower.ts";
import { splitVariants } from "../../packs/shadcn/tailwind.ts";
import { cond, literal, type Scope, Todo } from "./expr.ts";
import { Build } from "./build.ts";
import { lowerBody } from "./hooks.ts";

/** A gap's placeholder statement: panics with `todo!()` where the gap is, as `if true` so the code
 * after it stays reachable to the compiler (no `unreachable_code`, captures read, no lint allows). */
export function todoPlaceholder(what: string): string {
  return `if true {\ntodo!("tsx2rs: ${what.replace(/"/g, "'")}");\n}`;
}
import { labelsItem, labelsOf, type LabelsDef, setLabelsImports } from "./labels.ts";
import { type Accessor, fnOf, fnType, optionalFnField, unparenArg, guardNarrows, isCopy, jsType, type Name, narrowed, optOf, parse, rustField, truthNarrows, Tx, type TxScope, truthy, vecOf } from "./stmt.ts";
import { nest, styleChain, type StylePart, type ValueWriter, type VariantCall, writeCall } from "./style.ts";
import { nativeToast } from "./area-shell-toast.ts";

/** How one primitive or DOM tag lowers. */
export interface ElementRule {
  /** The Rust constructor (`view()`, `nsh_base::button()`). */
  rust: string;
  /** Props a `{...props}` spread onto it passes on: React prop → the component's prop (its nsh name and Rust type) and the element's method. */
  forward?: Record<
    string,
    {
      name: string;
      rust?: string;
      event?: string;
      method: string;
      doc: string;
      show?: string;
      also?: { method: string; show: string }[];
      arg?: { name: string; rust: string; argType: string; from: string };
      /** It submits the form around the element first (HTML's implicit submission: crate::form). */
      form?: boolean;
      /** Statement run before emitting the event (closing an enclosing shared popup). */
      before?: string;
      /** Its default, when not the type's (`"default"` for `#[prop(default)]`). */
      default?: string;
    }
  >;
  /** Values it shows and reports, controlled or not: React's value/default/callback props, nsh's
   * method and handler (`checked`/`defaultChecked`/`onCheckedChange` → `.checked(..)`, `.on_change(..)`).
   * `show` and `from` convert between the prop's type and the element's (`$` is the value). */
  controlled?: { value: string; default: string; event: string; variant: string; arg: string; rust: string; doc: string; method: string; handler: string; argType: string; from: string; show?: string }[];
  /** A multi-part primitive's anchor: the Root provides it (a context of an ElementRef), the
   * Trigger carries it, the Positioner is an overlay placed against it (base-ui's model). */
  anchor?: "provide" | "host" | "overlay";
  /** No element of its own: its children (a Portal, a Provider). */
  transparent?: boolean;
  /** Attribute values converted for the element's method (`$` is the value: `px($)`). */
  convert?: Record<string, string>;
  /** Attribute values mapped through a table to the element's (`side="top"` → `Placement::Top`). */
  maps?: Record<string, Record<string, string>>;
  /** Rendered only while the component's controlled value of that name holds (base-ui's Indicator). */
  showWhen?: string;
  /** Made once and hidden while that value does not hold (a tab's panel: its children are placed once). */
  hiddenUnless?: string;
  /** Omitted with its children (a part nsh's element draws itself). */
  omit?: boolean;
  /** It places text runs of its children in text nodes, as a view does. */
  textRuns?: boolean;
  /** Class tokens it reads as others (`align-middle` → `justify-center` in a table cell). */
  classes?: Record<string, string>;
  /** What its constructor needs imported. */
  uses?: string[];
  /** Calls it always gets (`.accessible(false)`). */
  calls?: string[];
  /** Its data attributes as conditions on the component's props: `data-horizontal` → `orientation == horizontal`. */
  data?: Record<string, { prop: string; is: string }>;
  /** Attributes the element takes as a prop: TS name → Rust method. */
  props?: Record<string, string>;
  /** Attributes it consumes without a call (they only drive `data`). */
  consumes?: string[];
  /** Whether it takes children (default true). */
  children?: boolean;
  /** The attribute naming its icon (`icon={Copy01Icon}`), for an icon element. */
  iconAttr?: string;
  /** false: never the target's text element, even with text classes. */
  text?: boolean;
  /** HTML's label (`crate::label`): `htmlFor` names and activates the control with that id, else
   * the control inside it; `peer-disabled:` is that control's disabled state. */
  label?: boolean;
  /** A control a Label names by its `id`. What a label press does: `next`, the controlled value
   * it asks for (`$` is the value); `select`, a group member asks to be checked; `focus`, it takes
   * the keyboard focus. */
  labelled?: { next?: string; select?: boolean; focus?: boolean };
  /** A value a group keeps (controlled or its own) and provides its members (base-ui's RadioGroup). */
  group?: { value: string; default: string; event: string; variant: string; arg: string; rust: string; doc: string };
  /** An open state its parts' `group-aria-expanded/x:` classes read (nsh-base keeps its own private):
   * `values`, the root of a list of open values (a context of them); `item`, an item open while
   * the list holds its `value` (a context of that, for the elements inside it). */
  expanded?: "values" | "item";
  /** A group member: checked while its group's value is its own `value` prop; a press selects it. */
  member?: { value: string; doc: string; show?: string; handler?: string; method?: string };
  /** Shared context when a group and its members can come from different modules. */
  groupContext?: string;
  /** React's `ref` forwarded to it is the component's methods: this type's (`#[methods]`), made
   * with the element's ref, its focus and how to empty its controlled value. */
  methods?: string;
  /** base-ui's popups on `crate::popup`: the Root owns the open state, the Trigger (or hover
   * trigger) is the press target carrying the anchor, the Positioner an overlay shown while open
   * (a hint, hover-opened). */
  popup?: "root" | "trigger" | "hover-trigger" | "positioner" | "hint" | "menu-trigger" | "menu" | "sub-trigger" | "modal" | "backdrop" | "modal-popup" | "close";
  /** HTML's fieldset named by its legend: `fieldset` gives a name its `legend` sets (crate::label). */
  legend?: "fieldset" | "legend";
  /** A modal popup's kind (base-ui's AlertDialog): no press outside closes it, an alert dialog to screen readers. */
  alert?: boolean;
  /** A popup root's extra parts: a hover card's delays and pointer, a submenu's row. */
  rootKind?: "hover" | "sub";
  /** A menu's Popup: its classes are the menu's (this method's) class string, its children the menu's items. */
  menuPopup?: string;
  /** A menu item whose indicator part is its nsh-base item's `indicator`, the element around it its classes. */
  indicatorHost?: boolean;
  /** A menu item's indicator (base-ui's ItemIndicator). */
  indicator?: boolean;
  /** A popup's Title or Description: its text names (describes) the popup's dialog
   * (`crate::popup::naming`); a `text` prop, string children through the TSX face. */
  naming?: "title" | "description";
  /** Its text is a `text` prop (string children, through the TSX face), shown in place of its
   * children: a part another component of its popup makes (a submenu's row). */
  textProp?: boolean;
  /** An nsh-base element whose parts take class strings: its own classes (`self`) and its children
   * parts' (by element key) → the method of each part's classes (`track_class`, `thumb_class`). */
  parts?: Record<string, string>;
}

/** The target's text element: what a host tag holding only text, styled with text classes, becomes. */
export interface TextRule {
  ctor: string;
  uses: string[];
  /** Host tags that may become it. */
  tags: string[];
  /** Style methods that are text styles. */
  methods: string[];
  /** A text style call as a prop of the text element (`.size(TextSize::Sm)`), "" to drop it, undefined to keep it as a style. */
  prop(call: Call): string | undefined;
  /** The type of its size prop (`TextSize`). */
  sizeType: string;
  /** The call that lets a `text_color` style show (`.tone(TextTone::Inherit)`). */
  inheritTone: string;
}

/** A React file's Rust API where it differs from its composition (the agentui pack's api.json). */
export interface FileApi {
  /** Components not generated. */
  drop?: string[];
  /** Lists that are unbounded (a terminal's lines, a log): component → the lists' source text,
   * nsh's virtualized list. */
  virtual?: Record<string, string[]>;
  /** A component made from one of the file's parts (`from`) under its name. */
  components?: Record<string, ComponentApi>;
  /** Sibling classes (`not-last:`): the owner around the parts, which counts them (crate::siblings). */
  siblings?: { owner: string; parts: string[] };
  /** Callback props whose presence the code tests (`onX !== undefined`) → the flag prop that says
   * so (a component cannot tell whether TSX listens): the TSX face sets it. */
  given?: Record<string, string>;
  /** Test ids of a component's own parts, for automation (the TSX library's `<testID>:disc`):
   * component → the part's slot → its suffix. Port-only. */
  partIds?: Record<string, Record<string, string>>;
  /** Units an area has not lowered yet: component → its hooks (`useLayoutEffect`, `useEffect#2`),
   * left out and reported (–11.5 name each and what it costs). */
  defer?: Record<string, string[]>;
  /** Number props of another type than their name suggests (`level` from 0 to 1): prop → Rust type. */
  numbers?: Record<string, string>;
  /** Components that name their control directly (crate::label::direct): a Field. */
  direct?: string[];
  /** Containers whose children are parts, placed whole (no text-run wrapping). */
  whole?: string[];
  /** Parts that describe their Field's control while `shown` (Rust, over the component's
   * locals; default always): crate::label::describes, the TSX library's `fieldAccessibility`. */
  describes?: Record<string, { kind: "Description" | "Error"; shown?: string }>;
  /** Components whose root takes the caller's `role` and live region (HTML's `{...props}` on a
   * div: a marker as a status, reactions as an image): declared, as nsh's host props do not
   * carry them (and do not reach a render composition's branches). */
  roles?: string[];
  /** A joined group (crate::joined): the owner's slot and the slots of the parts that join in it. */
  joined?: { owner: string; parts: string[] };
  /** Parts placed inside the module's container, whose text color they inherit: no base color. */
  inside?: string[];
  /** An owner whose classes style its children by place (`*:col-span-8`, `*:first:..`), and the
   * slots of the parts (of any module) that take a place in it (crate::places). */
  places?: { owner: string; parts: string[]; ordered?: boolean };
  /** Per component, React machinery nsh's own shapes do, not generated (area-shell.ts). */
  rewrite?: Record<string, import("./area-shell.ts").ShellRewrite>;
}

export interface ComponentApi {
  /** Filled by the emitter: the hover trigger's `delay`/`closeDelay` defaults. */
  delays?: { delay?: string; closeDelay?: string };
  from: string;
  /** "hint": the part's hint overlay, held by its trigger (nsh's `tooltip`), its content made while shown;
   * "menu": nsh-base's menu holding the app's trigger. */
  held?: "hint" | "menu" | "popup" | "dialog";
  /** A held popup's trigger opens it on the pointer's rest (a hover card), its delays this part's defaults. */
  hoverFrom?: string;
  /** A held popup the pointer's rest opens and a press toggles (base-ui's NavigationMenu Trigger),
   * the trigger saying it is expanded; its delays in milliseconds (the Root's). */
  hoverPress?: { delay: number; closeDelay: number; shared?: string };
  /** A held menu about its trigger (base-ui's ContextMenu): nsh-base's ContextMenu around it,
   * opened by a secondary press or a held finger where it was asked for (crate::popup's
   * held_context_menu); the Content's placement has no use. */
  context?: boolean;
  /** The component whose `delay` default is the hint's. */
  delayFrom?: string;
  /** nsh-base's own widget under the TSX library's single-component shape ("pagination"): the
   * file's parts by the role they play in it (`item`, `previous`, `next`, `ellipsis`, `content`). */
  native?: string;
  parts?: Record<string, string>;
  /** An owner whose classes style its children by place (`*:col-span-8`): crate::places. */
  places?: boolean;
  /** The part's props its shape replaces (embla's `opts`, `plugins`, `setApi`: nsh-base's own index
   * and options): not declared. */
  dropProps?: string[];
}

/** Two siblings made by opposite states and alike but for their icon (a chevron pair shown by an
 * open state): one element whose icon follows the state, made once (a remount per toggle and a
 * second icon per instance cost more: tests/rows.rs). */
export function mergeIconPairs(kids: string[]): string[] {
  const out: string[] = [];
  for (let i = 0; i < kids.length; i++) {
    const a = kids[i].match(/^when\(move \|\| !(.+?), move \|\| ([\s\S]+)\)$/);
    const b = kids[i + 1]?.match(/^when\(move \|\| (.+?), move \|\| ([\s\S]+)\)$/);
    const na = a?.[2].match(/IconName::(\w+)/g);
    const nb = b?.[2].match(/IconName::(\w+)/g);
    if (a && b && a[1] === b[1] && na?.length === 1 && nb?.length === 1 && a[2].replace(na[0], nb[0]) === b[2]) {
      out.push(a[2].replace(`move || ${na[0]}`, `move || if ${a[1]} { ${nb[0]} } else { ${na[0]} }`));
      i++;
      continue;
    }
    out.push(kids[i]);
  }
  return out;
}

/** A state attribute variant the element itself keeps (`data-disabled:` → `.disabled_style`). */
export type StateVariant = { element: string } | { refine: string };

export interface Target {
  /** The crate path of the generated module, for the header. */
  lowerToken(token: string): Lowered;
  element(module: string | undefined, tag: string): ElementRule | undefined;
  stateVariant(v: string): StateVariant | undefined;
  writer(uses: Set<string>): ValueWriter;
  /** A Tailwind breakpoint variant as a condition on the platform idiom. */
  breakpoint?(variant: string): string | undefined;
  /** The text color shadcn's base layer gives the body, if any. */
  baseTextColor?: string;
  /** The color a border width without one takes (shadcn's base layer), if any. */
  baseBorderColor?: string;
  /** A list a component renders (`items.map(..)`) that is unbounded (a conversation, files, logs):
   * nsh's virtualized List rather than `each`. */
  virtualList?(file: string, component: string, list: string): boolean;
  /** The owner of a group another module's parts read (`group-data-[k=v]/name:`): its file, its
   * group context's type, the prop giving `data-k` and the owner module's enums. */
  groupOwner?(name: string, k: string): { file: string; type: string; field: FieldDef; enums: EnumDef[] } | undefined;
  /** Components some agentui caller gives JSX in a slot prop (`tools={onNew && <ViewerTool/>}`),
   * as `file#Component`: they take `slot_nodes` beside their slots (crate::node::Nodes, rules.md
   * 11.1, "JSX given to a slot"). */
  slotNodes?: Set<string>;
  /** Groups (`group/name`) some file other than their owner's reads (`group-data-[..]/name:`). */
  crossGroups?: Set<string>;
  /** Another module's IR (its contexts and hooks), by its import path. */
  file?(module: string): FileIR | undefined;
  /** A hook the target evaluates at compile time: each name it binds → its Rust value, null when only a ref reads it. */
  hookBinds?(hook: string): Record<string, string | null | Record<string, string>> | undefined;
  /** The components of a React file the target generates (default: every exported one). */
  only?(file: string): string[] | undefined;
  /** Components generated but not registered for TSX (generate.json `unregistered`): their TSX face
   * would not hold yet. */
  unregistered?(file: string): string[];
  /** Where the Rust API differs from the React file's composition (api.json). */
  api?(file: string): FileApi | undefined;
  /** An ARIA role → nsh's `AccessibilityRole` variant. */
  role?(aria: string): string | undefined;
  /** The link form of a render composition: the host tag whose element rule it uses, and what it imports. */
  linkForm?: { tag: string; button: string; uses: string[] };
  /** The text node a text run of a view's children goes in (`text("")`), styled by the view's cascade. */
  textRun?: string;
  /** An icon reference (`Copy01Icon`) → its Rust value (`IconName::Copy01`), importing what it needs. */
  iconName?(ref: string): string | undefined;
  /** Rust types the API names → their path, imported where used (`IconName`). */
  typeUses?: Record<string, string>;
  text?: TextRule;
  /** The target's icon element: an icon slot is `when(.., ctor.name(..)size tone)`. */
  icon?: { ctor: string; uses: string[]; size(points: number): string; tone(textTone: string | undefined): string; toneOf?(colorToken: string): string | undefined };
  /** The `data-slot` values some component's classes test with `in-data-[slot=x]:` (across files):
   * an element with that slot marks its subtree (crate::slot). */
  insideSlots?: Set<string>;
  /** `has-data-[k=v]` tests some agentui file's classes make, whose `data-k` other modules' roots
   * carry (crate::has): `"variant=ghost"`. */
  hasData?: Set<string>;
  /** `[&_x]:cls` of an element of `slot`: an element x (a host tag, `slot:y`) takes `cls` inside it. */
  descendantStyles?: { slot: string; x: string; cls: string; file?: string }[];
  /** Classes an element of `slot` writes for what CSS gives implicitly and nsh's grid does not
   * (lowering.json `slotClasses`): a token → the tokens it stands for. */
  slotClasses?(slot: string): Record<string, string> | undefined;
  /** A group variant whose data the platform sets (lowering.json `groupReads`): the condition, and
   * the local it reads, made once where the part is. */
  groupRead?(variant: string): { prelude: string; cond: string } | undefined;
  /** Owners whose classes style their children by place (api.json `places`): the owner, its
   * module, and the slots of the parts that take a place in it (crate::places). */
  places?: { owner: string; module: string; file: string; parts: string[]; ordered?: boolean }[];
  /** Joined groups: the owner's slot, its parts' slots, and its classes for them by place. */
  joined?: { owner: string; parts: string[]; styles: { place: "all" | "last" | "notFirst"; orient?: string; cls: string }[] }[];
  /** A cva declaration of another module (`buttonVariants` of `@/components/ui/button`). */
  variants?(module: string, name: string): VariantsIR | undefined;
  /** A component of another file (`InputGroup` of `@/components/ui/input-group`): its IR, for a
   * native shape that takes its look. */
  decl?(module: string, name: string): ComponentIR | undefined;
  /** A component another generated module makes (`<Separator>` of `@/components/ui/separator`):
   * its constructor, props and events, read from that file's generated module. */
  component?(module: string, tag: string): ComponentInfo | undefined;
  /** A hook of a hand-written module (`useAgentAppLayout` of agent-app.tsx, written by hand): its
   * Rust function, its return type and the accessors of the struct it returns (hand.ts). */
  handHook?(file: string, hook: string): { fn: string; ret: string; struct: string; accessors: Record<string, import("./stmt.ts").Accessor> } | undefined;
  /** The `//!` line naming the source. */
  header(file: FileIR, component: string): string[];
  /** A library function a file imports (`encode` of `uqr`), mapped by an area's lowering. */
  libCall?(module: string, fn: string, args: readonly ts.Expression[], tx: Tx): { code: string; type: string } | undefined;
  /** The fields of a value a mapped library call returns, by its type. */
  libFields?(type: string): Record<string, string> | undefined;
  /** A value a file imports from a library (`zoomSteps` of `@/lib/zoom`), mapped by an area's lowering. */
  libName?(module: string, name: string): { code: string; type: string } | undefined;
  /** A component's IR as the target wants it emitted (area rewrites:). */
  rewriteComponent?(file: string, c: ComponentIR, ir?: FileIR): ComponentIR;
  /** An element an area writes for nsh by hand (a part agentui builds from DOM reads): its Rust,
   * or undefined. */
  areaElement?(file: string, j: JsxIR & { k: "el" }, cx: AreaCx): string | undefined;
  /** An effect an area lowers by hand (a component's DOM measuring), or undefined. */
  areaEffect?(file: string, component: string, h: HookUseIR, tx: Tx): { prelude: string[]; attach: import("./dom.ts").Attach[] } | undefined;
  /** A hook of agentui's library (`useHighlightedCode`, `useFollowEnd`) the crate's runtime gives:
   * lines before the element, the names it binds and the listeners its refs' elements take. */
  libHook?(h: HookUseIR, tx: Tx): import("./stmt.ts").LibHook | undefined;
  /** An area's rewrite of a file's IR (a prop of two forms split in two), or undefined. */
  rewriteFile?(ir: FileIR): FileIR | undefined;
}

/** What an area's hand-written lowering reads of the component it is in. */
export interface AreaCx {
  /** A name's Rust read (`labels` → `labels()`, a portal setter → its target). */
  read(name: string): string | undefined;
  /** A slot prop of the component: how it is placed and whether it is given. */
  slot(name: string): { place: string; given: string } | undefined;
  /** An expression translated as Rust of `type`. */
  expr(text: string, type: string): string;
}

export interface Gap {
  component: string;
  kind: "todo" | "class";
  what: string;
  ts: string;
}

export interface EmitResult {
  rust: string;
  components: string[];
  gaps: Gap[];
  /** Each component's API, for other modules that render it. */
  infos: Record<string, ComponentInfo>;
}

/** A generated component as another module calls it: its constructor, props and events. */
export interface ComponentInfo {
  /** The Rust module path (`super::separator`). */
  path: string;
  /** Its constructor (`separator`). */
  ctor: string;
  fields: FieldDef[];
  events: { name: string; doc: string; args?: { name: string; rust: string }; fields?: { name: string; rust: string }[]; react?: string }[];
  /** Its module's enums, by name. */
  enums: EnumDef[];
  /** Data structs its props take (a labels struct), by Rust name: their fields (TS name → Rust type),
   * so a caller's object literal makes one (`labels={{ copy: "Copy all" }}`). */
  structs?: Record<string, Record<string, string>>;
  /** Its root element's data attributes as conditions on its props (`data-horizontal:`). */
  rootData?: Record<string, { prop: string; is: string }>;
  /** The group it owns (`group/name` on its root): its name, context type, data attributes → props. */
  group?: { name: string; type: string; data: Record<string, string> };
  /** Its `class` prop styles its popup (a held popup's or dialog's), not the element it returns:
   * a caller's classes are that string. */
  classProp?: boolean;
  /** The component's ref methods type (`TextInputMethods`), forwarded through wrappers that spread `{...props}` onto it. */
  methods?: string;
}

export interface EnumDef {
  name: string;
  /** The module that declares it, where it is not the component's (a hand-written module's re-export). */
  path?: string;
  doc: string;
  variants: { name: string; literal: string; doc: string; rename?: string }[];
  default?: string;
  methods: string[];
}

/** A CSS variable a component's root defines (`[--card-spacing:--spacing(4)]`), in points, and
 * the parts of its module read (`px-(--card-spacing)`): a context the root provides. */
interface ModuleVar {
  owner: string;
  field: string;
  base?: number;
  conds: { cond: string; value: number }[];
}

/** A CSS variable a component's root sets in its style object from a value of its body
 * (`"--voice-level": heard`), which the module's classes read in `calc()` values: a context of a
 * memo of it the owner provides. */
interface StyleVar {
  owner: string;
  field: string;
  /** The value's TS source (a name of the owner's body or props). */
  expr: string;
}

/** A group owner of a module (`group/card` with `data-size={size}`): the data attributes its parts'
 * `group-data-[k=v]/name:` read, through a context it provides. */
interface ModuleGroup {
  owner: string;
  name: string;
  /** data attribute (without `data-`) → the owner's prop it shows. */
  data: Map<string, string>;
  /** Data attributes of an expression (`data-state={state}`, `data-collapsible={c ? x : ""}`) and
   * the values parts test (`group-data-[k=v]:`): a memo of each test the owner provides, while
   * the return it is on is the one shown (`shown`, its guards' negation). */
  exprs?: { k: string; expr: string; values: Set<string> }[];
  shown?: string;
  /** `has-[>svg]:` (the owner's) or `group-has-[>svg]/name:` (a part's): an icon among its children. */
  svg?: boolean;
  /** `@container/name` and the queries read under it (`max-md` of `@max-md/name:`), each a bool. */
  queries?: Set<string>;
  /** The owner's `*:data-[slot=x]:cls` classes: the part of slot x takes `cls`, under the owner's
   * cva variant when the class is in a variant's arm (`prop` = `lit`). */
  slotStyles?: { slot: string; prop?: string; lit?: string; not?: boolean; cls: string; part?: string; align?: string }[];
  /** The owner's padding, in points, when it is a scroll view its parts stick in (`sticky`): CSS
   * holds a sticky box inside the scroller's padding, nsh at the scrollport's edge. */
  stickyPad?: number;
}

/** Tailwind's container sizes, in points (`@md` is 28rem). */
const containerSizes: Record<string, number> = { "3xs": 256, "2xs": 288, xs: 320, sm: 384, md: 448, lg: 512, xl: 576, "2xl": 672, "3xl": 768, "4xl": 896, "5xl": 1024, "6xl": 1152, "7xl": 1280 };

/** A container query variant (`@max-md`, `@md`) as a condition on the container's width `w`. */
function containerTest(q: string, w: string): string | undefined {
  const m = q.match(/^(max-)?([\w]+)$/);
  const size = m && containerSizes[m[2]];
  if (!size) return undefined;
  return m![1] ? `${w} < ${size.toFixed(1)}` : `${w} >= ${size.toFixed(1)}`;
}

/** A part a module's owner tests for with `has-data-[slot=x]:` (`has-[>[data-slot=x]]:`,
 * `group-has-data-[k=v]/name:`): it counts itself in, through a context the owner provides. */
interface ModuleHas {
  owner: string;
  groupName?: string;
  slots: Set<string>;
  data?: Set<string>;
}

/** A named peer (`peer/name`) whose hover/data state siblings read (`peer-hover/name:`,
 * `peer-data-k/name:`, `peer-data-[k=v]/name:`): its enclosing group owner provides a small
 * signal context that the peer writes and its siblings read. */
interface ModulePeer {
  name: string;
  peer: string;
  owner: string;
  type: string;
  hover: boolean;
  bools: Map<string, string>;
  enums: Map<string, { prop: string; enumName: string; defaultVariant: string }>;
}

/** A CSS length value in points (`--spacing(4)`, `12px`), if it is one. */
function cssPoints(v: string): number | undefined {
  let m = v.match(/^--spacing\((-?[\d.]+)\)$/);
  if (m) return Number(m[1]) * 4;
  m = v.match(/^(-?[\d.]+)px$/);
  if (m) return Number(m[1]);
  m = v.match(/^(-?[\d.]+)rem$/);
  return m ? Number(m[1]) * 16 : undefined;
}

/** `expr === "v"` as TS, a conditional's branches tested each (`c ? x : ""` → `c ? x === "v" : false`). */
function valueIs(expr: string, v: string): string {
  const e = parse(expr);
  if (ts.isConditionalExpression(e)) {
    const [a, b] = [valueIs(e.whenTrue.getText(), v), valueIs(e.whenFalse.getText(), v)];
    if (a === "true" && b === "false") return `(${e.condition.getText()})`;
    if (a === "false" && b === "true") return `!(${e.condition.getText()})`;
    if (b === "false") return `(${e.condition.getText()}) && (${a})`;
    return `(${e.condition.getText()}) ? (${a}) : (${b})`;
  }
  if (ts.isStringLiteral(e) || ts.isNoSubstitutionTemplateLiteral(e)) return e.text === v ? "true" : "false";
  return `(${expr}) === ${JSON.stringify(v)}`;
}

/** A condition made only of `true`/`false`, `!`, `&&`, `||` and parentheses: its value. */
function constant(c: string): boolean | undefined {
  if (!/^[\s()!&|]*(true|false)[\s()!&|truefals]*$/.test(c) || !/^[\s()!&|]*(?:(?:true|false)[\s()!&|]*)+$/.test(c)) return undefined;
  try {
    return Boolean(new Function(`return (${c});`)());
  } catch {
    return undefined;
  }
}

/** CSS's cascade: a class under more conditions outranks one under fewer setting the same property
 * (`group-data-[variant=line]/tabs-list:data-active:bg-transparent` over `data-active:bg-background`),
 * whatever their order: parts setting a property again under more conditions go after, stably. */
function bySpecificity(parts: StylePart[]): StylePart[] {
  const weight = (p: StylePart) => (p.when ? p.when.split("&&").length : 0) + p.lowered.refine.length;
  const method = (p: StylePart) => `${p.lowered.element ?? ""} ${p.lowered.call?.method ?? ""}`;
  const out = [...parts];
  for (let i = 0; i < out.length; i++) {
    for (let j = i + 1; j < out.length; j++) {
      // A later part setting the same property under fewer conditions moves before this one.
      if (method(out[j]) === method(out[i]) && weight(out[j]) < weight(out[i])) {
        const [p] = out.splice(j, 1);
        out.splice(i, 0, p);
      }
    }
  }
  return out;
}

function classLits(c: ClassIR | undefined): string[] {
  if (!c) return [];
  if (c.k === "lit") return c.v.split(/\s+/).filter(Boolean);
  if (c.k === "cn") return c.args.flatMap(classLits);
  return [];
}

export interface FieldDef {
  tsName: string;
  field: string;
  rust: string;
  inner: string;
  doc: string;
  attrs: string[];
  kind: "value" | "option" | "bool" | "enum";
  enumName?: string;
  /** An element prop's default (its TSX source), placed while the app gives none. */
  slotDefault?: string;
  /** Declared only where read, with no report when not (a callback prop's presence flag). */
  quiet?: boolean;
}

/** The Rust module of a React file: agentui's ui files are `crate::ui::x`, its other components
 * (and agent-app's) `crate::components::x`. */
export function moduleOf(file: string): { dir: string; mod: string } {
  const mod = snake(file.replace(/^.*\//, "").replace(/\.tsx?$/, ""));
  return { dir: /^src\/components\/ui\//.test(file) ? "ui" : "components", mod };
}

/** How the module of `from` names the module of `to`: `super::x` beside it, else `crate::dir::x`. */
export function modulePath(from: string, to: string): string {
  const a = moduleOf(from);
  const b = moduleOf(to);
  return a.dir === b.dir ? `super::${b.mod}` : `crate::${b.dir}::${b.mod}`;
}

const variantName = (lit: string) => {
  // "2xs" → Xs2: a leading digit moves to the end.
  const m = lit.match(/^(\d+)(.*)$/);
  return m ? `${pascal(m[2])}${m[1]}` : pascal(lit);
};
const needsRename = (lit: string, name: string) => {
  // nsh's PropEnum reads variants as camel case of the name.
  const camel = name.charAt(0).toLowerCase() + name.slice(1);
  // Only camel case: a kebab literal (`"inline-end"`) is renamed, as agentui's TSX writes it.
  return lit !== camel;
};

class ComponentEmitter {
  fields: FieldDef[] = [];
  enums: EnumDef[];
  gaps: Gap[];
  uses: Set<string>;
  writer: ValueWriter;
  needsChildren = false;
  /** A hidden-while-empty condition for the next host element (an inlined `empty:hidden` part). */
  pendingHidden?: string;
  /** A portal's content placed in the element being built (`ref={setSlot}`). */
  portalKids: string[] = [];
  /** Its children are a string (`children: string`): a text prop. */
  stringChildren = false;
  /** The component's events: callbacks forwarded to its elements. */
  events: { name: string; doc: string; args?: { name: string; rust: string }; fields?: { name: string; rust: string }[]; react?: string }[] = [];
  /** A controlled value's read (`checked` → its expression), for the parts that follow it. */
  controlledReads = new Map<string, string>();
  /** Statements before the element in the component's body (an uncontrolled value's own signal). */
  prelude: string[] = [];
  /** How deep in `<form>`s of this component the element being written is. */
  inForm = 0;
  /** Fields in a form whose Return is being written (written once). */
  fieldInForm = new WeakSet<object>();
  cssVars = new Map<string, FieldDef>();
  /** The branch of a render composition being built: "link" for the link form. */
  branch?: string;
  /** `has-data-[icon=inline-*]:p*-N` of the element being built, in points. */
  iconPad: { start?: number; end?: number } = {};
  /** Set while an element's classes make it a scroll element. */
  scroll?: string;
  /** A condition fixed for the run (the idiom) under which the element is `hidden`: it is not made then. */
  notMade?: string;
  /** The size, in points, the root's classes give the icons it holds (`[&_svg]:size-3`). */
  svgSize?: number;
  /** Its icons' sizes under its conditions (`[&>svg]:size-6` in a branch), the first that holds. */
  svgSizes: { when: string; size: number }[] = [];
  /** The other classes it gives the icons it holds (`[&>svg]:mt-0.5`, `[&>svg]:text-muted-foreground`):
   * each icon's own, before its own classes. */
  svgTokens: string[] = [];
  /** Set while building a Label: `peer-disabled:` reads its control's disabled state. */
  labelFor = false;
  /** The CSS variables of the module (its roots define them, its parts read them). */
  vars = new Map<string, ModuleVar>();
  /** CSS variables the module's roots set in their style objects (StyleVar). */
  styleVars = new Map<string, StyleVar>();
  /** The module's group owners and the parts its owners test for (`group-data-*`, `has-data-*`). */
  groups: ModuleGroup[] = [];
  has: ModuleHas[] = [];
  peers: ModulePeer[] = [];
  hitSlopTokens?: Set<string>;
  /** Set for a part of a module whose owner it is used inside (`group/x`): it inherits the owner's text color. */
  insideOwner = false;
  /** The owner's `*:[svg]:x` classes: the view an icon child is placed in takes them. */
  svgWrap: string[] = [];
  /** `**:data-[slot=x]:cls` of an element whose own JSX makes the element of slot `x`: that element's classes (CSS's descendant selector, resolved at compile time). */
  slotDesc = new Map<string, string[]>();
  /** The current element's classes nsh's parser applies with states the typed styles lack (`group-aria-expanded/name:`). */
  appCls: string[] = [];
  /** `justify-items` (`place-items`' inline half) under its conditions, in class order: an inline style. */
  justify: { cond: string; v: string }[] = [];
  slotClassed = false;
  /** The element's own `aria-label`, a default the caller's overrides. */
  ariaDefault?: string;
  /** `aria-disabled`/`aria-current` fields of the element's accessibility state. */
  a11yState: string[] = [];
  /** Some field of the element's accessibility state follows a value (bound as a closure). */
  a11yDynamic = false;
  /** The element being lowered is the component's root (host props reach it). */
  elRoot = true;
  /** The current element is made only while this holds (its display decided by a state). */
  madeWhen?: string;
  /** The current element's plain `hidden` is replaced by `madeWhen`. */
  dropHidden = false;
  /** The element rules the module's components use, as JSON (what their primitives keep). */
  moduleRules?: string;
  /** The `data-slot` of the root being built. */
  rootSlot?: string;
  /** The data attributes of the element being built: `data-size={size}` → `size`. */
  dataAttrs = new Map<string, string>();
  /** Its data attributes whose value is an expression (`data-visible={String(visible)}`), by name. */
  dataExprs = new Map<string, string>();
  /** Another component of this file, emitted (first) for a call to its constructor. */
  localComponent?: (tag: string) => ComponentInfo | undefined;
  /** The component's `#[methods]` type, if a forwarded ref makes one. */
  methods?: string;
  /** The text colors of the elements being built, nearest last: what an icon among them is tinted
   * with (`currentColor`), as an icon tone expression, and the state it holds under, if any. */
  inks: ({ tone: string; state?: string } | undefined)[] = [];
  /** The owner's classes for its children by place (`*:x`, `*:first:x`): crate::places' style. */
  placeStyles: { owner: string[]; place: string[]; call: string }[] = [];
  /** The root element's style parts, as made (an order owner reads its direction from them). */
  ownParts: StylePart[] = [];
  /** Set while building a popup's overlay part: host props (`testID`, `class`) are declared and
   * go to the element a `{...props}` spread is on (a region root takes none). */
  regionHost = false;
  /** A modal popup's placing classes and the conditions they are under (stripPlace). */
  places: { tok: string; test: string[] }[] = [];
  /** A menu's content: its children are made each time it opens (`#[prop(lazy)]`), as nsh-base's menu's are
   * (an overlay's children placed with `children_each` are not: placed again, they are kept). */
  lazyChildren = false;
  /** The layout calls of the element whose children are being built, when it places text runs: a
   * branch holding only its children (`{c ? <A/> : children}`) is a view laid out as it is. */
  runsLayout?: string;
  /** A sibling to come tests the first child of this element's children (a leading icon). */
  leadSoon = false;
  /** Locals with a compile-time value (a hook the target evaluates), or null (only a ref reads them). */
  constants = new Map<string, string | null>();
  /** The API this component is made under (api.json), if it differs from its React part's. */
  api?: ComponentApi & { delay?: string };
  siblings?: { owner: string; parts: string[] };
  /** It names its control directly (api.json `direct`, crate::label::direct). */
  direct = false;
  /** Its children are parts, placed whole (api.json `whole`). */
  whole = false;
  /** It describes its Field's control (api.json `describes`). */
  describes?: { kind: "Description" | "Error"; shown?: string };
  /** Its root takes the caller's role and live region (api.json `roles`). */
  roles = false;

  c: ComponentIR;
  file: FileIR;
  t: Target;
  variantsDecls: Map<string, VariantsIR>;

  moduleItems: Map<string, string>;

  constructor(c: ComponentIR, file: FileIR, t: Target, enums: EnumDef[], gaps: Gap[], uses: Set<string>, variantsDecls: Map<string, VariantsIR>, moduleItems: Map<string, string> = new Map()) {
    this.moduleItems = moduleItems;
    this.c = c;
    this.file = file;
    this.t = t;
    this.variantsDecls = variantsDecls;
    this.enums = enums;
    this.gaps = gaps;
    this.uses = uses;
    this.writer = { ...t.writer(uses), variantsOf: (name: string) => this.enumNamed(name)?.variants.map((v) => v.name) };
  }


  /** An enum of this module, or of another module whose component this one renders. */
  enumNamed(name: string | undefined): EnumDef | undefined {
    return name === undefined ? undefined : (this.enums.find((e) => e.name === name) ?? this.foreignEnums.find((e) => e.name === name));
  }

  /** Enums of the other modules whose components this one renders (`SeparatorOrientation`). */
  foreignEnums: EnumDef[] = [];

  /** `hidden sm:block`: shown only on an idiom, which does not change while the app runs, so the
   * element is not made on the others (as `max-sm:hidden`). */
  idiomShown(cls: ClassIR | undefined): ClassIR | undefined {
    if (cls?.k !== "lit" && cls?.k !== "cn") return cls;
    const lits = classLits(cls);
    const shown = lits.map((t) => t.match(/^([\w-]+):(block|flex|inline-flex|inline|grid|inline-block)$/)).find((m) => m && this.t.breakpoint?.(m[1]));
    if (!lits.includes("hidden") || !shown) return cls;
    this.uses.add("nsh_core::element::Idiom");
    const on = this.t.breakpoint!(shown[1]);
    const off = /^![\w:]+!\(.*\)$/.test(on) ? on.slice(1) : `!(${on})`;
    this.notMade = this.notMade ? `(${this.notMade}) || ${off}` : off;
    const strip = (c: ClassIR): ClassIR => (c.k === "lit" ? { k: "lit", v: c.v.split(/\s+/).filter((t) => t !== "hidden" && t !== shown[0]).join(" ") } : c.k === "cn" ? { ...c, args: c.args.map(strip) } : c);
    return strip(cls);
  }

  /** A gap as a statement before the element (`todo!()` with the TS source above it). */
  todoStmt(what: string, ts: string) {
    this.gaps.push({ component: this.c.name, kind: "todo", what, ts });
    this.prelude.push(`${ts.split("\n").map((l) => `// ${l}`).join("\n")}\n${todoPlaceholder(what)}`);
  }

  todo(what: string, ts: string): string {
    this.gaps.push({ component: this.c.name, kind: "todo", what, ts });
    const comment = ts
      .split("\n")
      .map((l) => `// ${l}`)
      .join("\n");
    // A typed placeholder after the todo!(), so the module type-checks around the gap.
    return `{\n${comment}\n${todoPlaceholder(what)}\nview()\n}`;
  }

  scope(): Scope {
    return {
      prop: (name) => {
        const f = this.fields.find((f) => f.tsName === name);
        return f ? { field: `props.${f.field}`, kind: f.kind, enumName: f.enumName } : undefined;
      },
      local: (name) => this.constants.get(name) ?? undefined,
      variant: (enumName, lit) => {
        const e = this.enumNamed(enumName);
        const v = e?.variants.find((v) => v.literal === lit);
        return v ? `${enumName}::${v.name}` : undefined;
      },
      // A condition on state, derived values or list lengths: the typed translator's.
      fallback: (text) => new Tx(this.txScope()).cond(parse(text)),
    };
  }

  /** The names the body made (state, memos, refs, derived values), by their TS names. */
  lowered = new Map<string, Name>();
  /**
   * An id (useId) that relates two elements (`id={id}` on one, `aria-controls={id}` on another):
   * the element ref nsh relates them by, by the id's TS name. `ref` is a ref the identified element
   * already carries (the relation reads it), else the id is a ref of its own.
   */
  idRefs = new Map<string, { ref?: string; own?: string }>();
  /** The Rust element ref an id relation reads. */
  idRef(name: string): string {
    const r = this.idRefs.get(name)!;
    if (r.ref) return this.lowered.get(r.ref)!.read;
    if (!r.own) {
      r.own = `${rustIdent(snake(name))}_el`;
      this.prelude.push(`let ${r.own} = element_ref();`);
    }
    return r.own;
  }
  /** Listeners elements given a ref take (dom.ts: an effect measuring one is its `on_layout`). */
  attach: import("./dom.ts").Attach[] = [];
  /** A list row's names while its row is built (`item`, `index`). */
  rowNames = new Map<string, Name>();
  /** Callback props the body calls: Event variants instead of fields. */
  callbacks = new Set<string>();
  /** `has-data-[k=v]` tests its classes make across modules (crate::has). */
  hasTests = new Set<string>();
  /** Contexts of this module it provides (their types are module items). */
  providedContexts = new Set<string>();

  /** A module this file imports, as the project names it (`./shelf` → `@/components/shelf`). */
  absModule(module: string): string {
    if (!/^\.\.?\//.test(module)) return module;
    const parts = this.file.file.replace(/^src\//, "").split("/").slice(0, -1);
    for (const seg of module.split("/")) {
      if (seg === "..") parts.pop();
      else if (seg !== ".") parts.push(seg);
    }
    return `@/${parts.join("/")}`;
  }

  /** A name the typed translator reads: a row's, the body's, a constant, a prop, the module's. */
  txName(n: string): Name | undefined {
    const r = this.rowNames.get(n) ?? this.lowered.get(n);
    if (r) return r;
    const c = this.constants.get(n);
    if (c) return { read: c, type: "bool", kind: "value" };
    // A prop renamed by the destructuring (`labels: labelsProp`) is read by its local name.
    const alias = this.c.props.find((x) => x.local === n && !x.inherited);
    if (alias && !this.c.props.some((x) => x.name === n && !x.local)) n = alias.name;
    const p = this.c.props.find((x) => x.name === n && !x.inherited);
    if (p?.role === "callback") return { read: n, type: "Fn", kind: "callback" };
    const f = this.fields.find((f) => f.tsName === n);
    // Its children, tested (`!children`): whether the caller gives any (nsh's children say no more).
    if (n === "children" && (!p || p.role === "children") && !this.stringChildren && (!f || f.inner === "Children")) {
      this.needsChildren = true;
      return { read: "props.children.get()", type: "Children", kind: "value" };
    }
    if (!f) return this.moduleConst(n) ?? this.moduleFn(n) ?? this.libName(n);
    const t = f.kind === "option" ? `Option<${f.inner}>` : f.inner;
    return { read: `props.${f.field}.get()`, type: t, kind: "value", enumName: f.enumName };
  }

  /** A value a project library exports (`zoomSteps` of `@/lib/zoom`), mapped by an area. */
  libName(n: string): Name | undefined {
    const m = this.file.imports.find((i) => !i.typeOnly && i.names.includes(n))?.module;
    const v = m && (m.startsWith("@/lib/") || !/^[@.]/.test(m)) ? this.t.libName?.(m, n) : undefined;
    if (v) return { read: v.code, type: v.type, kind: "value" };
    // Another module's default labels (`defaultViewerLabels`): its labels struct's `Default`.
    const other = m?.startsWith("@/components/") ? this.t.file?.(m) : undefined;
    const d = other?.decls.find((x) => x.kind === "const" && x.name === n);
    const l = other && d?.kind === "const" ? labelsOf(other, d.type.rust) : undefined;
    if (other && l) {
      const path = `${modulePath(this.file.file, other.file)}::${l.name}`;
      this.foreignStructs.set(l.name, { path, fields: Object.fromEntries(l.fields.map((f) => [f.ts, f.read])) });
      return { read: `${path}::default()`, type: l.name, kind: "value" };
    }
    return undefined;
  }

  /** What the typed translator (stmt.ts) sees: the body's names, the props, their structs. */
  txScope(): TxScope {
    const structs = new Map<string, Record<string, string>>();
    for (const p of this.c.props) {
      for (const d of p.type.defines ?? []) {
        if (d.kind !== "struct" || labelsOf(this.file, d.name)) continue;
        structs.set(d.name, Object.fromEntries(d.members.map((m) => m.split(/:\s*(?!:)(?<!::\s*)/)).map(([k, v]) => [k.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase()), jsType(v)])));
      }
    }
    return {
      name: (n) => {
        const v = this.txName(n);
        return v && this.narrowedNames?.has(n) ? narrowed(v, (t) => this.accessorTypes.has(t)) : v;
      },
      struct: (t) => this.structFields(t),
      enumOf: (t) => this.enumOfType(t),
      enumOfLiterals: (lits) => this.enumOfLiterals(lits),
      constText: (t) => (this.fields.some((f) => f.tsName === t) || this.lowered.has(t) ? undefined : this.constText(t)),
      record: (t) => (this.fields.some((f) => f.tsName === t) || this.lowered.has(t) ? undefined : this.recordEntries(t)),
      hookValue: (hook, args) => {
        const b = this.t.hookBinds?.(hook);
        // One value, or one per first argument as written (`useMedia(COARSE)`).
        const by = b?.$value;
        const v = typeof by === "string" ? by : by && args?.[0] !== undefined ? by[args[0].trim()] : undefined;
        if (!v) return undefined;
        if (/\bIdiom::/.test(v)) this.uses.add("nsh_core::element::Idiom");
        const type = typeof b?.$type === "string" ? b.$type : "bool";
        // A type of the module (`Option<Segments>`): its struct is the module's item.
        const named = (optOf(type) ?? type).match(/^[A-Z]\w*$/)?.[0];
        if (named) this.structFields(named);
        return { read: v, type };
      },
      projectHook: (hook, from) => this.projectHook(hook, from),
      restProp: (rest, key) => {
        if (rest !== this.c.rest) return undefined;
        const f = this.fields.find((x) => x.tsName === key || (key === "aria-label" && x.tsName === "accessibilityLabel")) ?? (key === "aria-label" ? this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call it (`aria-label`)." }) : undefined);
        return f ? { read: `props.${f.field}.get()`, type: f.kind === "option" ? `Option<${f.inner}>` : f.inner } : undefined;
      },
      accessors: (t) => {
        const own = this.accessorTypes.get(t);
        if (own) return own;
        const acc = this.sameEnums(accessorsOf(this.file, t));
        if (acc) {
          this.accessorTypes.set(t, acc);
          this.accessorItem(t, acc);
        }
        return acc;
      },
      call: (n, args) => this.callEvent(n, args),
      given: (n) => this.givenFlag(n),
      // Whether the app gives a callback, tested in a condition: the pack's flag, else the
      // callback's own `has_x` flag (a TSX face's to set).
      listens: (n) => {
        const g = this.givenFlag(n);
        if (g) return g;
        const p = this.c.props.find((x) => (x.name === n || x.local === n) && x.role === "callback");
        const quiet = p ? this.fields.find((x) => x.quiet && x.tsName === p.name) : undefined;
        return quiet ? `props.${quiet.field}.get()` : undefined;
      },
      accessorsLike: (fields) => {
        for (const d of this.file.decls) {
          if (d.kind !== "const" || d.form !== "context") continue;
          const ci = this.contextInfo(this.file, d.name);
          const name = ci?.accessors ? optOf(ci.type) : undefined;
          const acc = name ? this.accessorTypes.get(name) : undefined;
          const keys = acc && Object.keys(acc).map((k) => snake(k));
          if (name && keys && keys.length === fields.length && fields.every((f) => keys.includes(f.replace(/^r#/, "")))) return name;
        }
        return undefined;
      },
      enumLiterals: (n) => (this.enumNamed(n) ?? this.foreignEnums.find((e) => e.name === n))?.variants.map((v) => v.literal),
      awaitCall: (n, args) => this.awaitEvent(n, args),
      context: (n, module) => {
        const file = module ? this.t.file?.(this.absModule(module)) : this.file;
        return file ? this.contextInfo(file, n) : undefined;
      },
      hookContext: (hook, module) => {
        const file = module === "local" ? this.file : this.t.file?.(this.absModule(module));
        // A hand-written module's hook is its Rust function (projectHook), not its React body.
        if (file && file !== this.file && this.t.handHook?.(file.file, hook)) return undefined;
        const d = file?.decls.find((x) => x.kind === "hook" && x.name === hook);
        if (d?.kind !== "hook" || !file || d.locals.length) return undefined;
        const m = !d.hooks.length ? d.returns.trim().match(/^(?:React\.)?useContext\((\w+)\)$/) : null;
        if (m) return this.contextInfo(file, m[1]);
        // `const c = useContext(X); if (!c) throw new Error(msg); return c`: the value, which a
        // reader outside a provider does not get (the throw is a panic with its message).
        const h = d.hooks.length === 1 && d.hooks[0].hook === "useContext" ? d.hooks[0] : undefined;
        const b = h?.binds.length === 1 && !h.pattern ? h.binds[0] : undefined;
        const guards = d.blockers.filter((x) => x.key === "guard-throw");
        const thrown = guards.length === 1 ? guards[0].detail.match(new RegExp(`^throw when !${b}: new Error\\((.*)\\)$`)) : null;
        if (!h || !b || d.returns.trim() !== b || !thrown || d.unknown.length) return undefined;
        const ci = this.contextInfo(file, h.args?.[0]?.trim() ?? "");
        const inner = ci && optOf(ci.type);
        // Its message where it is a literal; one made of the hook's arguments: the hook's name.
        const lit = /^(".*"|'.*')$/.test(thrown[1]) ? (JSON.parse(thrown[1].replace(/^'(.*)'$/, '"$1"')) as string) : `${hook}: outside its provider`;
        return ci && inner ? { ...ci, type: inner, required: lit } : undefined;
      },
      labelsHook: (hook, module) => {
        const file = module === "local" ? this.file : this.t.file?.(this.absModule(module));
        const d = file?.decls.find((x) => x.kind === "hook" && x.name === hook);
        if (!file || d?.kind !== "hook" || d.locals.length || d.params.length !== 1 || d.hooks.length !== 1) return undefined;
        const h = d.hooks[0];
        const inh = h.hook === "useContext" && h.binds.length === 1 && !h.pattern ? h.binds[0] : undefined;
        const own = d.params[0].name;
        const ret = d.returns.trim().replace(/\s+/g, " ");
        if (!inh || (ret !== `${own} ? { ...${inh}, ...${own} } : ${inh}` && ret !== `{ ...${inh}, ...${own} }`)) return undefined;
        const ci = this.contextInfo(file, h.args?.[0]?.trim() ?? "");
        const l = ci && labelsOf(file, ci.type.replace(/^.*::/, ""));
        if (!ci || !l?.context || !new RegExp(`^Partial<\\s*${l.name}\\s*>( \\| undefined)?$`).test(d.params[0].ts)) return undefined;
        return { ci, partial: ci.type.replace(/\w+$/, `Partial${l.name}`) };
      },
      fields: (t) => structs.get(t) ?? this.contextStructs.get(t) ?? this.structJs(t) ?? this.t.libFields?.(t),
      areaEffect: (h, tx) => this.t.areaEffect?.(this.file.file, this.c.name, h, tx),
      libHook: (h, tx) => this.t.libHook?.(h, tx),
      libCall: (f, args, tx) => {
        const m = this.file.imports.find((i) => !i.typeOnly && i.names.includes(f))?.module;
        // A package's, or a project library's (`@/lib/zoom`) an area maps to the crate's runtime.
        return m && !m.startsWith(".") && (!m.startsWith("@/") || m.startsWith("@/lib/")) ? this.t.libCall?.(m, f, args, tx) : undefined;
      },
      variant: (enumName, lit) => {
        const e = this.enumNamed(enumName);
        const v = e?.variants.find((v) => v.literal === lit);
        return v ? `${enumName}::${v.name}` : undefined;
      },
      uses: this.uses,
    };
  }

  /** Data structs of the components it renders from other modules (their props' types), by name. */
  foreignStructs = new Map<string, { path: string; fields: Record<string, string> }>();

  /** Struct types of the contexts this component reads, by name: their fields' types. */
  contextStructs = new Map<string, Record<string, string>>();

  /** The struct types this module's code may name, by Rust name: their members as declared
   * (`field: Type`), from the file's types and consts, the component's props, locals and hooks. */
  structDefs(): Map<string, string[]> {
    const out = new Map<string, string[]>();
    const add = (t: import("../ir.ts").RustType | undefined) => {
      for (const d of [...(t?.defines ?? []), ...(t?.nested ?? [])]) if (d.kind === "struct" && d.name !== "Empty" && !out.has(d.name)) out.set(d.name, d.members);
    };
    for (const d of this.file.decls) {
      if (d.kind === "type" || d.kind === "const") add(d.type);
      if (d.kind === "const" && d.context) add(d.context.value);
      if (d.kind === "component") for (const p of d.props) add(p.type);
    }
    for (const l of this.c.locals) {
      add(l.type);
      for (const t of Object.values(l.types ?? {})) add(t);
    }
    for (const h of this.c.hooks) for (const t of Object.values(h.types ?? {})) add(t);
    return out;
  }

  /** A struct's fields (TS name → Rust type as declared) where this module can make one: a data
   * struct (numbers, strings, flags, the module's enums, other such structs, Options and Vecs of
   * them). Its item is added to the module the first time (dropped again if nothing names it). */
  structFields(name: string, seen = new Set<string>()): Record<string, string> | undefined {
    const foreign = this.foreignStructs.get(name);
    if (foreign) {
      this.uses.add(foreign.path);
      return foreign.fields;
    }
    const labels = labelsOf(this.file, name);
    if (labels && labels.name === name) {
      this.labelsUse(labels);
      return Object.fromEntries(labels.fields.map((f) => [f.ts, f.read]));
    }
    const defs = (this.structCache ??= this.structDefs());
    const members = defs.get(name);
    if (!members || seen.has(name)) return undefined;
    seen.add(name);
    const fields: Record<string, string> = {};
    const data = (t: string): boolean => {
      const inner = optOf(t) ?? vecOf(t);
      if (inner !== undefined) return data(inner);
      if (/^(f64|f32|usize|bool|SharedString|crate::node::Content)$/.test(t)) return true;
      if (this.enumOfType(t)) return true;
      // A struct of itself (a file's `children: ViewerFile[]`): data, as the rest of it is.
      if (seen.has(t)) return true;
      return this.structFields(t, seen) !== undefined;
    };
    for (const m of members) {
      const i = m.indexOf(":");
      const k = m.slice(0, i).trim().replace(/^r#/, "");
      const t = m.slice(i + 1).trim();
      if (!data(t)) return undefined;
      fields[k.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase())] = t;
    }
    const key = `struct:${name}`;
    // A prop's object type is the module's data struct already (made with the props).
    const ofProps = this.file.decls.some((d) => d.kind === "component" && d.exported && d.props.some((p) => p.type.defines?.some((x) => x.kind === "struct" && x.name === name)));
    if (!ofProps && !this.moduleItems.has(key) && ![...this.moduleItems.values()].some((v) => new RegExp(`pub struct ${name} \\{`).test(v))) {
      const body = Object.entries(fields).map(([k, t]) => `    /// Its \`${k}\`.\n    pub ${rustField(snake(k))}: ${t},`);
      this.moduleItems.set(key, `/// agentui's \`${name}\`: a value of its own, made by an object literal.\n#[derive(Debug, Clone, PartialEq, Default)]\npub struct ${name} {\n${body.join("\n")}\n}`);
    }
    return fields;
  }
  structCache?: Map<string, string[]>;

  /** A labels struct of this module as a module item (labels.ts): its defaults agentui's const's,
   * translated with the module's consts in scope. */
  labelsUse(l: LabelsDef) {
    const key = `labels:${l.name}`;
    if (this.moduleItems.has(key)) return;
    this.moduleItems.set(key, "");
    try {
      this.labelsItemOf(l, key);
    } catch (e) {
      this.moduleItems.delete(key);
      throw e;
    }
  }

  labelsItemOf(l: LabelsDef, key: string) {
    const tx = new Tx({ name: (m) => this.moduleConst(m) ?? this.moduleFn(m), struct: (x) => this.structFields(x), fields: (x) => this.structJs(x), variant: this.txVariant, enumOf: (x) => this.enumOfType(x), constText: (x) => this.constText(x), uses: this.uses });
    const values: Record<string, string> = {};
    const fieldOf = (k: string) => l.fields.find((x) => x.ts === k);
    for (const src of l.sources) {
      // Another module's labels: its struct's defaults.
      if (src.kind === "struct") {
        for (const k of src.fields) values[k] = `${src.path}::default().${fieldOf(k)!.field}`;
        continue;
      }
      const init = parse(src.init);
      if (!ts.isObjectLiteralExpression(init)) throw new Todo(`labels ${l.name}: defaults not an object literal`, src.init);
      for (const p of init.properties) {
        // `...defaultLongTextLabels`: the fields it gives, from its labels struct's defaults (the
        // explicit ones after it win, as JS's spread).
        if (ts.isSpreadAssignment(p) && ts.isIdentifier(p.expression)) {
          const o = this.importedLabelsConst(p.expression.text);
          if (!o) throw new Todo(`labels ${l.name}: a spread of ${p.expression.text}`, p.getText());
          for (const k of o.fields) if (src.fields.includes(k)) values[k] = `${o.path}::default().${fieldOf(k)!.field}`;
          continue;
        }
        if (!ts.isPropertyAssignment(p) && !ts.isMethodDeclaration(p)) throw new Todo(`labels ${l.name}: a default of another form`, p.getText());
        const k = p.name.getText();
        const f = fieldOf(k);
        if (!f || !src.fields.includes(k)) continue;
        const v = ts.isPropertyAssignment(p) ? p.initializer : p;
        values[k] = tx.exprAs(v, f.read).code;
      }
    }
    for (const f of l.fields) if (values[f.ts] === undefined) throw new Todo(`labels ${l.name}: no default for ${f.ts}`, l.defaults.init);
    this.moduleItems.set(key, labelsItem(l, values));
  }

  /** A labels const another module exports (`defaultLongTextLabels`): its labels struct's path and fields. */
  importedLabelsConst(name: string): { path: string; fields: string[] } | undefined {
    const imp = this.file.imports.find((i) => i.names.includes(name));
    const other = imp ? this.t.file?.(this.absModule(imp.module)) : undefined;
    const d = other?.decls.find((x) => x.kind === "const" && x.name === name);
    if (!other || d?.kind !== "const") return undefined;
    const l = labelsOf(other, d.type.rust);
    return l ? { path: `${modulePath(this.file.file, other.file)}::${l.name}`, fields: l.fields.map((f) => f.ts) } : undefined;
  }

  /** A literal union's enum named by a type of the module's code (a state's `Motion`): the
   * module's, or made from its definition (the file's types, locals, hooks). */
  enumOfType(name: string): string | undefined {
    if (this.enumNamed(name)) return name;
    const find = (t: import("../ir.ts").RustType | undefined) => [...(t?.defines ?? []), ...(t?.nested ?? [])].find((d) => d.kind === "enum" && d.name === name && d.literals?.length);
    let def: NonNullable<import("../ir.ts").RustType["defines"]>[number] | undefined;
    for (const d of this.file.decls) def ??= d.kind === "type" || d.kind === "const" ? find(d.type) : d.kind === "component" ? d.props.map((p) => find(p.type)).find(Boolean) : undefined;
    for (const l of this.c.locals) def ??= find(l.type) ?? Object.values(l.types ?? {}).map(find).find(Boolean);
    for (const h of this.c.hooks) def ??= Object.values(h.types ?? {}).map(find).find(Boolean);
    if (!def) return undefined;
    this.enums.push({ name, doc: `agentui's \`${def.literals!.map((l) => JSON.stringify(l)).join(" | ")}\`.`, variants: def.literals!.map((l, i) => ({ name: def!.members[i], literal: l, doc: `\`"${l}"\`.`, rename: needsRename(l, def!.members[i]) ? l : undefined })), methods: [] });
    return name;
  }

  /** The enum of a literal union by its literals (in any order): one the module has, or one a type
   * of the file defines (a context's value's field), made a module enum. */
  enumOfLiterals(lits: string[]): string | undefined {
    const key = [...lits].sort().join("|");
    const same = (xs: string[] | undefined) => !!xs && [...xs].sort().join("|") === key;
    const own = [...this.enums, ...this.foreignEnums].find((e) => same(e.variants.map((v) => v.literal)));
    if (own) return own.name;
    const types = this.file.decls.flatMap((d) => (d.kind === "type" || d.kind === "const" ? [d.type, ...(d.kind === "const" && d.context ? [d.context.value] : [])] : d.kind === "component" ? d.props.map((p) => p.type) : []));
    const def = types.flatMap((t) => [...(t?.defines ?? []), ...(t?.nested ?? [])]).find((d) => d.kind === "enum" && same(d.literals));
    return def ? this.enumOfType(def.name) : undefined;
  }

  /** A module-level `const` read by the body: a Rust `const` for a number, flag or string, else a
   * function returning its value (an object made each time it is read). Emitted where it is read
   * (dropped again if nothing does). */
  moduleConst(n: string): Name | undefined {
    const d = this.file.decls.find((x) => x.kind === "const" && x.name === n && x.form === "value");
    if (!d || d.kind !== "const" || !d.init) return undefined;
    // A regular expression (`/\S+/g`, `new RegExp(`..${n}..`, "g")`): a `crate::js::Pattern` made once.
    const re = this.patternConst(n, d.init);
    if (re) return re;
    if (d.type.unresolved) return undefined;
    // A labels struct's defaults: its `Default`.
    const labels = labelsOf(this.file, d.type.rust);
    if (labels && labels.defaults.name === n) {
      this.labelsUse(labels);
      return { read: `${labels.name}::default()`, type: labels.name, kind: "value" };
    }
    const t = jsType(d.type.rust);
    const key = `const:${n}`;
    const upper = n.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toUpperCase();
    const fn = rustIdent(snake(n));
    const lit = (ts: string) => /^-?[\d_.]+$|^true$|^false$|^"[^"\\]*"$|^'[^'\\]*'$/.test(ts.trim());
    const asConst = (t === "f64" || t === "bool") && (lit(d.init) || /^[\w\s+\-*/().]+$/.test(d.init));
    let asStr = t === "SharedString" && lit(d.init);
    let strValue: string | undefined;
    if (t === "SharedString" && !asStr) {
      // A template of other string consts (`${NUL}none`): its text, at compile time.
      try {
        strValue = new Tx({ name: (m) => (m === n ? undefined : this.moduleConst(m)), uses: this.uses, constText: (m) => this.constText(m) }).expr(parse(d.init)).lit;
      } catch (e) {
        if (!(e instanceof Todo)) throw e;
      }
      asStr = strValue !== undefined;
    }
    const read: Name = asConst ? { read: upper, type: t, kind: "value" } : asStr ? { read: `SharedString::from(${upper})`, type: t, kind: "value" } : { read: `${fn}()`, type: t, kind: "value" };
    if (this.moduleItems.has(key)) return read;
    // Translated with the module's other consts in scope (not the component's names).
    const tx = new Tx({ name: (m) => (m === n ? undefined : (this.moduleConst(m) ?? this.moduleFn(m))), struct: (x) => this.structFields(x), fields: (x) => this.structJs(x), variant: this.txVariant, enumOf: (x) => this.enumOfType(x), constText: (x) => this.constText(x), uses: this.uses });
    try {
      if (asStr) {
        this.moduleItems.set(key, `/// agentui's \`${n}\`.\nconst ${upper}: &str = ${JSON.stringify(strValue ?? d.init.trim().slice(1, -1))};`);
        return read;
      }
      const v = tx.exprAs(parse(d.init), t);
      this.moduleItems.set(key, asConst ? `/// agentui's \`${n}\`.\nconst ${upper}: ${t} = ${v.code};` : `/// agentui's \`${n}\`.\nfn ${fn}() -> ${t} {\n    ${v.code}\n}`);
      return read;
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
  }

  /** A module const holding a regular expression: a static `crate::js::Pattern`, its source and
   * flags (a template of the module's consts made once, when first used). */
  patternConst(n: string, init: string): Name | undefined {
    const e = parse(init);
    let source: string;
    let flags: string;
    const upper = n.replace(/([a-z0-9])([A-Z])/g, "$1_$2").toUpperCase();
    const tx = new Tx({ name: (m) => (m === n ? undefined : (this.moduleConst(m) ?? this.moduleFn(m))), uses: this.uses, constText: (x) => this.constText(x) });
    if (ts.isRegularExpressionLiteral(e)) {
      const m = e.text.match(/^\/(.*)\/(\w*)$/s)!;
      source = `${JSON.stringify(m[1])}`;
      flags = m[2];
    } else if (ts.isNewExpression(e) && e.expression.getText() === "RegExp" && e.arguments?.length) {
      try {
        const src = tx.exprAs(e.arguments[0], "SharedString");
        source = src.lit !== undefined ? JSON.stringify(src.lit) : `&${src.code}`;
        const f = e.arguments[1] ? tx.expr(e.arguments[1]) : undefined;
        if (f && f.lit === undefined) return undefined;
        flags = f?.lit ?? "";
      } catch (err) {
        if (!(err instanceof Todo)) throw err;
        return undefined;
      }
    } else return undefined;
    const key = `const:${n}`;
    if (!this.moduleItems.has(key)) this.moduleItems.set(key, `/// agentui's \`${n}\`.\nstatic ${upper}: std::sync::LazyLock<crate::js::Pattern> = std::sync::LazyLock::new(|| crate::js::Pattern::new(${source}, ${JSON.stringify(flags)}));`);
    return { read: `&${upper}`, type: flags.includes("g") ? "Pattern/g" : "Pattern", kind: "value" };
  }

  /** A project hook (`useX` of this file or another of agentui's own components) compiled as a
   * Rust function of closures, its path from here; undefined where it does not compile. */
  projectHook(hook: string, from: string): { path: string; params: string[]; ret: string; accessor: boolean } | undefined {
    const file = from === "local" ? this.file : this.t.file?.(this.absModule(from));
    if (!file || (file !== this.file && file.file.startsWith("src/components/ui/"))) return undefined;
    // A hand-written module's hook: its Rust function, read from the module (hand.ts); its value
    // a struct of accessors (in an Option where the hook gives none outside its provider).
    const hand = file !== this.file ? this.t.handHook?.(file.file, hook) : undefined;
    if (hand) {
      const mod = modulePath(this.file.file, file.file);
      this.accessorTypes.set(hand.struct, hand.accessors);
      this.uses.add(`?${mod}::${hand.struct}`);
      return { path: `${mod}::${hand.fn}`, params: [], ret: hand.ret, accessor: true };
    }
    const d = file.decls.find((x): x is import("../ir.ts").HookIR => x.kind === "hook" && x.name === hook);
    if (!d || (file !== this.file && !d.exported)) return undefined;
    const em = file === this.file ? this : new ComponentEmitter(emptyComponent(), file, this.t, [], [], new Set(), new Map(), new Map());
    const r = em.compileHook(d);
    if (!r) return undefined;
    if (file === this.file && !this.moduleItems.has(`hook:${hook}`)) this.moduleItems.set(`hook:${hook}`, r.item);
    const path = file === this.file ? r.fn : `${modulePath(this.file.file, file.file)}::${r.fn}`;
    // Its value a struct of accessors of the other module: read here by its fields.
    if (r.accessor && file !== this.file) {
      const acc = accessorsOf(file, r.ret);
      if (acc) this.accessorTypes.set(r.ret, acc);
      this.uses.add(`?${modulePath(this.file.file, file.file)}::${r.ret}`);
    }
    return { path, params: r.params, ret: r.ret, accessor: r.accessor };
  }

  /** Hooks being compiled (a hook that calls itself is not compiled). */
  compiling = new Set<string>();

  /** A hook of this file as a Rust function: its parameters closures (`impl Fn() -> T + Copy`), its
   * body lowered as a component's, its value a closure of its return (a struct of accessors is
   * returned as it is). */
  compileHook(d: import("../ir.ts").HookIR): { fn: string; item: string; params: string[]; ret: string; accessor: boolean } | undefined {
    if (!d.source || !d.returnType || d.returnType.unresolved || d.unknown.length || this.compiling.has(d.name)) return undefined;
    this.compiling.add(d.name);
    try {
      const fn = rustIdent(snake(d.name));
      const params: string[] = [];
      const sigs: string[] = [];
      const names = new Map<string, Name>();
      for (const p of d.params) {
        if (p.type.unresolved) return undefined;
        const t = jsType(p.type.rust);
        const id = rustIdent(snake(p.name));
        params.push(t);
        sigs.push(`${id}: impl Fn() -> ${t} + Copy + 'static`);
        names.set(p.name, { read: `${id}()`, type: t, kind: "value", enumName: this.enumOfType(optOf(t) ?? t) });
      }
      const base = this.txScope();
      const scope: TxScope = { ...base, name: (n) => names.get(n) ?? base.name(n) };
      const low = lowerBody({ ...emptyComponent(), name: d.name, hooks: d.hooks, locals: d.locals }, scope, () => false);
      if (process.env.TSX2RS_DEBUG && low.gaps.length) console.error(`hook ${d.name}: ${low.gaps.map((g) => g.what).join("; ")}`);
      if (low.gaps.length) return undefined;
      const ret = jsType(d.returnType.rust);
      const accessor = !!scope.accessors?.(ret);
      const tx = new Tx({ ...scope, name: (n) => low.names.get(n) ?? scope.name(n) });
      const v = tx.exprAs(parse(d.source), ret).code;
      const body = [...low.prelude, accessor ? v : `move || ${v}`].join("\n");
      const item = `/// agentui's \`${d.name}\`: a function of its arguments (each a closure) whose value is ${accessor ? "the struct of accessors" : "a closure of what it returns"}.\npub fn ${fn}(${sigs.join(", ")}) -> ${accessor ? ret : `impl Fn() -> ${ret} + Copy + 'static`} {\n${body}\n}`;
      return { fn, item, params, ret, accessor };
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      if (process.env.TSX2RS_DEBUG) console.error(`hook ${d.name}: ${e.message}: ${e.ts}`);
      return undefined;
    } finally {
      this.compiling.delete(d.name);
    }
  }

  /** A struct of accessors whose memos hold a literal union the module's props already have as an
   * enum (a context's `state: State` given a VoiceMode's `state: VoiceModeState`): that enum, so the
   * provider gives its props' values as they are. */
  sameEnums(acc: Record<string, Accessor> | undefined): Record<string, Accessor> | undefined {
    if (!acc) return acc;
    const lits = (name: string) => {
      const find = (t: import("../ir.ts").RustType | undefined) => [...(t?.defines ?? []), ...(t?.nested ?? [])].find((d) => d.kind === "enum" && d.name === name && d.literals?.length);
      for (const d of this.file.decls) {
        const f = d.kind === "type" || d.kind === "const" ? find(d.type) : undefined;
        if (f) return f.literals!;
      }
      return undefined;
    };
    const out: Record<string, Accessor> = {};
    for (const [k, a] of Object.entries(acc)) {
      if (a.kind !== "memo") {
        out[k] = a;
        continue;
      }
      const inner = optOf(a.type) ?? a.type;
      const ls = this.enumNamed(inner) ? undefined : lits(inner);
      const same = ls && this.enums.find((e) => e.variants.length === ls.length && ls.every((l) => e.variants.some((v) => v.literal === l)));
      out[k] = same ? { kind: "memo", type: a.type.replace(inner, same.name) } : a;
    }
    return out;
  }

  /** Structs of accessors this module's code reads (its contexts' values that hold functions). */
  accessorTypes = new Map<string, Record<string, import("./stmt.ts").Accessor>>();

  /** A struct of accessors as a module item: `Memo`s and stored functions, `Copy`. */
  accessorItem(name: string, acc: Record<string, import("./stmt.ts").Accessor>) {
    const key = `accessor:${name}`;
    if (this.moduleItems.has(key)) return;
    const fields = Object.entries(acc).map(([k, a]) => {
      if (a.kind === "memo") this.structFields(optOf(a.type) ?? vecOf(a.type) ?? a.type) ?? this.enumOfType(optOf(a.type) ?? a.type);
      const t = a.kind === "memo" ? `Memo<${a.type}>` : a.optional ? optionalFnField(a.args, a.ret) : `Stored<std::rc::Rc<${fnType(a.args, a.ret)}>>`;
      return `    /// Its \`${k}\`.\n    pub ${rustField(snake(k))}: ${t},`;
    });
    this.moduleItems.set(key, `/// agentui's \`${name}\`: a context's value that holds functions, as a struct of accessors (a memo per value, a stored function per function).\n#[derive(Clone, Copy)]\npub struct ${name} {\n${fields.join("\n")}\n}`);
  }

  /** A module const object literal's entries (key → its value's source), read by a key of a
   * literal union's enum (`tones[status]`) as a `match`. */
  recordEntries(n: string): Record<string, string> | undefined {
    const d = this.file.decls.find((x) => x.kind === "const" && x.name === n);
    if (!d || d.kind !== "const" || !d.init) return undefined;
    const o = parse(d.init);
    if (!ts.isObjectLiteralExpression(o)) return undefined;
    const out: Record<string, string> = {};
    for (const p of o.properties) {
      if (!ts.isPropertyAssignment(p) || !(ts.isIdentifier(p.name) || ts.isStringLiteral(p.name))) return undefined;
      out[p.name.text] = p.initializer.getText();
    }
    return out;
  }

  /** A string const's text, where it is one known at compile time. */
  constText(n: string): string | undefined {
    const d = this.file.decls.find((x) => x.kind === "const" && x.name === n && x.form === "value");
    if (!d || d.kind !== "const" || !d.init) return undefined;
    const m = d.init.trim().match(/^"([^"\\]*)"$|^'([^'\\]*)'$/);
    if (m) return m[1] ?? m[2];
    try {
      return new Tx({ name: () => undefined, constText: (x) => (x === n ? undefined : this.constText(x)) }).expr(parse(d.init)).lit;
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
  }

  /** A module function the body calls (`projectNames(xs)`): a Rust `fn` of its typed parameters,
   * its body translated as a callback's. */
  moduleFn(n: string): Name | undefined {
    const d = this.file.decls.find((x) => x.kind === "function" && x.name === n);
    if (!d || d.kind !== "function" || !d.source || d.returns.unresolved || d.params.some((p) => p.type.unresolved)) return undefined;
    const fn = rustIdent(snake(n));
    const ret = jsType(d.returns.rust);
    const name: Name = { read: fn, type: "Fn", kind: "fn", ret };
    const key = `fn:${n}`;
    if (this.moduleItems.has(key)) return this.moduleItems.get(key) ? name : undefined;
    this.moduleItems.set(key, "");
    const tx = new Tx({ name: (m) => (m === n ? name : this.moduleConst(m)), struct: (x) => this.structFields(x), fields: (x) => this.structJs(x), variant: this.txVariant, enumOf: (x) => this.enumOfType(x), constText: (x) => this.constText(x), uses: this.uses });
    try {
      const f = parse(d.source);
      if (!ts.isArrowFunction(f) && !ts.isFunctionExpression(f)) return undefined;
      const names: Record<string, Name> = {};
      const ps = d.params.map((p) => {
        const t = jsType(p.type.rust);
        names[p.name] = { read: isCopy(t) ? rustIdent(snake(p.name)) : `${rustIdent(snake(p.name))}.clone()`, type: t, kind: "value", enumName: this.enumOfType(t.replace(/^Option<(.*)>$/, "$1")) };
        return `${rustIdent(snake(p.name))}: ${t}`;
      });
      const body = tx.within(names, () => (ret === "()" ? tx.fnBody(f, {}) : `{ ${tx.lambdaBody(f, ret).code} }`));
      this.moduleItems.set(key, `/// agentui's \`${n}\`.\nfn ${fn}(${ps.join(", ")})${ret === "()" ? "" : ` -> ${ret}`} ${body}`);
      return name;
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      this.moduleItems.delete(key);
      return undefined;
    }
  }

  /** A struct's fields as JS reads them (numbers `f64`). */
  structJs(name: string): Record<string, string> | undefined {
    const f = this.structFields(name);
    return f && Object.fromEntries(Object.entries(f).map(([k, t]) => [k, jsType(t)]));
  }

  txVariant = (enumName: string, lit: string) => {
    const e = this.enumNamed(enumName);
    const v = e?.variants.find((v) => v.literal === lit);
    return v ? `${enumName}::${v.name}` : undefined;
  };

  /** A React context of `file` (this module's or another's): the Rust type a provider gives
   * (`XContext(Memo<T>)`, module item made by emitFile), its value's type and its default. */
  /** A provider's value (`value={x}`) as Rust of the context's type: a node made where it is
   * placed (`null` none), else the translated expression. */
  contextValue(va: AttrIR, info: import("./stmt.ts").ContextInfo, tx: Tx): { code: string; type: string } {
    const text = va.value!.trim();
    if (info.type === "crate::node::Node") {
      if (/^(null|undefined|false)$/.test(text)) return { code: "crate::node::Node::none()", type: info.type };
      const jsx = va.jsx ?? (/^\w+$/.test(text) ? this.c.locals.find((l) => l.name === text && l.form === "element")?.jsx : undefined);
      if (jsx) return { code: `crate::node::Node::new(move || ${this.element(jsx, false) || "view().hidden()"})`, type: info.type };
      const f = /^\w+$/.test(text) ? this.fields.find((x) => x.tsName === text && x.inner === "Slot") : undefined;
      if (f) throw new Todo("a slot given to a context (a Slot is placed by its own component alone)", text);
    }
    return tx.exprText(text, info.type);
  }

  contextInfo(file: FileIR, name: string): import("./stmt.ts").ContextInfo | undefined {
    const d = file.decls.find((x) => x.kind === "const" && x.name === name && x.form === "context");
    if (!d || d.kind !== "const" || !d.context) return undefined;
    const mod = file === this.file ? "" : modulePath(this.file.file, file.file);
    const v = d.context.value;
    const item = contextItem(name, v.rust);
    const path = mod ? `${mod}::${item}` : item;
    const sname = optOf(v.rust) ?? v.rust;
    // A labels struct with its defaults (`createContext<XLabels>(defaultLabels)`): the struct, its
    // `Default` agentui's const (labels.ts).
    const lab = labelsOf(file, sname);
    if (lab?.context === name) {
      if (file === this.file) this.labelsUse(lab);
      const type = mod ? `${mod}::${sname}` : sname;
      return { path, type, default: `${type}::default()` };
    }
    // A value that holds functions: a struct of accessors, given as it is.
    const acc = this.sameEnums(accessorsOf(file, sname));
    if (acc) {
      if (!/^(null|undefined)$/.test(d.context.default.trim()) || optOf(v.rust) === undefined) return undefined;
      this.accessorTypes.set(sname, acc);
      // Imported only where the code names the type (`?`: resolved by emitFile).
      if (mod) this.uses.add(`?${mod}::${sname}`);
      else this.accessorItem(sname, acc);
      return { path, type: `Option<${sname}>`, default: "None", accessors: true };
    }
    // A node (`createContext<ReactNode>(null)`) or an element a portal fills (`HTMLElement`):
    // crate::node's.
    const nodeT = nodeContextType(v);
    if (nodeT) return { path, type: nodeT, default: nodeT === "crate::node::Node" ? "crate::node::Node::none()" : "None" };
    if (v.unresolved) return undefined;
    const en = v.defines?.find((x) => x.kind === "enum");
    for (const st of v.defines ?? []) if (st.kind === "struct") this.contextStructs.set(st.name, Object.fromEntries(st.members.map((m) => m.split(/:\s*(?!:)(?<!::\s*)/)).map(([k, t]) => [k.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase()), jsType(t)])));
    const type = jsType(v.rust);
    if (en && mod) this.uses.add(`${mod}::${en.name}`);
    if (en) {
      const lit = d.context.default.trim().match(/^["'](.*)["']$/)?.[1];
      const i = lit === undefined ? -1 : (en.literals ?? []).indexOf(lit);
      if (i < 0) return undefined;
      if (!this.foreignEnums.some((e) => e.name === en.name) && !this.enums.some((e) => e.name === en.name)) {
        this.foreignEnums.push({ name: en.name, doc: "", variants: (en.literals ?? []).map((l, j) => ({ name: en.members[j], literal: l, doc: "" })), methods: [] });
      }
      return { path, type: en.name, enumName: en.name, default: `${en.name}::${en.members[i]}` };
    }
    try {
      const dv = new Tx({ name: () => undefined }).exprText(d.context.default, type);
      return { path, type, default: dv.code };
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
  }

  /** A callback prop the component awaits (`await onCreateFolder(parent, name)`, a promise the app
   * returns): the event with its arguments by name and a reply (crate::answer), as the future of
   * the app's answer. */
  awaitEvent(n: string, args: { code: string; type: string }[]): { code: string; type: string } | undefined {
    const p = this.c.props.find((x) => (x.name === n || x.local === n) && x.role === "callback");
    if (p) n = p.name;
    if (!p || !/^on[A-Z]/.test(n)) return undefined;
    const m = p.type.rust.replace(/^Option<(.*)>$/, "$1").match(/^Callback<\((.*?),?\), (.*)>$/);
    if (!m) return undefined;
    // What the promise resolves to (`Promise<void> | void`: nothing).
    const out = m[2].match(/Future<Output = (.*?)>/)?.[1] ?? m[2];
    const ret = jsType(out.replace(/^Option<(.*)>$/, "$1"));
    if (ret !== "()" && !/^(f64|bool|SharedString)$/.test(ret)) return undefined;
    const types = m[1] ? m[1].split(/,\s*/).map(jsType) : [];
    // The parameters' names, from the TS signature (`(parent: ViewerFile, name: string) => ..`).
    const sig = p.ts.match(/\(([^()]*)\)\s*=>/)?.[1] ?? "";
    const names = sig.split(",").map((x) => x.trim().replace(/[?]?:.*$/, "")).filter(Boolean);
    if (names.length !== types.length || args.length !== types.length) return undefined;
    const fields = names.map((x, i) => ({ name: rustField(snake(x)), rust: types[i] }));
    const name = n.slice(2);
    const reply = `crate::answer::Reply<${ret}>`;
    const ev = this.events.find((e) => e.name === name);
    if (!ev) this.events.push({ name, doc: `agentui's \`${n}\`, awaited: answer with its \`reply\` (crate::answer) when the work is done.`, fields: [...fields, { name: "reply", rust: reply }], react: n });
    else if (!ev.fields) return undefined;
    this.callbacks.add(n);
    const sets = fields.map((f, i) => `${f.name}: ${this.coerceArg(args[i], f.rust)}`);
    return { code: `{ let (reply, replied) = crate::answer::reply::<${ret}>(); cx.emit(${this.c.name}Event::${name} { ${[...sets, "reply"].join(", ")} }); replied }`, type: `Future<Result<${ret}, SharedString>>` };
  }

  coerceArg(a: { code: string; type: string }, want: string): string {
    if (a.type === want) return a.code;
    return new Tx({ name: () => undefined }).coerce(a, want);
  }

  /** Whether the app gives the callback prop `n` (api.json `given`: a flag prop the TSX face sets,
   * as Badge's `pressable`): its read, undefined where the pack names none. */
  givenFlag(n: string): string | undefined {
    const p = this.c.props.find((x) => (x.name === n || x.local === n) && x.role === "callback");
    const flag = p ? this.t.api?.(this.file.file)?.given?.[p.name] : undefined;
    if (!flag) return undefined;
    const f = this.fields.find((x) => x.tsName === flag) ?? this.addField({ tsName: flag, rust: "bool", doc: `Whether the app listens to \`${p!.name}\` (TSX: set by the face from whether it is given).` });
    if (!f.attrs.length) f.attrs = ["#[prop(default)]"];
    return `props.${f.field}.get()`;
  }

  /** A callback prop called in a handler or effect: an Event variant (`onClose()` → `Close`). */
  callEvent(n: string, args: { code: string; type: string }[]): string | undefined {
    const p = this.c.props.find((x) => (x.name === n || x.local === n) && x.role === "callback");
    if (p) n = p.name;
    if (!p || !/^on[A-Z]/.test(n) || args.length > 1) return undefined;
    const m = (optOf(p.type.rust) ?? p.type.rust).match(/^Callback<\((.*?),?\), (.*)>$/);
    if (!m || m[2] !== "()") return undefined;
    const argT = m[1] ? jsType(m[1]) : undefined;
    if ((argT === undefined) !== (args.length === 0)) return undefined;
    const name = n.slice(2);
    if (!this.events.some((e) => e.name === name)) this.events.push({ name, doc: `agentui's \`${n}\`.`, args: argT ? { name: "value", rust: argT } : undefined, react: n });
    this.callbacks.add(n);
    if (!argT) return `cx.emit(${this.c.name}Event::${name})`;
    const a = args[0];
    if (a.type !== argT && !(a.type === "f64" && /^f(32|64)$/.test(argT))) return undefined;
    return `cx.emit(${this.c.name}Event::${name}(${unparenArg(a.code)}))`;
  }

  enumFor(prop: PropIR): EnumDef | undefined {
    const def = prop.type.defines?.find((d) => d.kind === "enum");
    if (!def) return undefined;
    // A mixed union's non-literal members (`size: "sm" | number`) are not variants: reported.
    const literals = def.literals ?? def.members.filter((m) => !m.includes("(")).map((m) => m.toLowerCase());
    if (!def.literals && def.members.some((m) => m.includes("("))) this.gap("class", `prop ${prop.name}: its non-literal members (${def.members.filter((m) => m.includes("(")).join(", ")})`, prop.ts);
    // A library's or an anonymous union: named after the component and prop.
    // A union the module names (`type Tone = "plain" | "loud"`) keeps its name: a context of it
    // and the props giving it are one type.
    const alias = this.file.decls.some((d) => d.kind === "type" && d.name === prop.ts.trim() && d.name === def.name);
    const name = def.name === pascal(prop.name) && !alias ? `${this.c.name}${pascal(prop.name)}` : def.name;
    let e = this.enums.find((x) => x.name === name);
    if (!e) {
      e = {
        name,
        doc: `A ${this.c.name}'s \`${prop.name}\`.`,
        variants: literals.map((lit) => {
          const n = variantName(lit);
          return { name: n, literal: lit, doc: `\`"${lit}"\`.`, rename: needsRename(lit, n) ? lit : undefined };
        }),
        methods: [],
      };
      this.enums.push(e);
    }
    const d = prop.default ? literal(prop.default) : undefined;
    if (d?.kind === "string") e.default = JSON.parse(d.rust);
    // A cva variant passed on as it is (`alertVariants({ variant })`): its `defaultVariants`' value.
    if (!d) {
      const cva = [...this.variantsDecls.values()].find((v) => v.variants[prop.name] && v.defaults[prop.name] !== undefined && literals.every((l) => l in v.variants[prop.name]));
      if (cva) e.default = cva.defaults[prop.name];
    }
    return e;
  }

  /** Props: the React component's declared ones, minus what the API drops, plus what it adds. */
  props() {
    const drop = new Set(["className", "class", "style", "ref", "render", "asChild", ...(this.api?.dropProps ?? [])]);
    for (const p of this.c.props) {
      if (p.inherited || drop.has(p.name) || p.role === "class" || p.role === "ref" || p.role === "style") continue;
      if (p.role === "children") {
        // `children: string`: a string prop (porting-rust.md, Props), shown as one text.
        if ((optOf(p.type.rust) ?? p.type.rust) === "SharedString" && !p.type.unresolved) {
          this.stringChildren = true;
          this.fields.push({ tsName: "children", field: "children", rust: p.optional ? "Prop<Option<SharedString>>" : "Prop<SharedString>", inner: "SharedString", doc: "Its text.", attrs: [], kind: p.optional ? "option" : "value" });
          continue;
        }
        this.needsChildren = true;
        continue;
      }
      const field = rustIdent(snake(p.name));
      const doc = `agentui's \`${p.name}\`${p.default ? ` (default \`${p.default}\`)` : ""}.`;
      // `number | OffsetFunction`: the number; a function value has no form here (reported).
      const literalsToo = p.type.defines?.some((d) => d.kind === "enum" && d.members.some((m) => !m.includes("(")));
      if (/^number \|/.test(p.ts) && !literalsToo && (p.type.unresolved || p.type.defines?.some((d) => d.members.some((m) => m.includes("("))))) {
        this.gap("class", `prop ${p.name}: its function form`, p.ts);
        const d = p.default ? literal(p.default) : undefined;
        this.fields.push({ tsName: p.name, field, rust: "Prop<f32>", inner: "f32", doc, attrs: [d ? `#[prop(default = ${d.rust})]` : "#[prop(default)]"], kind: "value" });
        continue;
      }
      const e = this.enumFor(p);
      if (e) {
        // Optional with no default: its absence means something (porting-rust.md, Props).
        // So with a required prop that may be `undefined` (`status: Status | undefined`).
        if (!e.default && (p.optional || p.undefinable)) {
          this.fields.push({ tsName: p.name, field, rust: `Prop<Option<${e.name}>>`, inner: e.name, doc, attrs: [], kind: "option", enumName: e.name });
          continue;
        }
        this.fields.push({ tsName: p.name, field, rust: `Prop<${e.name}>`, inner: e.name, doc, attrs: e.default ? ["#[prop(default)]"] : [], kind: "enum", enumName: e.name });
        continue;
      }
      // Labels (`Partial<XLabels>`): the whole struct, agentui's defaults (labels.ts).
      // `Partial<Pick<XLabels, "a" | "b">>`: XLabels' struct too (the fields it reads are among them).
      const picked = p.ts.match(/^Partial<Pick<(\w+),/)?.[1];
      const labels = labelsOf(this.file, optOf(p.type.rust) ?? p.type.rust) ?? (picked ? labelsOf(this.file, picked) : undefined);
      if (labels) {
        try {
          this.labelsUse(labels);
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          this.gaps.push({ component: this.c.name, kind: "todo", what: `prop ${p.name}: ${e.message}`, ts: p.ts });
          continue;
        }
        // A context's labels (`Partial<XLabels>`): the partial, set over the labels around it.
        if (labels.context && /^Partial</.test(p.ts)) {
          const partial = `Partial${labels.name}`;
          this.fields.push({ tsName: p.name, field, rust: `Prop<${partial}>`, inner: partial, doc: `agentui's \`${p.name}\`: the words it sets over the ones its \`${labels.context}\` gives (agentui's \`${labels.defaults.name}\` outside one).`, attrs: ["#[prop(default)]"], kind: "value" });
          continue;
        }
        this.fields.push({ tsName: p.name, field, rust: `Prop<${labels.name}>`, inner: labels.name, doc: `agentui's \`${p.name}\`: its words, agentui's \`${labels.defaults.name}\` unless given.`, attrs: ["#[prop(default)]"], kind: "value" });
        continue;
      }
      // A JSX prop placed in the component's own views is a Slot (porting-rust.md, Props).
      // A list of nodes (`facts: readonly ReactNode[]`): their text, a node a value shows
      //.
      const num = this.t.api?.(this.file.file)?.numbers?.[p.name];
      const inner = num ?? p.type.rust.replace(/^Option<(.*)>$/, "$1").replace(/^AnyElement$/, "Slot").replace(/^Vec<AnyElement>$/, "Vec<SharedString>");
      // `number | OffsetFunction`: the number; a function value has no form here (reported).
      if (p.type.unresolved && /^number \|/.test(p.ts)) {
        this.gap("class", `prop ${p.name}: its function form`, p.ts);
        const d = p.default ? literal(p.default) : undefined;
        this.fields.push({ tsName: p.name, field, rust: "Prop<f32>", inner: "f32", doc, attrs: [d ? `#[prop(default = ${d.rust})]` : "#[prop(default)]"], kind: "value" });
        continue;
      }
      // A callback returning a promise is an event the component awaits (awaitEvent), not a field.
      if (p.role === "callback" && /Future<Output/.test(p.type.rust)) continue;
      // Any other callback prop is an event; whether the app gives it (`onBack && <ViewerBack/>`) a
      // flag, `has_back`, which a TSX face sets while the handler is given (porting-rust.md, "TSX
      // faces";). Declared only where the body tests it.
      if (p.role === "callback" && /^on[A-Z]/.test(p.name) && /^(Option<)?Callback<\((?:[^()]*|\w+<[^()]*>),?\), \(\)>>?$/.test(p.type.rust)) {
        const named = this.t.api?.(this.file.file)?.given?.[p.name];
        if (named) continue;
        this.fields.push({ tsName: p.name, field: `has_${rustIdent(snake(p.name.slice(2)))}`, rust: "Prop<bool>", inner: "bool", doc: `Whether the app listens to \`${p.name}\` (agentui shows its control only then; a TSX face sets it while the handler is given).`, attrs: ["#[prop(default)]"], kind: "bool", quiet: true });
        continue;
      }
      if (p.type.unresolved) {
        this.gaps.push({ component: this.c.name, kind: "todo", what: `prop ${p.name}: ${p.type.unresolved}`, ts: p.ts });
        continue;
      }
      // An optional flag whose absence the code tests (`visible === undefined`): three states.
      // So with one that is a controlled value whose absence gives way to state (`openProp ?? open`).
      const absent = `\\b(?:${p.name}${p.local ? `|${p.local}` : ""})(?: [!=]== undefined\\b| \\?\\? )`;
      if (inner === "bool" && p.optional && !p.default && new RegExp(absent).test(JSON.stringify([this.c.locals, this.c.returns, this.c.hooks]))) {
        this.fields.push({ tsName: p.name, field, rust: "Prop<Option<bool>>", inner, doc, attrs: [], kind: "option" });
      } else if (inner === "bool") {
        this.fields.push({ tsName: p.name, field, rust: "Prop<bool>", inner, doc, attrs: [p.default === "true" ? "#[prop(default = true)]" : "#[prop(default)]"], kind: "bool" });
      } else if (p.default && inner === "Slot") {
        // An element prop with a default (`icon = <Icon/>`, `title = labels.x`): an Option, the
        // default placed while the app gives none.
        this.fields.push({ tsName: p.name, field, rust: "Prop<Option<Slot>>", inner, doc, attrs: [], kind: "option", slotDefault: p.default });
      } else if (p.default && /\bnull\b/.test(p.ts) && literal(p.default)?.kind === "string") {
        // A default that `null` turns off (`sheetDescription = ".."`, `null` for none): an Option.
        this.fields.push({ tsName: p.name, field, rust: `Prop<Option<${inner}>>`, inner, doc, attrs: [`#[prop(default = Some(${literal(p.default)!.rust}.into()))]`], kind: "option" });
      } else if (p.default) {
        const d = literal(p.default);
        let v = d?.rust;
        if (d?.kind === "string") v = `${d.rust}.into()`;
        // Another value (`label = defaultViewerLabels.back`): translated, as a field's default.
        if (!d) {
          try {
            v = new Tx(this.txScope()).exprAs(parse(p.default), inner).code;
          } catch (e) {
            if (!(e instanceof Todo)) throw e;
          }
        }
        if (d?.kind === "number" && /^(usize|u32|i32|i64|u64)$/.test(inner)) v = d.rust.replace(/\.0$/, "");
        if (d?.kind === "number" && /^f(32|64)$/.test(inner) && !v!.includes(".")) v = `${v}.0`;
        // A list of string literals (`widths = ["w-4/5", "w-3/5"]`): that Vec, not an empty one.
        const strs = !d && inner === "Vec<SharedString>" ? p.default.trim().match(/^\[((?:\s*"[^"\\]*"\s*,?)*)\]$/) : null;
        if (strs) v = `vec![${[...strs[1].matchAll(/"([^"\\]*)"/g)].map((m) => `SharedString::from(${JSON.stringify(m[1])})`).join(", ")}]`;
        this.fields.push({ tsName: p.name, field, rust: `Prop<${inner}>`, inner, doc, attrs: [v ? `#[prop(default = ${v})]` : "#[prop(default)]"], kind: "value" });
      } else if (p.optional || inner === "Slot") {
        // A slot is an Option in nsh's props even when React requires it.
        const attrs = p.name === "testID" ? ['#[prop(rename = "testID")]'] : [];
        this.fields.push({ tsName: p.name, field, rust: `Prop<Option<${inner}>>`, inner, doc, attrs, kind: "option" });
      } else {
        this.fields.push({ tsName: p.name, field, rust: `Prop<${inner}>`, inner, doc, attrs: [], kind: "value" });
      }
    }
  }

  /** A module const holding classes, as a class expression: a string, a template of such consts, or
   * `cn(..)` of strings and such consts. Undefined for anything else (a local, a computed value). */
  constClass(name: string, seen: Set<string>): ClassIR | undefined {
    if (seen.has(name) || this.c.props.some((p) => p.name === name)) return undefined;
    // A body const of static classes (`const side = cn(viewerOverContent, "inset-y-0")`) too.
    const local = this.c.locals.find((l) => l.name === name);
    if (local && (local.form !== "static" || !local.init || !/^cn\(/.test(local.init.trim()))) return undefined;
    const d = (local ?? this.file.decls.find((x) => x.kind === "const" && x.name === name)) as { init?: string } | undefined;
    if (!d?.init) return undefined;
    seen.add(name);
    const of = (n: ts.Node): ClassIR | undefined => {
      if (ts.isParenthesizedExpression(n)) return of(n.expression);
      if (ts.isStringLiteral(n) || ts.isNoSubstitutionTemplateLiteral(n)) return { k: "lit", v: n.text };
      if (ts.isIdentifier(n)) return this.constClass(n.text, seen);
      if (ts.isTemplateExpression(n)) {
        const parts: ClassIR[] = [{ k: "lit", v: n.head.text }];
        for (const sp of n.templateSpans) {
          const e = of(sp.expression);
          if (!e) return undefined;
          parts.push(e, { k: "lit", v: sp.literal.text });
        }
        return { k: "cn", fn: "cn", args: parts };
      }
      if (ts.isCallExpression(n) && ts.isIdentifier(n.expression) && n.expression.text === "cn") {
        const args = n.arguments.map(of);
        return args.every((a) => a) ? { k: "cn", fn: "cn", args: args as ClassIR[] } : undefined;
      }
      return undefined;
    };
    try {
      return of(parse(d.init));
    } catch {
      return undefined;
    }
  }

  /** The class expression of an element → style parts and variant calls. */
  classes(cls: ClassIR | undefined, rule: ElementRule | undefined, parts: StylePart[], variants: VariantCall[], when?: string) {
    if (!cls) return;
    switch (cls.k) {
      case "lit":
        // An owner's classes for its children by place (`*:not-last:hidden`): crate::places.
        // (A class for all of them is taken under a condition of its own here: a bar's `*:shrink-0`.)
        for (const tok of cls.v.split(/\s+/).filter(Boolean)) if (!(this.elRoot && /(^|:)\*:/.test(tok) && this.placeToken(tok, rule, when, true))) this.token(tok, rule, parts, when);
        return;
      case "cn":
        for (const a of cls.args) this.classes(a, rule, parts, variants, when);
        return;
      case "ref":
        // The trailing className: host props reach the root natively; an inner element's (a
        // Trigger inside its Header) is a `class` prop the element takes.
        if (cls.name === "className") {
          if (!this.elRoot && !this.regionHost) {
            const f = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for the element agentui's `className` styles." });
            parts.push({ lowered: { token: "className", status: "typed", refine: [], conds: [], call: { method: "app_class", args: [{ k: "const", rust: `props.${f.field}` }] } }, when });
          }
          return;
        }
        {
          // A module const of classes (`const viewerTool = cn(touch, "rounded-full ..")`): its tokens.
          const c = this.constClass(cls.name, new Set());
          if (c) {
            this.classes(c, rule, parts, variants, when);
            return;
          }
        }
        // A name holding a class string at run time (a prop, a row's `width`): the app's classes,
        // parsed by nsh (once per distinct string), after the element's own.
        if (!parts.some((p) => p.lowered.call?.method === "app_class")) {
          try {
            const v = new Tx(this.txScope()).exprAs(parse(cls.name), "SharedString");
            parts.push({ lowered: { token: cls.name, status: "typed", refine: [], conds: [], call: { method: "app_class", args: [{ k: "const", rust: `move || Some(${v.code})` }] } }, when });
            return;
          } catch (e) {
            if (!(e instanceof Todo)) throw e;
          }
        }
        this.gap("class", `class reference ${cls.name}`, cls.name);
        return;
      case "cond": {
        let c: string;
        try {
          c = cond(cls.test, this.scope());
        } catch (e) {
          this.gap("class", "class condition", cls.test);
          return;
        }
        const k = constant(c);
        if (k !== undefined) {
          // A compile-time condition: the branch it takes.
          if (k) this.classes(cls.then, rule, parts, variants, when);
          else if (cls.else) this.classes(cls.else, rule, parts, variants, when);
          return;
        }
        const w = when ? `${when} && ${c}` : c;
        this.classes(cls.then, rule, parts, variants, w);
        if (cls.else) this.classes(cls.else, rule, parts, variants, when ? `${when} && ${negate(c)}` : negate(c));
        return;
      }
      case "variants": {
        const decl = this.variantsDecls.get(cls.fn);
        if (!decl) {
          this.gap("class", "variants call", `${cls.fn}(${cls.args})`);
          return;
        }
        this.variantsCall(decl, cls.args, rule, parts, variants);
        return;
      }
      default:
        this.gap("class", `class expression ${cls.k}`, JSON.stringify(cls));
    }
  }

  /** Whether a data attribute of expression `expr` says `v` (CSS's `[data-k=v]`): `String(x)` and
   * `x === undefined ? undefined : String(x)` compare x itself (`true`/`false` for a flag). */
  dataCond(expr: string, v: string): string | undefined {
    let x = expr.trim();
    const m = x.match(/^(\w+) === undefined \? undefined : String\(\1\)$/) ?? x.match(/^String\((\w+)\)$/);
    if (m) x = m[1];
    const lit = v === "true" || v === "false" || /^-?\d+(\.\d+)?$/.test(v) ? v : JSON.stringify(v);
    try {
      return new Tx(this.txScope()).cond(parse(`(${x}) === ${lit}`));
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
  }

  gap(kind: Gap["kind"], what: string, ts: string) {
    this.gaps.push({ component: this.c.name, kind, what, ts });
  }

  /** The component's own root group (`group/name` on the root) and the data attributes of its body's
   * expressions on it (`data-wide={wide || undefined}`), by name. */
  ownGroups?: Map<string, Map<string, string>>;

  /** `group-data-k/name:`, `group-data-[k]/name:` or `group-data-[k=v]/name:` of this component's own
   * root group whose `data-k` is an expression (not a prop: those are the module's group context):
   * its condition, or undefined. */
  ownGroupRead(v: string): string | undefined {
    if (!this.ownGroups) {
      this.ownGroups = new Map();
      const root = this.c.returns.length === 1 ? this.c.returns[0].jsx : undefined;
      if (root?.k === "el") {
        const name = classLits(root.attrs.find((a) => a.form === "class")?.class).map((t) => t.match(/^group\/([\w-]+)$/)?.[1]).find(Boolean);
        const props = new Set(this.c.props.map((p) => p.local ?? p.name));
        const data = new Map<string, string>();
        for (const a of root.attrs) {
          const k = a.name.match(/^data-([\w-]+)$/)?.[1];
          if (!k || k === "slot" || a.form !== "data" || !a.value || a.str || (/^\w+$/.test(a.value) && props.has(a.value))) continue;
          data.set(k, a.value);
        }
        if (name && data.size) this.ownGroups.set(name, data);
      }
    }
    const m = v.match(/^group-data-(?:\[([\w-]+)(?:=([\w-]+))?\]|([a-z][\w-]*))\/([\w-]+)$/);
    const expr = m && this.ownGroups.get(m[4])?.get(m[1] ?? m[3]);
    if (!m || !expr) return undefined;
    // `x || undefined` (an attribute present only while x holds): x.
    const x = expr.trim().replace(/\s*\|\|\s*undefined$/, "");
    try {
      return new Tx(this.txScope()).cond(parse(m[2] === undefined ? x : valueIs(x, m[2])));
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
  }

  /** A token's conditions (`data-horizontal:`) resolved against the element and the component's props. */
  resolveConds(l: Lowered, rule: ElementRule | undefined): { ok: boolean; when: string[]; l: Lowered; skip?: boolean } {
    const when: string[] = [];
    let out = { ...l, refine: [...l.refine] };
    for (const v0 of l.conds) {
      // base-ui's orientation attributes (`data-horizontal`) are `data-orientation`'s values.
      const v = v0.replace(/^(group-)?data-(horizontal|vertical)(?=\/|$)/, "$1data-[orientation=$2]");
      const d = rule?.data?.[v] ?? rule?.data?.[v0];
      if (d) {
        const f = this.fields.find((f) => f.tsName === d.prop);
        const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
        const variant = e?.variants.find((x) => x.literal === d.is);
        if (f && variant) {
          when.push(`props.${f.field}.get() == ${e!.name}::${variant.name}`);
          continue;
        }
        return { ok: false, when, l };
      }
      // `data-[size=sm]:` on an element with `data-size={size}`: the prop's value.
      const dv = v.match(/^data-\[([\w-]+)=([\w-]+)\]$/);
      const dp = dv && this.dataAttrs.get(`data-${dv[1]}`);
      if (dv && dp) {
        const f = this.fields.find((f) => f.tsName === dp);
        const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
        const variant = e?.variants.find((x) => x.literal === dv[2]);
        if (f && variant) {
          when.push(f.kind === "option" ? `props.${f.field}.get() == Some(${e!.name}::${variant.name})` : `props.${f.field}.get() == ${e!.name}::${variant.name}`);
          continue;
        }
      }
      // `data-[visible=false]:` on an element with `data-visible={expr}`: the expression's string is
      // the value (`String(visible)`, or none while `visible` is undefined).
      const dx = dv && this.dataExprs.get(`data-${dv[1]}`);
      if (dv && dx) {
        const c = this.dataCond(dx, dv[2]);
        if (c) {
          when.push(c);
          continue;
        }
      }
      // `data-[invalid=true]:` on a root no attribute of its own sets: the caller's `data-invalid`, a
      // bool prop of that name.
      const dt = v.match(/^data-\[([\w-]+)=true\]$/);
      if (dt && this.elRoot && !this.dataAttrs.has(`data-${dt[1]}`)) {
        const name = dt[1].replace(/-(\w)/g, (_, c: string) => c.toUpperCase());
        let f = this.fields.find((x) => x.tsName === name);
        if (!f) {
          f = this.addField({ tsName: name, rust: "bool", doc: `agentui's \`data-${dt[1]}\` on it, which its classes read.` });
          f.attrs = ["#[prop(default)]"];
        }
        when.push(`props.${f.field}.get()`);
        continue;
      }
      // `data-inset:` on an element with `data-inset={inset}`: the bool prop.
      const db = v.match(/^data-([\w-]+)$/);
      const dbp = db && this.dataAttrs.get(v);
      const dbf = dbp ? this.fields.find((f) => f.tsName === dbp) : undefined;
      if (dbf && (dbf.inner === "bool")) {
        when.push(dbf.kind === "option" ? `props.${dbf.field}.get().unwrap_or(false)` : `props.${dbf.field}.get()`);
        continue;
      }
      // `aria-invalid:` reads the component's `invalid` prop (agentui's aria-invalid, forwarded).
      // `aria-current:` on an element with `aria-current={expr}`: the expression's truth.
      const ae = /^aria-(current|expanded|busy|selected|pressed|checked)$/.test(v) ? this.dataExprs.get(v) : undefined;
      if (ae) {
        try {
          when.push(new Tx(this.txScope()).cond(parse(ariaCondText(ae))));
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      if (v === "not-aria-[haspopup]" && this.fields.some((f) => f.tsName === "hasPopup")) {
        when.push("!props.has_popup.get()");
        continue;
      }
      if (v === "aria-invalid") {
        const f = this.fields.find((f) => f.tsName === "invalid");
        if (f) {
          when.push(`props.${f.field}.get()`);
          continue;
        }
      }
      // A Label's peer is the control it names: `peer-disabled:` (and a disabled field's
      // `group-data-[disabled=true]:`, `/field`) is that control's disabled state (crate::label);
      // `not-has-[:disabled,[data-disabled]]` the control in it enabled.
      if (this.labelFor && (v === "peer-disabled" || v === "group-data-[disabled=true]" || v === "group-data-[disabled=true]/field")) {
        when.push("label.disabled()");
        continue;
      }
      if (this.labelFor && v === "not-has-[:disabled,[data-disabled]]") {
        when.push("!label.disabled()");
        continue;
      }
      // `has-data-checked:`: a checked control inside it (each counts itself in, crate::label).
      if (v === "has-data-checked") {
        if (!this.prelude.includes("let checked_inside = crate::label::checked_inside();")) this.prelude.push("let checked_inside = crate::label::checked_inside();");
        when.push("checked_inside.get() > 0");
        continue;
      }
      // `group-data-k/name:` (`group-data-[k]`, `group-data-[k=v]`) where the group is this component's
      // own root and `data-k` an expression of its body (a state, a memo): that expression, read
      // where the class is. Bare: present (truthy); `=v`: its value.
      const og0 = this.ownGroupRead(v);
      if (og0) {
        when.push(og0);
        continue;
      }
      // A group variant the platform's data sets (base-ui's drawer side): the target's context read.
      const pr = this.t.groupRead?.(v);
      if (pr) {
        if (pr.prelude && !this.prelude.includes(pr.prelude)) this.prelude.push(pr.prelude);
        when.push(pr.cond);
        continue;
      }
      // `group-data-[k=v]/name:` (`group-data-[k]:`): the group owner's data attribute, through the
      // context the owner of the module provides.
      const gd = v.match(/^group-data-\[([\w-]+)(?:=([\w-]+))?\](?:\/([\w-]+))?$/);
      const g = gd ? this.groups.find((x) => (x.data.has(gd[1]) || x.exprs?.some((e) => e.k === gd[1])) && (gd[3] ? x.name === gd[3] : true)) : undefined;
      if (gd && g) {
        const read = this.groupRead(g, gd[1], gd[2]);
        if (read) {
          when.push(read);
          continue;
        }
      }
      // The group of another module's owner (a Bubble's `group-data-[align=end]/message:`): that
      // module's group context, which its owner provides.
      const og = gd && !g && gd[3] ? this.t.groupOwner?.(gd[3], gd[1]) : undefined;
      if (gd && og && og.file !== this.file.file) {
        const path = modulePath(this.file.file, og.file);
        const local = `grp_${snake(gd[3])}`;
        if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) this.prelude.push(`let ${local} = use_context::<${path}::${og.type}>();`);
        const e = og.field.enumName ? og.enums.find((x) => x.name === og.field.enumName) : undefined;
        const variant = e && gd[2] ? e.variants.find((x) => x.literal === gd[2]) : undefined;
        if (variant) {
          when.push(`${local}.is_some_and(|g| g.${snake(gd[1])}.get() == ${path}::${e!.name}::${variant.name})`);
          continue;
        }
        if (og.field.inner === "bool") {
          when.push(gd[2] === "false" ? `${local}.is_some_and(|g| !g.${snake(gd[1])}.get())` : `${local}.is_some_and(|g| g.${snake(gd[1])}.get())`);
          continue;
        }
      }
      // `has-[>svg]:` on the owner, `group-has-[>svg]/name:` on its parts: an icon among the owner's
      // children (the owner's `svg`, through its context for the parts).
      if (v === "has-[>svg]" && this.groups.some((x) => x.owner === this.c.name && x.svg)) {
        when.push("svg.get()");
        continue;
      }
      const gs = v.match(/^group-has-\[>svg\](?:\/([\w-]+))?$/);
      const gsg = gs ? this.groups.find((x) => x.svg && x.name === (gs[1] ?? "group")) : undefined;
      if (gsg) {
        when.push(gsg.owner === this.c.name ? "svg.get()" : `${this.groupCtx(gsg)}.is_some_and(|g| g.svg.get())`);
        continue;
      }
      // `@max-md/name:`: the named container's width passes the query (set as it is laid out).
      const cq = v.match(/^@((?:max-)?[\w]+)(?:\/([\w-]+))?$/);
      const cqg = cq ? this.groups.find((x) => x.queries?.has(cq[1]) && (!cq[2] || x.name === cq[2])) : undefined;
      if (cq && cqg && (cqg.owner === this.c.name || cqg.queries?.size)) {
        // An owner another component may inline (a plain wrapper, Viewer in ViewerFrame) provides
        // no group there: its width by name instead (crate::container).
        const inlined = cqg.owner !== this.c.name && cq[2] && this.inlinedElsewhere(cqg.owner);
        if (inlined) {
          const id = `container_${snake(cq[2]!)}`;
          const line = `let ${id} = crate::container::of(${JSON.stringify(cq[2])});`;
          if (!this.prelude.includes(line)) this.prelude.push(line);
        }
        when.push(cqg.owner === this.c.name ? `q_${snake(cq[1])}.get()` : inlined ? `${this.groupCtx(cqg)}.map_or_else(|| container_${snake(cq[2]!)}.is_some_and(|w| ${containerTest(cq[1], "w.get()")}), |g| g.q_${snake(cq[1])}.get())` : `${this.groupCtx(cqg)}.is_some_and(|g| g.q_${snake(cq[1])}.get())`);
        continue;
      }
      // `@max-sm/viewer:` of a container another component's element is (crate::container): its
      // width, read once where this is made, followed.
      if (cq && cq[2] && containerTest(cq[1], "w")) {
        const id = `container_${snake(cq[2])}`;
        const line = `let ${id} = crate::container::of(${JSON.stringify(cq[2])});`;
        if (!this.prelude.includes(line)) this.prelude.push(line);
        when.push(`${id}.is_some_and(|w| ${containerTest(cq[1], "w.get()")})`);
        continue;
      }
      // `has-[[data-slot=x]:focus-visible]`, `has-[>x:focus-visible]`, `has-focus-visible`: the focus
      // is inside it (nsh's focus-within; its parts are what takes the focus there).
      if (/^has-(\[(\[data-slot=[\w-]+\]|>?[\w-]+)?:focus-visible\]|focus-visible|\[:focus-visible\])$/.test(v) && !out.element) {
        out.element = "focus_within";
        continue;
      }
      // `data-keyboard:` (agentui's dialog, while the on-screen keyboard is up): nsh's keyboard height.
      if (v === "data-keyboard") {
        when.push("keyboard_height().0 > 0.0");
        continue;
      }
      // `in-data-[slot=x]:`: inside an element of that slot (crate::slot, marked by its root).
      const inside = v.match(/^in-data-\[slot=([\w-]+)\]$/);
      if (inside) {
        // Read once where it is made: its ancestors do not change.
        const local = `in_${snake(inside[1])}`;
        if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) this.prelude.push(`let ${local} = crate::slot::inside("${inside[1]}");`);
        when.push(local);
        continue;
      }
      // `group-has-data-[k=v]/name:`: the group owner holds a part of slot v (or `data-k="v"`).
      const ghs = v.match(/^group-has-data-\[([\w-]+)=([\w-]+)\]\/([\w-]+)$/);
      const ghsKey = ghs ? (ghs[1] === "slot" ? ghs[2] : `${ghs[1]}=${ghs[2]}`) : "";
      const ghsh = ghs ? this.has.find((x) => (x.groupName === ghs[3] || this.groups.some((g) => g.name === ghs[3] && g.owner === x.owner)) && (ghs[1] === "slot" ? x.slots.has(ghsKey) : x.data?.has(ghsKey))) : undefined;
      if (ghs && ghsh) {
        const local = `has_${snake(ghs[3])}`;
        const field = ghs[1] === "slot" ? snake(ghs[2]) : snake(`${ghs[1]}_${ghs[2]}`);
        if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) this.prelude.push(`let ${local} = use_context::<${this.hasType(ghsh)}>();`);
        when.push(`${local}.is_some_and(|h| h.${field}.get() > 0)`);
        continue;
      }
      // Named peer variants (`peer-hover/name:`, `peer-data-k/name:`, `peer-data-[k=v]/name:`):
      // read from the signal context provided by the enclosing group owner.
      const ph = v.match(/^peer-hover\/([\w-]+)$/);
      const php = ph ? this.peers.find((p) => p.name === ph[1] && p.hover) : undefined;
      if (ph && php) {
        const local = `peer_${snake(php.name)}`;
        if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) this.prelude.push(`let ${local} = use_context::<${php.type}>();`);
        when.push(`${local}.is_some_and(|p| p.hover.get())`);
        continue;
      }
      const pdb = v.match(/^peer-data-([\w-]+)\/([\w-]+)$/);
      const pdbp = pdb ? this.peers.find((p) => p.name === pdb[2] && p.bools.has(pdb[1])) : undefined;
      if (pdb && pdbp) {
        const local = `peer_${snake(pdbp.name)}`;
        if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) this.prelude.push(`let ${local} = use_context::<${pdbp.type}>();`);
        when.push(`${local}.is_some_and(|p| p.${snake(pdb[1])}.get())`);
        continue;
      }
      const pde = v.match(/^peer-data-\[([\w-]+)=([\w-]+)\]\/([\w-]+)$/);
      const pdep = pde ? this.peers.find((p) => p.name === pde[3] && p.enums.has(pde[1])) : undefined;
      if (pde && pdep) {
        const info = pdep.enums.get(pde[1])!;
        const local = `peer_${snake(pdep.name)}`;
        if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) this.prelude.push(`let ${local} = use_context::<${pdep.type}>();`);
        when.push(`${local}.is_some_and(|p| p.${snake(pde[1])}.get() == ${info.enumName}::${variantName(pde[2])})`);
        continue;
      }
      // `group-has-data-[size=x]/avatar-group:`: the group around it holds an avatar of that size.
      const ghd = v.match(/^group-has-data-\[size=([\w-]+)\]\/avatar-group$/);
      if (ghd && this.file.decls.some((d) => d.kind === "component" && d.name === "AvatarGroup")) {
        if (!this.prelude.some((l) => l.startsWith("let group_sizes "))) this.prelude.push("let group_sizes = use_context::<AvatarGroupSizes>();");
        when.push(`group_sizes.is_some_and(|h| h.${snake(ghd[1])}.get() > 0)`);
        continue;
      }
      // A field group's (InputGroup's) `has-[[data-slot=..-control]:disabled]`, an invalid field in
      // it, an add-on by its `align`, a textarea (crate::text_input::FieldGroup).
      const fg = v.match(/^has-\[(?:\[data-slot=[\w-]+-control\]:(disabled)|\[data-slot\]\[aria-invalid=true\]|>\[data-align=([\w-]+)\]|>(textarea))\]$/);
      if (fg && this.fieldGroup()) {
        when.push(fg[1] ? "field_group.disabled()" : fg[2] ? `field_group.holds("align=${fg[2]}")` : fg[3] ? `field_group.holds("textarea")` : "field_group.invalid()");
        continue;
      }
      // `has-data-[slot=x]:` / `has-[>[data-slot=x]]:` on an owner: one of its parts of that slot is
      // there (the parts count themselves in).
      const hs = v.match(/^has-data-\[slot=([\w-]+)\]$/) ?? v.match(/^has-\[>?\[data-slot=([\w-]+)\]\]$/);
      const ho = hs ? this.has.find((h) => h.owner === this.c.name && h.slots.has(hs[1])) : undefined;
      if (hs && ho) {
        when.push(`has_${snake(hs[1])}.get() > 0`);
        continue;
      }
      // `has-data-[k=v]:` where other modules' parts carry `data-k` (crate::has): one of them inside
      // holds `v`. The owner keeps a count per test (made first, in its prelude).
      if (v === "has-[button]") {
        this.hasTests.add("button");
        when.push("has_button.get() > 0");
        continue;
      }
      const hd = v.match(/^has-data-\[([\w-]+)=([\w-]+)\]$/);
      if (hd && (this.t.hasData?.has(`${hd[1]}=${hd[2]}`) || /^has-data-\[icon=inline-(start|end)\]$/.test(v))) {
        const test = `${hd[1]}=${hd[2]}`;
        this.hasTests.add(test);
        when.push(`has_${snake(hd[1])}_${snake(hd[2])}.get() > 0`);
        continue;
      }
      // `peer-data-[k=v]:` (a sibling before it holds `v`: the inset beside an inset sidebar), where
      // an owner around them counts the parts that carry `data-k` (crate::has): one of them holds
      // `v`. CSS's sibling is the owner's part here; outside an owner testing it, none.
      const pd = v.match(/^peer-data-\[([\w-]+)=([\w-]+)\]$/);
      if (pd && this.t.hasData?.has(`${pd[1]}=${pd[2]}`)) {
        const name = `peer_${snake(pd[1])}_${snake(pd[2])}`;
        const line = `let ${name} = crate::has::read(${JSON.stringify(`${pd[1]}=${pd[2]}`)});`;
        if (!this.prelude.includes(line)) this.prelude.push(line);
        when.push(`${name}.is_some_and(|n| n.get() > 0)`);
        continue;
      }
      // Breakpoints by the platform idiom (sm:/md:/max-sm: …), not window width.
      const bp = this.t.breakpoint?.(v);
      if (bp) {
        this.uses.add("nsh_core::element::Idiom");
        when.push(bp);
        continue;
      }
      // `[a]:` styles the element when it renders as a link (base-ui's render composition).
      if (v === "[a]") {
        if (this.branch === "link") continue;
        return { ok: false, when, l, skip: true };
      }
      // `[button]:`, `[button,a]:`: the button form (`pressable`), or either.
      const forms = v.match(/^\[((?:button|a)(?:,(?:button|a))*)\]$/);
      if (forms) {
        const fs = forms[1].split(",");
        if ((this.branch === "button" && fs.includes("button")) || (this.branch === "link" && fs.includes("a"))) continue;
        return { ok: false, when, l, skip: true };
      }
      // `not-last:`, `first:` … on a part its owner counts (api.json `siblings`): its place among them.
      const sib = v.match(/^(not-)?(first|last)$/);
      if (sib && this.siblings?.parts.includes(this.c.name)) {
        if (!this.prelude.some((l) => l.startsWith("let place "))) this.prelude.push(`let place = crate::siblings::take::<${this.siblings.owner}>();`);
        when.push(`${sib[1] ? "!" : ""}place.${sib[2]}()`);
        continue;
      }
      const s = this.t.stateVariant(v);
      if (s && "element" in s && !out.element) {
        out.element = s.element;
        continue;
      }
      if (s && "refine" in s) {
        out.refine.push(s.refine);
        continue;
      }
      return { ok: false, when, l };
    }
    return { ok: true, when, l: out };
  }

  /** A `before:`/`after:` class of an in-flow decoration (a rule beside a separator's label: the
   * pseudo-element's classes have no `absolute`): a view made before or after the element's
   * children while `when` holds. Hit areas (`absolute`) are not made (rules.md, section 5). */
  pseudoToken(tok: string, when: string | undefined, all: string): boolean {
    if (/(^|:)(absolute|fixed|content-\[|-inset)/.test(tok)) return false;
    const v = splitVariants(tok);
    const at = v.findIndex((x) => x === "before" || x === "after");
    if (at < 0) return false;
    const side = v[at] as "before" | "after";
    const own = all.split(/\s+/).filter((t) => splitVariants(t).includes(side));
    if (own.some((t) => /(^|:)(absolute|fixed|content-\[)/.test(t))) return false;
    const rest = [...v.slice(0, at), ...v.slice(at + 1)].join(":");
    const key = when ?? "";
    const list = this.pseudo[side];
    const entry = list.find((x) => x.when === key) ?? (list.push({ when: key, toks: [] }), list[list.length - 1]);
    entry.toks.push(rest);
    return true;
  }

  /** The current element's class tokens (its own `before:`/`after:` among them). */
  pseudoAll?: string;
  /** The current element's `before:`/`after:` views, by the condition they are made under. */
  pseudo: { before: { when: string; toks: string[] }[]; after: { when: string; toks: string[] }[] } = { before: [], after: [] };
  /** The current element's touch hit area (`pointer-coarse:after:-inset-N`, `touch-target`). */
  hitSlop?: { slop: number; coarse: boolean; when?: string };

  /** The views of `pseudo`: each a `view()` with its classes, under its condition. */
  pseudoViews(side: "before" | "after"): string[] {
    return this.pseudo[side].map((p) => {
      const parts: StylePart[] = [];
      const rule = this.t.element("#host", "div");
      for (const t of p.toks) this.token(t, rule, parts);
      const v = `view()${styleChain(parts, [], this.writer)}`;
      return p.when ? `when(move || ${p.when}, move || ${v})` : v;
    });
  }

  token(tok: string, rule: ElementRule | undefined, parts: StylePart[], when?: string) {
    const sibling = tok.match(/^\[\[data-slot=([\w-]+)\]~&\]:(.+)$/);
    if (sibling && this.prelude.some((line) => line.startsWith("let sibling_place ="))) {
      return this.token(sibling[2], rule, parts, `sibling_place.as_ref().is_some_and(|(place, _)| place.follows("${sibling[1]}"))`);
    }
    if (tok === "group-data-[align=end]/message:*:data-slot:self-end") {
      this.prelude.push("crate::slot::provide_message_alignment();");
      return;
    }
    const offset = tok.match(/^(\*:)?\[a\]:underline-offset-(\d+)$/);
    if (offset?.[1]) {
      this.prelude.push('crate::slot::provide("marker-content");');
      return;
    }
    if (offset && this.branch === "link") {
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: "underline_offset", args: [{ k: "const", rust: `px(${Number(offset[2]).toFixed(1)})` }] } }, when });
      return;
    }
    // A tab's `after:` underline is its list's indicator (nsh-base's, which travels to the selected tab).
    if (rule?.rust === "nsh_base::tab()" && splitVariants(tok).includes("after")) return;
    if (this.hitSlopTokens?.has(tok)) return;
    const pm = tok.match(/^peer\/([\w-]+)$/);
    if (pm && this.peers.some((p) => p.name === pm[1] && p.peer === this.c.name)) return;
    // Touch hit areas (`pointer-coarse:after:absolute pointer-coarse:after:-inset-N`, `touch-target`,
    // or `after:-inset-N` paired with `pointer-fine:after:hidden`): nsh's `hit_slop` on pressable elements.
    if (tok === "pointer-coarse:after:absolute") return;
    const coarseInset = tok.match(/^pointer-coarse:after:-inset-([\d.]+)$/);
    if (coarseInset) {
      const slop = Number(coarseInset[1]) * 4;
      if (!this.hitSlop || slop > this.hitSlop.slop) this.hitSlop = { slop, coarse: true, when };
      return;
    }
    const afterInset = tok.match(/^after:-inset-([\d.]+)$/);
    if (afterInset && (this.pseudoAll ?? "").split(/\s+/).includes("pointer-fine:after:hidden")) {
      const slop = Number(afterInset[1]) * 4;
      if (!this.hitSlop || slop > this.hitSlop.slop) this.hitSlop = { slop, coarse: true, when };
      return;
    }
    if (tok === "touch-target") {
      if (!this.hitSlop || 10 > this.hitSlop.slop) this.hitSlop = { slop: 10, coarse: true, when };
      return;
    }
    if (this.pseudoAll !== undefined && this.pseudoToken(tok, when, this.pseudoAll)) return;
    // A view that scrolls its overflow is nsh's scroll element (`overflow-x-auto` → horizontal).
    const ov = tok.match(/^overflow-(x-|y-)?(auto|scroll)$/);
    // `max-sm:hidden`, `in-data-phone-sheet:hidden`: hidden on an idiom, which does not change while
    // the app runs, so the element is not made there (CSS's display:none also takes it out of
    // its parent's name).
    const hid = splitVariants(tok);
    const hbp = hid.length === 2 && hid[1] === "hidden" && !when ? this.t.breakpoint?.(hid[0]) : undefined;
    if (hbp) {
      this.uses.add("nsh_core::element::Idiom");
      this.notMade = this.notMade ? `(${this.notMade}) || ${hbp}` : hbp;
      return;
    }
    if (ov && !when && rule?.rust === "view()") {
      this.scroll = ov[1] === "x-" ? "scroll().horizontal()" : "scroll()";
      return;
    }
    const remap = rule?.classes?.[tok];
    // Classes nsh's grid needs written where CSS's are implicit (lowering.json `slotClasses`).
    const slotCls = this.rootSlot && !this.slotClassed ? this.t.slotClasses?.(this.rootSlot)?.[tok] : undefined;
    if (slotCls !== undefined) {
      this.slotClassed = true;
      for (const t of slotCls.split(/\s+/).filter(Boolean)) this.token(t, rule, parts, when);
      this.slotClassed = false;
      return;
    }
    // `place-items-x`: `items-x` and `justify-items-x`; nsh has no typed justify-items, so it is
    // the element's inline style under the same conditions (crate::style::justify_items).
    const pv = splitVariants(tok);
    const pu = pv[pv.length - 1].match(/^(place|justify)-items-(start|end|center|stretch)$/);
    if (pu) {
      if (pu[1] === "place") this.token([...pv.slice(0, -1), `items-${pu[2]}`].join(":"), rule, parts, when);
      const r = this.resolveConds({ token: tok, status: "typed", refine: [], conds: pv.slice(0, -1) }, rule);
      if (!r.ok || r.l.element || r.l.refine.length) {
        this.gap("class", "justify-items under a state", tok);
        return;
      }
      this.justify.push({ cond: [when, ...r.when].filter(Boolean).join(" && "), v: pu[2] });
      return;
    }
    if (remap !== undefined) {
      for (const t of remap.split(/\s+/).filter(Boolean)) this.token(t, undefined, parts, when);
      return;
    }
    // shadcn's `has-data-[icon=inline-start]:pl-1`: the padding beside an icon child marked
    // data-icon. nsh cannot see the attribute: a non-text child first (last) in the children is
    // that icon, and takes the difference from the element's padding as a margin.
    const hi = tok.match(/^has-data-\[icon=inline-(start|end)\]:p([lrse])-([\d.]+)$/);
    if (hi && !when) {
      this.iconPad[hi[1] as "start" | "end"] = Number(hi[3]) * 4;
      return;
    }
    // Classes for the icons it holds: their size goes to the icon slots; the rest is the icon element's own.
    const sv = splitVariants(tok);
    if (sv.length === 2 && /^\[&(_|>)svg/.test(sv[0])) {
      const size = sv[1].replace(/!$/, "").match(/^size-([\d.]+)$/);
      // Under a condition of the element's (`variant === "full" ? "[&>svg]:size-6" : ..`): the
      // icons' size follows it.
      if (size && when) this.svgSizes.push({ when, size: Number(size[1]) * 4 });
      else if (size) this.svgSize = Number(size[1]) * 4;
      else if (/^(pointer-events-none|shrink-0)!?$/.test(sv[1])) return;
      // A margin or a text color (the icon's tone), unconditional: each icon's own class.
      else if (!when && /^(m[trblxyse]?-[\d.]+|text-[\w-]+)$/.test(sv[1])) this.svgTokens.push(sv[1]);
      else this.gap("class", "a style of the icons it holds", tok);
      return;
    }
    // A CSS variable the module's root defines: its definition is the root's context; a read is
    // the typed method on the context's value.
    const def = splitVariants(tok).pop()!.match(/^\[(--[\w-]+):(.+)\]$/);
    if (def && this.vars.get(def[1])?.owner === this.c.name) return;
    // A host class that controls spacing must also be visible to the component.
    const bordered = tok.match(/^\[\.border-b\]:pb-\((--[\w-]+)\)$/);
    const spacing = bordered && this.vars.get(bordered[1]);
    if (bordered && spacing && !when) {
      const cls = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Header classes, including the optional bottom border." });
      const read = this.varRead(bordered[1], spacing);
      const hasBorder = `props.${cls.field}.get().is_some_and(|c| c.split_whitespace().any(|t| t == "border-b"))`;
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: "pb", args: [{ k: "const", rust: `move || px(if ${hasBorder} { ${read} } else { 0.0 })` }] } } });
      return;
    }
    if (!when && (tok === "auto-rows-min" || tok === "justify-self-end")) {
      this.appCls.push(tok);
      return;
    }
    // Child exposes text vs element, so callers identify image edges explicitly.
    // Overflow clipping at the root rounds a flush first image.
    if (tok === "has-[>img:first-child]:pt-0") {
      const first = this.addField({ tsName: "firstImage", rust: "bool", doc: "The first child is an image, flush with the top edge." });
      first.attrs = ["#[prop(default)]"];
      this.token("pt-0", rule, parts, `props.${first.field}.get()`);
      return;
    }
    if (tok === "*:[img:first-child]:rounded-t-xl" || tok === "*:[img:last-child]:rounded-b-xl") return;
    const vr = tok.match(/^(gap|gap-x|gap-y|p|px|py|pt|pb|pl|pr|m|mx|my|mt|mb|w|h|size|translate-x|translate-y)-\((--[\w-]+)\)$/);
    const mv = vr && this.vars.get(vr[2]);
    if (vr && mv) {
      const read = this.varRead(vr[2], mv);
      // A self-end item lifted by a variable (`self-end translate-y-(--message-lift)`): its bottom
      // margin, the negated lift. nsh lays out and reports frames before transforms, so the lift
      // holds its room as the browser's drawn box does (the row is the taller content's).
      if (vr[1] === "translate-y" && (this.pseudoAll ?? "").split(/\s+/).includes("self-end")) {
        parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: "mb", args: [{ k: "const", rust: `move || px(-(${read}))` }] } }, when });
        return;
      }
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: vr[1].replace("-", "_"), args: [{ k: "const", rust: `move || px(${read})` }] } }, when });
      return;
    }
    // `scale-[calc(0.5+var(--voice-level)*0.5)]`: a value of the style-object variables the module's
    // owner sets, bound where it changes.
    const cv = tok.match(/^(scale|opacity)-\[calc\((.+)\)\](!?)$/);
    const cvc = cv && cv[2].includes("var(") ? this.calcValue(cv[2].replace(/_/g, " ")) : undefined;
    if (cv && cvc) {
      // `motion-reduce:scale-100!` beside it: still where the reader asks for less motion.
      const still = cv[1] === "scale" && (this.pseudoAll ?? "").split(/\s+/).includes("motion-reduce:scale-100!");
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: cv[1], args: [{ k: "const", rust: still ? `move || if reduce_motion() { 1.0 } else { (${cvc}) as f32 }` : `move || (${cvc}) as f32` }] } }, when });
      return;
    }
    if (tok === "motion-reduce:scale-100!" && /(^|\s)scale-\[calc\(/.test(this.pseudoAll ?? "")) return;
    // `h-[calc(var(--agent-app-titlebar))]` / `group-data-titlebar/auth:pt-[calc(var(--agent-app-titlebar)+8)]`:
    // arithmetic on style-object variables for length properties, with optional variants.
    const svCalc = splitVariants(tok);
    const cl = svCalc[svCalc.length - 1].match(/^(gap|gap-x|gap-y|p|px|py|pt|pb|pl|pr|m|mx|my|mt|mb|w|h|size)-\[calc\((.+)\)\]$/);
    const clc = cl && cl[2].includes("var(") ? this.calcValue(cl[2].replace(/_/g, " ")) : undefined;
    if (cl && clc) {
      const r = this.resolveConds({ token: tok, status: "typed", refine: [], conds: svCalc.slice(0, -1) }, rule);
      if (r.ok && !r.l.element && !r.l.refine.length) {
        const cond = [when, ...r.when].filter(Boolean).join(" && ") || undefined;
        parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: cl[1].replace("-", "_"), args: [{ k: "const", rust: cond ? `px((${clc}) as f32)` : `move || px((${clc}) as f32)` }] } }, when: cond });
        return;
      }
    }
    // Masks: `[mask-image:linear-gradient(to_right,transparent,black_--spacing(12))]` and Tailwind's
    // edge masks (`mask-t-from-50%`: opaque from the far edge to 50%, fading out to this one) are
    // nsh's `mask_linear` (CSS's angles, stops as colour and place).
    const mv0 = splitVariants(tok);
    const mu = mv0[mv0.length - 1];
    const angleOf: Record<string, number> = { top: 0, right: 90, bottom: 180, left: 270 };
    const lg = mu.match(/^\[mask-image:linear-gradient\(to_(top|right|bottom|left),(transparent|black),(transparent|black)(?:_--spacing\(([\d.]+)\))?\)\]$/);
    const edge = mu.match(/^mask-([trbl])-from-(\d+)%$/);
    if (lg || edge) {
      const stop = (c: string, at: string) => `(${c === "black" ? "black()" : "transparent_black()"}, ${at})`;
      const call = lg
        ? `deg(${angleOf[lg[1]].toFixed(1)}), [${stop(lg[2], "relative(0.0)")}, ${stop(lg[3], lg[4] ? `px(${(Number(lg[4]) * 4).toFixed(1)}).into()` : "relative(1.0)")}]`
        : `deg(${angleOf[{ t: "top", r: "right", b: "bottom", l: "left" }[edge![1]]!].toFixed(1)}), [${stop("black", `relative(${(Number(edge![2]) / 100).toFixed(2)})`)}, ${stop("transparent", "relative(1.0)")}]`;
      const r = this.resolveConds({ token: tok, status: "typed", refine: [], conds: mv0.slice(0, -1) }, rule);
      if (r.ok && !r.l.element && !r.l.refine.length) {
        parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: "mask_linear", args: [{ k: "const", rust: call }] } }, when: [when, ...r.when].filter(Boolean).join(" && ") || undefined });
        return;
      }
    }
    // `sr-only`: heard, not seen (Tailwind's: a 1×1 box clipping what it holds, out of the flow).
    const sr = splitVariants(tok);
    if (sr[sr.length - 1] === "sr-only") {
      const pre = sr.slice(0, -1).map((v) => `${v}:`).join("");
      for (const t of ["absolute", "w-px", "h-px", "overflow-hidden", "opacity-0"]) this.token(`${pre}${t}`, rule, parts, when);
      return;
    }
    // `w-[calc(var(--x)+(--spacing(4))+2px)]`, `left-[calc(var(--x)*-1)]`: arithmetic on module
    // variables and lengths, in points.
    // Under variants (`group-data-[collapsible=icon]:w-(--x)`): taken under their conditions.
    const vsv = splitVariants(tok);
    if (vsv.length > 1 && /^(w|h|min-w|max-w|left|right|top|bottom|ms|me|ml|mr)-(\(--[\w-]+\)|\[calc\(.*var\(--[\w-]+\).*\)\])$/.test(vsv[vsv.length - 1]) && this.vars.has(vsv[vsv.length - 1].match(/--[\w-]+/)![0])) {
      const r = this.resolveConds({ token: tok, status: "typed", refine: [], conds: vsv.slice(0, -1) }, rule);
      if (r.ok && !r.l.element && !r.l.refine.length) {
        const conds = [when, ...r.when].filter(Boolean).map((c) => (/\|\|/.test(c!) ? `(${c})` : c)).join(" && ");
        return this.token(vsv[vsv.length - 1], rule, parts, conds || undefined);
      }
    }
    const vw = tok.match(/^(w|h|min-w|max-w|left|right|top|bottom)-\((--[\w-]+)\)$/);
    const vwv = vw && this.vars.get(vw[2]);
    if (vw && vwv && !/^(w|h)$/.test(vw[1])) {
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: vw[1].replace("-", "_"), args: [{ k: "const", rust: `move || px(${this.varRead(vw[2], vwv)})` }] } }, when });
      return;
    }
    const cvl = tok.match(/^(w|h|min-w|max-w|left|right|top|bottom|ms|me|ml|mr)-\[calc\((.+)\)\]$/);
    if (cvl && /var\(--/.test(cvl[2])) {
      let ok = true;
      const e = cvl[2]
        .replace(/var\((--[\w-]+)\)/g, (_, n: string) => {
          const mv = this.vars.get(n);
          if (!mv) ok = false;
          return mv ? `(${this.varRead(n, mv)})` : "0";
        })
        .replace(/\(--spacing\((-?[\d.]+)\)\)/g, (_, n: string) => `${Number(n) * 4}.0`)
        .replace(/(-?[\d.]+)px/g, (_, n: string) => `${Number(n).toFixed(1)}`)
        .replace(/\*-1\b/g, "* -1.0")
        .replace(/(?<![\w.])(\d+)(?![\w.])/g, "$1.0")
        .replace(/([+*/])/g, " $1 ");
      const neg = e.match(/^(.+?)\s*\*\s*-1\.0$/);
      if (ok && /^[\w\s().,|:+*/\-<>]+$/.test(e)) {
        if (neg) {
          parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: cvl[1].replace("-", "_"), args: [{ k: "const", rust: `move || px(-${neg[1]})` }] } }, when });
          return;
        }
        parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: cvl[1].replace("-", "_"), args: [{ k: "const", rust: `move || px(${e})` }] } }, when });
        return;
      }
    }
    // A popup's room (base-ui's `--available-width`/`--available-height`): what the overlay reports
    // as it is placed (crate::popup).
    const av = tok.match(/^max-(h|w)-\(--available-(height|width)\)$/);
    if (av) {
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: `max_${av[1]}`, args: [{ k: "const", rust: `crate::popup::available_${av[2]}()` }] } }, when });
      return;
    }
    // A class reading a CSS variable the element sets from a prop: the typed method on the prop.
    const v = tok.match(/^(aspect|w|h|size|min-w|max-w|min-h|max-h)-\((--[\w-]+)\)$/);
    const vf = v && this.cssVars.get(v[2]);
    if (v && vf) {
      const method = v[1] === "aspect" ? "aspect_ratio" : v[1].replace("-", "_");
      const arg = v[1] === "aspect" ? `move || props.${vf.field}.get() as f32` : `move || px(props.${vf.field}.get() as f32)`;
      parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method, args: [{ k: "const", rust: arg }] } }, when });
      return;
    }
    // `[span:has(>svg:first-child)+&]:x`: after a sibling whose first child is an icon (a non-text
    // child; the sibling reports it as it places its children).
    const lead = tok.match(/^\[span:has\(>svg:first-child\)\+&\]:(.+)$/);
    if (lead) {
      if (!this.prelude.includes("let lead_icon = signal(false);")) this.prelude.push("let lead_icon = signal(false);");
      return this.token(lead[1], rule, parts, when ? `${when} && lead_icon.get()` : "lead_icon.get()");
    }
    // A joined group's classes for its children by place: its parts take them (crate::joined).
    if (this.rootSlot && this.t.joined?.some((g) => g.owner === this.rootSlot && g.styles.some((st) => tok.endsWith(`:${st.cls}`) || tok.endsWith(`:${st.cls}!`))) && /^(\*|\[&>\[data-slot\])/.test(tok)) return;
    // `has-[>[data-align=v]]:[&>input]:cls` of a field group: its input takes it (above).
    const ha = tok.match(/^has-\[>\[data-align=[\w-]+\]\]:\[&>(?:input|textarea)\]:(.+)$/);
    if (ha && this.groups.some((g) => g.owner === this.c.name && g.slotStyles?.some((x) => x.align && x.cls === ha[1]))) return;
    // `has-[>[data-slot=x]]:[&>..>[data-slot=z]]:cls` of an owner: the part z takes it (above).
    const hz = tok.match(/^has-\[>\[data-slot=[\w-]+\]\]:\[&>\[data-slot=[\w-]+\]>\[data-slot=([\w-]+)\]\]:(.+)$/);
    if (hz && this.groups.some((g) => g.owner === this.c.name && g.slotStyles?.some((x) => x.slot === hz[1] && x.cls === hz[2]))) return;
    // `*:data-[slot=x]:cls` of an owner: the part of that slot takes it (above).
    if (/^(?:[\w-]+(?:\[[\w=-]+\])?:)*\*:data-\[slot=[\w-]+\]:/.test(tok) && this.groups.some((g) => g.owner === this.c.name && g.slotStyles?.some((x) => tok.endsWith(`:${x.cls}`) || tok.replace(/\*:data-\[slot=[\w-]+\]:/, "") === x.cls))) return;
    // `[&>[data-slot=x]:is(button,a):hover]:cls`: its part's (slotStyles), not its own.
    if (/^(?:[\w-]+:)*\[&>\[data-slot=[\w-]+\]:is\([\w,]+\):(hover|active|focus-visible)\]:/.test(tok) && this.groups.some((g) => g.owner === this.c.name && g.slotStyles?.length)) return;
    // `**:data-[slot=x]:cls` (`*:`) naming an element this component's own JSX makes: that element
    // takes `cls` (compile time: no selector at run time).
    const ds = tok.match(/^\*{1,2}:data-\[slot=([\w-]+)\]:(.+)$/);
    if (ds && !when && this.makesSlot(ds[1])) {
      this.slotDesc.set(ds[1], [...(this.slotDesc.get(ds[1]) ?? []), ds[2]]);
      return;
    }
    // `group-aria-expanded/name:x`: a state of a named group the typed styles have no method for;
    // nsh's parser has (the element's class string, below; the group named by its marker).
    const ga = splitVariants(tok);
    const gx = ga.length === 2 && ga[0].match(/^group-aria-expanded(\/[\w-]+)?$/);
    if (gx && this.moduleExpanded()) {
      if (!this.prelude.some((l) => l.startsWith("let open "))) this.prelude.push(`let open = use_context::<${this.expandedType("Open")}>().map(|o| o.0);`);
      const cond = "open.is_some_and(|o| o.get())";
      // Shown or hidden by the state (a chevron pair): made only while shown, one at a time.
      if (!when && ga[1] === "hidden") {
        this.madeWhen = `!${cond}`;
        return;
      }
      if (!when && /^(inline|flex|block|inline-flex|inline-block)$/.test(ga[1])) {
        this.madeWhen = cond;
        this.dropHidden = true;
        return;
      }
      return this.token(ga[1], rule, parts, when ? `${when} && ${cond}` : cond);
    }
    // CSS's box-sizing (`box-content`: the size is the content's, the border and padding outside
    // it): no typed style; nsh's parser has it (the element's class string, below).
    if (!when && /^box-(content|border)$/.test(tok)) {
      this.appCls.push(tok);
      return;
    }
    if (!when && ga.length >= 2 && ga.slice(0, -1).some((v) => /^group-aria-[\w-]+(\/[\w-]+)?$/.test(v))) {
      const last = ga[ga.length - 1].replace(/^(inline|block|inline-flex|inline-block)$/, "flex");
      this.appCls.push([...ga.slice(0, -1), last].join(":"));
      return;
    }
    // `*:[svg]:x` of an owner reading its icon child: the view the icon is placed in takes `x`;
    // its colour and size are the icon's own (a caller's icon keeps its tone), reported.
    const sw = tok.match(/^\*:\[svg(?::not\(\[class\*='size-'\]\))?\]:(.+)$/);
    // A child icon's side (`*:[svg:not([class*='size-'])]:size-6`): the icons it holds take it.
    const swSize = sw?.[1].match(/^size-([\d.]+)$/);
    if (sw && swSize && !when) {
      this.svgSize = Number(swSize[1]) * 4;
      return;
    }
    if (sw && this.groups.some((g) => g.owner === this.c.name && g.svg)) {
      if (/^(text-|size-)/.test(sw[1])) this.gap("class", "the tone or size of an icon the caller passes", tok);
      else if (!when) this.svgWrap.push(sw[1]);
      else this.gap("class", "a conditional style of the icon child", tok);
      return;
    }
    // Native links read the panel slot. Text runs take paragraph spacing by position below.
    if (this.rootSlot && tok === "[&_a]:underline") {
      const mark = `crate::slot::provide(${JSON.stringify(this.rootSlot)});`;
      if (!this.prelude.includes(mark)) this.prelude.push(mark);
      return;
    }
    if (tok === "[&_p:not(:last-child)]:mb-4" || tok === "[&_a]:underline-offset-3" || tok === "[&_a]:hover:text-foreground") return;
    // `[&_x]:cls` / `[&>x]:cls` naming an element agentui's components make: that element takes
    // it inside this one (crate::slot, below). A caller's links, paragraphs and images are not reached.
    const dsc = tok.match(/^\[&(?:_|>)([a-z]+|\[data-slot=[\w-]+\])\]:/);
    if (dsc && this.rootSlot && this.t.descendantStyles?.some((d) => d.slot === this.rootSlot && tok.endsWith(`:${d.cls}`))) return;
    if (/^\[&(?:_|>)(a|p|img)[\]:]/.test(tok)) {
      this.gap("class", "a style of the caller's links, paragraphs or images inside it", tok);
      return;
    }
    // `@container/name`: the owner's width is measured for the queries its module reads.
    if (/^@container(\/[\w-]+)?$/.test(tok)) return;
    // A named group's marker (`group/card`): what its parts' `group-*` classes name, no style;
    // nsh's group when an element inside reads its state through the parser (`group-aria-expanded/x:`).
    const gm = tok.match(/^group\/([\w-]+)$/);
    if (gm) {
      // Or one a part of the module styles by the group's state (`group-hover/menu-item:` on a
      // sidebar's action, nsh's named group variant: lower.ts).
      const named = new RegExp(`group-(hover|active|focus-visible|focus-within)/${gm[1]}:`).test(JSON.stringify(this.file));
      if (!when && (named || (!this.moduleExpanded() && JSON.stringify(this.c.returns).includes(`group-aria-`) && new RegExp(`group-aria-[\\w-]+/${gm[1]}:`).test(JSON.stringify(this.c.returns))))) {
        parts.push({ lowered: { token: tok, status: "typed", refine: [], conds: [], call: { method: "group_named", args: [{ k: "const", rust: JSON.stringify(gm[1]) }] } } });
      }
      return;
    }
    // `*:text-x`, `**:text-x` (and under states, `focus:**:text-x`): the text style of what it holds,
    // which nsh cascades from the element itself to its texts.
    const star = splitVariants(tok);
    if (star.length >= 2 && star.slice(0, -1).some((v) => v === "*" || v === "**") && /^(text|font|leading|tracking|underline|italic)/.test(star[star.length - 1])) {
      const rest = star.filter((v) => v !== "*" && v !== "**");
      if (rest.length && rest.length < star.length) return this.token(rest.join(":"), rule, parts, when);
    }
    // agentui's shimmer (shadcn's utility): nsh's shader effect over the element, under the
    // token's conditions (crate::shimmer); `motion-reduce:shimmer-none` is the helper's own.
    const sh = splitVariants(tok);
    if (sh[sh.length - 1] === "shimmer-none" && sh.slice(0, -1).every((v) => v === "motion-reduce")) return;
    if (sh[sh.length - 1] === "shimmer" && this.shimmers) {
      const probe = this.t.lowerToken([...sh.slice(0, -1), "opacity-100"].join(":"));
      const r = probe.status === "typed" ? this.resolveConds(probe, rule) : undefined;
      if (r?.skip) return;
      if (!r?.ok) {
        this.gap("class", `variant ${probe.conds.join(":")}`, tok);
        return;
      }
      const all = [...(when ? [when] : []), ...r.when];
      this.shimmers.push(all.length ? all.join(" && ") : "true");
      return;
    }
    const l = this.t.lowerToken(tok);
    if (l.status === "ignored") return;
    if (/LineHeight::/.test(JSON.stringify([l.call, l.then]))) this.uses.add("nsh_core::LineHeight");
    if (l.status === "unsupported") {
      this.gap("class", l.reason ?? "unsupported", tok);
      return;
    }
    const r = this.resolveConds(l, rule);
    if (r.skip) return;
    if (!r.ok) {
      this.gap("class", `variant ${l.conds.join(":")}`, tok);
      return;
    }
    const all = [...(when ? [when] : []), ...r.when];
    parts.push({ lowered: r.l, when: all.length ? all.join(" && ") : undefined });
  }

  /** A field group's local (crate::text_input): the group the component's root makes (an element
   * whose classes test its field: `has-[[data-slot=x-control]:..]`), else none. */
  fieldGroup(): boolean {
    if (this.prelude.some((l) => l.startsWith("let field_group "))) return true;
    if (!this.elRoot) return false;
    this.prelude.push("let field_group = crate::text_input::provide_group();");
    return true;
  }

  /** Whether the module's primitives keep an open state its parts read (an element rule's `expanded`). */
  moduleExpanded(): boolean {
    return /"expanded"/.test(this.moduleRules ?? "");
  }

  /** The module's context type of an open state (`<File>Open`, `<File>OpenValues`). */
  expandedType(kind: "Open" | "OpenValues"): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}${kind}`;
    this.moduleItems.set(name, kind === "Open" ? `/// Whether the item around it is open (its \`group-aria-expanded:\` classes read it).\n#[derive(Clone, Copy)]\nstruct ${name}(Memo<bool>);` : `/// The open items' values, which each item reads.\n#[derive(Clone, Copy)]\nstruct ${name}(Memo<Vec<SharedString>>);`);
    return name;
  }

  /** The tab list's `indicatorClass` from its module's tab's `after:` classes, shown in the variant
   * that shows them (`group-data-[variant=line]/tabs-list:data-active:after:opacity-100`), per
   * orientation; the tab's offset past its own edge less the list's padding places it on the list. */
  tabIndicator(listParts: StylePart[]): string | undefined {
    const tab = this.file.decls.find((d) => d.kind === "component" && JSON.stringify((d as ComponentIR).returns).includes('"Tabs.Tab"')) as ComponentIR | undefined;
    const toks = this.partTokens(tab).filter((t) => splitVariants(t).includes("after"));
    const shown = toks.map((t) => t.match(/group-data-\[variant=([\w-]+)\]\/tabs-list:data-active:after:opacity-100$/)?.[1]).find(Boolean);
    const variant = this.fields.find((f) => f.tsName === "variant");
    const e = variant?.enumName ? this.enumNamed(variant.enumName) : undefined;
    const ev = e?.variants.find((v) => v.literal === shown);
    if (!shown || !variant || !ev) return undefined;
    const pad = Number(listParts.map((p) => p.lowered.token.match(/^p-([\d.]+)$/)?.[1]).find(Boolean) ?? 0);
    const cls = { h: [] as string[], v: [] as string[] };
    for (const t of toks) {
      const sv = splitVariants(t);
      const u = sv.pop()!;
      if (sv.some((v) => /variant=/.test(v)) || /^(absolute|hidden|opacity-.*|transition-.*|inset-[xy]-0)$/.test(u)) continue;
      const side = sv.includes("group-data-horizontal/tabs") ? "h" : sv.includes("group-data-vertical/tabs") ? "v" : undefined;
      const off = u.match(/^-(bottom|right)-([\d.]+)$/);
      const v = off ? `${off[1]}-${Math.max(0, pad - Number(off[2]))}` : u;
      for (const k of side ? [side] : (["h", "v"] as const)) cls[k].push(v);
    }
    const g = this.groups.find((x) => x.data.has("orientation"));
    const vert = g ? this.groupRead(g, "orientation", "vertical") : undefined;
    const h = this.nshClasses(cls.h).join(" ");
    const v = this.nshClasses(cls.v).join(" ");
    return `.indicator_class(move || (props.${variant.field}.get() == ${e!.name}::${ev.name}).then(|| SharedString::from(if ${vert ?? "false"} { ${JSON.stringify(v)} } else { ${JSON.stringify(h)} })))`;
  }

  /** An owner's class for its children by place (`@md/field-group:*:first:col-span-4`): the
   * variants before `*` its own conditions, those after it the child's place (`first`, `last`,
   * `nth-N`); collected for crate::places (rules.md, "Places"). False when it is not one. */
  placeToken(tok: string, rule: ElementRule | undefined, when?: string, all = false): boolean {
    if (!this.t.places?.some((p) => p.owner === this.c.name && p.file === this.file.file)) return false;
    const sv = splitVariants(tok);
    const star = sv.indexOf("*");
    if (star < 0 || sv.length < 2) return false;
    // `*:data-[slot=x]:` is a slot's class (the owner's group): not a place.
    if (/^data-\[slot=/.test(sv[star + 1] ?? "")) return false;
    const u = sv[sv.length - 1].replace(/!$/, "");
    const pre = sv.slice(0, star);
    const post = sv.slice(star + 1, -1);
    const placeConds: string[] = [];
    for (const v of post) {
      const nth = v.match(/^nth-(\d+)$/);
      if (v === "first") placeConds.push("p.first()");
      else if (v === "last") placeConds.push("p.last()");
      else if (v === "not-first") placeConds.push("!p.first()");
      else if (v === "not-last") placeConds.push("!p.last()");
      else if (nth) placeConds.push(`p.nth(${nth[1]})`);
      else {
        this.gap("class", `a place ${v} of an owner's child`, tok);
        return true;
      }
    }
    // A class for every child at all times (a vertical field's `*:w-full`): nsh's column stretches
    // its children already; one under a query or a place is taken.
    if (!pre.length && !post.length && !(all && when)) {
      this.gap("class", "an owner's class for all its children", tok);
      return true;
    }
    const r = this.resolveConds({ token: tok, status: "typed", refine: [], conds: pre }, rule);
    if (!r.ok || r.l.element || r.l.refine.length) {
      this.gap("class", "an owner's class for its children under a state", tok);
      return true;
    }
    // `justify-self-end` (a grid item at its column's end): nsh has no justify-self; an auto
    // margin before it does the same in a grid cell.
    const lowered = u === "justify-self-end" ? this.t.lowerToken("ml-auto") : u === "justify-self-start" ? this.t.lowerToken("mr-auto") : this.t.lowerToken(u);
    if (lowered.status !== "typed" || !lowered.call) {
      this.gap("class", lowered.reason ?? "no typed form", tok);
      return true;
    }
    this.placeStyles.push({ owner: [when, ...r.when].filter((x): x is string => !!x), place: placeConds, call: writeCall(lowered.call, true, this.writer, lowered.then) });
    return true;
  }

  /** A part's CSS `order` as a closure: its classes' `order-first` (-9999), `order-last` (9999),
   * `order-N`, a cva arm's under its variant; 0 without one. */
  orderOf(root: (JsxIR & { k: "el" }) | undefined): string {
    const val = (t: string) => (t === "order-first" ? -9999 : t === "order-last" ? 9999 : Number(t.match(/^order-(\d+)$/)?.[1] ?? NaN));
    const cls = root?.attrs.find((a) => a.form === "class")?.class;
    const base = classLits(cls).map(val).find((v) => !Number.isNaN(v));
    const cvas = (c: ClassIR | undefined): ClassIR[] => (!c ? [] : c.k === "variants" ? [c] : c.k === "cn" ? c.args.flatMap(cvas) : []);
    for (const call of cvas(cls)) {
      if (call.k !== "variants") continue;
      const decl = this.variantsDecls.get(call.fn);
      for (const [key, group] of Object.entries(decl?.variants ?? {})) {
        const arms = Object.entries(group).map(([lit, c]) => [lit, c.split(/\s+/).map(val).find((v) => !Number.isNaN(v)) ?? 0] as const);
        if (!arms.some(([, v]) => v !== 0)) continue;
        const f = this.fields.find((x) => x.tsName === key);
        const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
        if (!f || !e) continue;
        const match = e.variants.map((v) => `${e.name}::${v.name} => ${arms.find(([l]) => l === v.literal)?.[1] ?? 0},`).join(" ");
        return `move || match props.${f.field}.get() { ${match} }`;
      }
    }
    return `|| ${base ?? 0}`;
  }

  /** Whether this component is a part taking a place in an owner (crate::places). */
  placedPart(): boolean {
    const root = this.c.returns.map((r) => r.jsx).find((j) => j?.k === "el") as (JsxIR & { k: "el" }) | undefined;
    const slot = root?.attrs.find((a) => a.name === "data-slot" && a.value)?.value;
    return !!slot && !!this.t.places?.some((x) => x.parts.includes(slot) && x.owner !== this.c.name);
  }

  /** Whether this component's own JSX makes an element of slot `slot`. */
  makesSlot(slot: string): boolean {
    return this.c.returns.some((r) => !!this.findEl(r.jsx, (e) => e.attrs.some((a) => a.name === "data-slot" && a.value === slot)));
  }

  /** A cva call: its base as literal classes, each variant group as an enum's methods. */
  variantsCall(decl: VariantsIR, args: string, rule: ElementRule | undefined, parts: StylePart[], variants: VariantCall[]) {
    for (const tok of decl.base.split(/\s+/).filter(Boolean)) if (!this.placeToken(tok, rule)) this.token(tok, rule, parts);
    for (const [key, group] of Object.entries(decl.variants)) {
      const f = this.fields.find((f) => f.tsName === key);
      // A boolean variant (`rule: { true: "..", false: "" }`): its arms' classes under the bool.
      if (f?.kind === "bool" && Object.keys(group).every((k) => k === "true" || k === "false")) {
        for (const [lit, classes] of Object.entries(group)) for (const tok of classes.split(/\s+/).filter(Boolean)) this.token(tok, rule, parts, lit === "true" ? `props.${f.field}.get()` : `!props.${f.field}.get()`);
        continue;
      }
      if (!f?.enumName) {
        this.gap("class", `variant group ${key} without an enum prop`, args);
        continue;
      }
      const e = this.enumNamed(f.enumName)!;
      if (decl.defaults[key]) e.default = decl.defaults[key];
      // The variants in the cva map's order (the TS union's is the checker's).
      const order = Object.keys(group);
      e.variants.sort((a, b) => (order.indexOf(a.literal) + 1 || 1e3) - (order.indexOf(b.literal) + 1 || 1e3));
      // Per element state: a method with a match on the enum.
      const byState = new Map<string, Map<string, { refine: string[]; call: string }[]>>();
      const sizes = new Map<string, string>();
      for (const [lit, classes] of Object.entries(group)) {
        const armVariant = e.variants.find((v) => v.literal === lit);
        const arm = armVariant ? `props.${f.field}.get() == ${e.name}::${armVariant.name}` : undefined;
        const slotMap = this.rootSlot ? this.t.slotClasses?.(this.rootSlot) : undefined;
        const tokens = classes
          .split(/\s+/)
          .filter(Boolean)
          .flatMap((t) => (slotMap && slotMap[t] !== undefined ? slotMap[t].split(/\s+/).filter(Boolean) : [t]));
        for (const tok of tokens) {
          // An owner's class for its children by place, in this arm: crate::places.
          if (arm && this.placeToken(tok, rule, arm)) continue;
          // A joined group's classes for its children by place: its parts take them (crate::joined).
          if (this.rootSlot && /^(\*|\[&>\[data-slot\])/.test(tok) && this.t.joined?.some((g) => g.owner === this.rootSlot)) continue;
          // An owner's class for a part (given to the part) or for its icon child (the caller's icon keeps its tone).
          if (/^(?:[\w-]+:)*\*:data-\[slot=[\w-]+\]:/.test(tok) && this.groups.some((g) => g.owner === this.c.name && g.slotStyles?.some((x) => x.lit === lit && (tok.endsWith(`:${x.cls}`) || tok.replace(/\*:data-\[slot=[\w-]+\]:/, "") === x.cls)))) continue;
          if (/^(?:[\w-]+:)*\[&>\[data-slot=[\w-]+\]:is\([\w,]+\):(hover|active|focus-visible)\]:/.test(tok) && this.groups.some((g) => g.owner === this.c.name && g.slotStyles?.some((x) => x.lit === lit))) continue;
          if (/^\*:\[svg/.test(tok) && this.groups.some((g) => g.owner === this.c.name && g.svg)) {
            if (!tok.startsWith("*:[svg]:text-")) this.gap("class", "the tone of an icon the caller passes", `${key}=${lit}: ${tok}`);
            continue;
          }
          // A part's CSS `order`: its place in its owner (crate::places, `orderOf`).
          if (/^order-(first|last|\d+)$/.test(tok) && this.placedPart()) continue;
          if (arm && this.pseudoToken(tok, arm, classes)) continue;
          const l = this.t.lowerToken(tok);
          if (l.status === "ignored") continue;
          if (/LineHeight::/.test(JSON.stringify([l.call, l.then]))) this.uses.add("nsh_core::LineHeight");
          if (l.status === "unsupported") {
            this.gap("class", l.reason ?? "unsupported", `${key}=${lit}: ${tok}`);
            continue;
          }
          const r = this.resolveConds(l, rule);
          if (r.skip) continue;
          // A variant the arm's match cannot read (a container query, a slot around it, an icon
          // child): the class under the arm's condition and that variant, as a plain class is.
          if (r.ok && r.when.length && arm && l.conds.every((v) => /^(@|in-data-\[slot=|has-\[>\[data-slot=|has-data-\[(slot|icon)=)/.test(v))) {
            this.token(tok, rule, parts, arm);
            continue;
          }
          if (!r.ok || r.when.length) {
            this.gap("class", `variant ${l.conds.join(":")}`, `${key}=${lit}: ${tok}`);
            continue;
          }
          const isTextCall = false;
          const state = `${isTextCall ? "text:" : ""}${r.l.element ?? ""}`;
          if (!byState.has(state)) byState.set(state, new Map());
          const m = byState.get(state)!;
          if (!m.has(lit)) m.set(lit, []);
          m.get(lit)!.push({ refine: r.l.refine, call: writeCall(r.l.call!, true, this.writer, r.l.then) });
        }
      }
      const call: VariantCall = { states: {}, text: {} };
      if (sizes.size) {
        const arms = e.variants.map((v) => `${e.name}::${v.name} => ${sizes.has(v.literal) ? `Some(${sizes.get(v.literal)})` : "None"},`).join("\n");
        e.methods.push(`/// The text size \`${key}\` sets, if any.\nfn text_size(self) -> Option<${this.t.text?.sizeType}> {\nmatch self {\n${arms}\n}\n}`);
        call.size = `props.${f.field}.get().text_size()`;
      }
      for (const [key2, m] of byState) {
        const isText = key2.startsWith("text:");
        const state = key2.replace(/^text:/, "");
        const method = `${this.branch ? `${this.branch}_` : ""}${isText ? "text_" : ""}${state ? `${state.replace(/_style$/, "")}_style` : "style"}`;
        if (!e.methods.some((x) => x.includes(`fn ${method}(`))) {
          const arms = e.variants.map((v) => {
            const items = m.get(v.literal);
            return { name: v.name, body: items?.length ? `s${nest(items)}` : "s" };
          });
          const grouped = new Map<string, string[]>();
          for (const a of arms) grouped.set(a.body, [...(grouped.get(a.body) ?? []), `${e.name}::${a.name}`]);
          const armText = [...grouped].map(([body, names]) => `${names.join(" | ")} => ${body},`).join("\n");
          e.methods.push(`/// \`${key}\` ${isText ? "text " : ""}classes${state ? ` under \`${state.replace(/_style$/, "")}\`` : ""}.\nfn ${method}(self, s: StyleRefinement) -> StyleRefinement {\nmatch self {\n${armText}\n}\n}`);
          this.uses.add("StyleRefinement");
        }
        (isText ? call.text! : call.states)[state] = `props.${f.field}.get().${method}(s)`;
      }
      variants.push(call);
    }
  }

  element(j: JsxIR, root: boolean): string {
    if (j.k === "text") return JSON.stringify(j.v.trim());
    if (j.k === "el" && j.tagKind === "host" && j.tag === "span") j = inlineRun(j) ?? j;
    if (j.k === "expr") {
      // `{null}`, `{undefined}`, `{false}`: nothing.
      if (/^(null|undefined|false)$/.test(j.text.trim())) return "";
      // `{children && <span>{children}</span>}`: the element, hidden while the caller gives no children
      // (nsh places a component's children once: a `when` would place them again).
      const jc = (j as { then?: JsxIR }).then;
      if (j.form === "and" && jc && j.text.trim() === "children") {
        this.needsChildren = true;
        return `${this.element(jc, false)}.style_when(move || props.children.get().is_empty(), |s| s.hidden())`;
      }
      // `{children ?? <Icon/>}`: the caller's children, or the default while there are none.
      const jo = (j as { else?: JsxIR }).else;
      if (j.form === "or" && jo && j.text.trim() === "children") {
        this.needsChildren = true;
        const d = this.element(jo, false);
        return d ? `\u0000.child(when(move || props.children.get().is_empty(), move || ${d})).child(props.children)` : "props.children";
      }
      // A list of elements the render built by statements (`{parts}`): its keyed rows.
      if (this.build?.has(j.text.trim())) return this.build.list(j.text.trim());
      if (this.stringChildren && (j.form === "children" || j.text === "children" || j.text === "props.children")) {
        return `nsh_core::prelude::text(move || props.children.get()${this.fields.find((f) => f.tsName === "children")?.kind === "option" ? ".unwrap_or_default()" : ""})`;
      }
      // Another value's children (`aside.children`, a field of a props struct): that value's, followed.
      if (j.form === "children" && /^\w+\.children$/.test(j.text.trim()) && j.text.trim() !== "props.children") {
        try {
          const v = new Tx(this.txScope()).expr(parse(j.text.trim()));
          if (v.type === "Option<crate::node::Content>") return `dynamic(move || ${v.code}.unwrap_or_default().place())`;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      if (j.form === "children" || j.text === "children" || j.text === "props.children") {
        this.needsChildren = true;
        return "props.children";
      }
      // `{cond && <X/>}`: nothing when the condition is false at compile time, else a `when`.
      const jt = (j as { then?: JsxIR }).then;
      if (j.form === "and" && jt) {
        let c: string | undefined;
        try {
          c = cond(j.text, this.scope());
        } catch {
          c = undefined;
        }
        const k = c === undefined ? undefined : constant(c);
        if (k === false) return "";
        if (k === true) return this.element(jt, false);
        if (c !== undefined) return `when(${/^\w+\(\)$/.test(c) && !/^(view|text)\(\)$/.test(c) ? c.slice(0, -2) : `move || ${c}`}, ${thunk(this.narrowedWhile(j.text, () => this.element(jt, false)))})`;
      }
      // `{c ? <A/> : b}`: a `when` on the condition.
      const je = (j as { else?: JsxIR }).else;
      if (j.form === "cond" && jt && je) {
        let c: string | undefined;
        try {
          c = cond(j.text, this.scope());
        } catch {
          c = undefined;
        }
        const k = c === undefined ? undefined : constant(c);
        if (k !== undefined) return this.element(k ? jt : je, false);
        if (c !== undefined) {
          // A branch of only the children: a view laid out as the element, its text runs in texts.
          const runs = (k: string) => (k === "props.children" && this.runsLayout !== undefined && this.t.textRun ? `view()${this.runsLayout}.flex_1().min_w_0().children_each(props.children, move |child, _| -> AnyElement { if child.is_text() { ${this.t.textRun}.child(child).into_element() } else { child.into_element() } })` : k);
          const a = runs(this.narrowedWhile(j.text, () => this.element(jt, false))) || "view().hidden()";
          const b = runs(this.element(je, false));
          const test = /^\w+\(\)$/.test(c) ? c.slice(0, -2) : `move || ${c}`;
          // `{c ? <A/> : null}`: A while c holds, nothing else.
          if (!b) return `when(${test}, move || ${a})`;
          return `when(${test}, move || ${a}).otherwise(move || ${b})`;
        }
      }
      // An element held in a const of the body (`{shape}`): its JSX, made here.
      const held = /^\w+$/.test(j.text.trim()) ? this.c.locals.find((l) => l.name === j.text.trim() && l.form === "element" && l.jsx) : undefined;
      if (held?.jsx) return this.element(held.jsx, false);
      // A string prop shown as it is (`<span>{text}</span>`).
      const tp = /^\w+$/.test(j.text) && !this.rowNames.has(j.text) ? this.fields.find((f) => f.tsName === j.text && f.inner === "SharedString") : undefined;
      if (tp) return `nsh_core::prelude::text(move || props.${tp.field}.get()${tp.kind === "option" ? ".unwrap_or_default()" : ""})`;
      // A slot prop placed as a child (`{description}`).
      const sp = /^\w+$/.test(j.text) && !this.rowNames.has(j.text) ? this.fields.find((f) => f.tsName === j.text && f.inner === "Slot") : undefined;
      if (sp?.slotDefault) {
        const d = this.slotDefault(sp.slotDefault);
        if (d) return `dynamic(move || props.${sp.field}.get().map(|s| s.element().into_element()).unwrap_or_else(|| ${d}.into_element()))`;
        return this.todo(`the default of ${sp.tsName}`, sp.slotDefault);
      }
      // `{empty ?? labels.empty}`: the slot while the caller gives one, else the other.
      const orElse = (j as { else?: JsxIR }).else;
      if (sp && j.form === "or" && orElse) {
        const other = this.element(orElse, false);
        if (other) return `when(move || props.${sp.field}.get().is_some(), move || props.${sp.field}.place(|e| e)).otherwise(${thunk(other)})`;
      }
      if (sp) return `props.${sp.field}.place(|e| e)`;
      // A list (`items.map((item) => <Row key={item.id} />)`): keyed rows (`each`), or nsh's
      // virtualized List where the pack names the list unbounded.
      if (j.form === "map" && j.body) {
        const l = this.list(j);
        if (l) return l;
      }
      // A value shown as text (`{count}`, `{title}`): one text binding.
      if (j.form === "value" || j.form === "reactive") {
        try {
          const tx = new Tx(this.txScope());
          const v = tx.expr(parse(j.text));
          // A node (a context's): made here, again when it is another.
          if (v.type === "crate::node::Node" || v.type === "crate::node::Content") return `dynamic(move || ${v.code}.place())`;
          if (v.type === "Option<crate::node::Content>") return `dynamic(move || ${v.code}.unwrap_or_default().place())`;
          // A terminal's line (crate::viewers::ansi), a line of code (the conversation highlight): its spans.
          if (v.type === "crate::viewers::ansi::AnsiLine") return `dynamic(move || ${v.code}.place())`;
          if (v.type === "crate::conversation::highlight::CodeLine") return `crate::conversation::highlight::code_line_spans(move || ${v.code})`;
          const shown = v.type === "SharedString" ? v.code : `SharedString::from(${tx.display(v)}.to_string())`;
          // A closure of the body read as it is (`word()`): the closure itself.
          return /^\w+\(\)$/.test(shown) ? `nsh_core::prelude::text(${shown.slice(0, -2)})` : `nsh_core::prelude::text(move || ${shown})`;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          return this.todo(`child expression: ${e.message}`, j.text);
        }
      }
      return this.todo(`child expression (${j.form})`, j.text);
    }
    // A component whose root is a fragment of parts each placed absolutely (ViewerSiblings' buttons
    // and position over what a viewer shows): one root, a layer over its parent that takes no
    // presses of its own (nsh's component has one root element).
    if (j.tagKind === "fragment" && root && this.absoluteParts(j.children)) {
      this.uses.add("nsh_core::PointerEvents");
      return `view().absolute().inset_0().pointer_events(PointerEvents::BoxNone)${j.children.map((c) => this.element(c, false)).filter((k) => k !== "").map((k) => `.child(${k})`).join("")}`;
    }
    // A root fragment of one element that fills its parent (`flex-1`) and parts placed absolutely
    // over it (a terminal's lines and its "Jump to end"): one root, a column that fills the parent
    // as the element did, the absolute parts placed against it as against the parent.
    if (j.tagKind === "fragment" && root) {
      const flow = j.children.filter((c) => !(c.k === "text" && !c.v.trim()) && !this.absoluteParts([c]));
      const fills = flow.length === 1 && flow[0].k === "el" && classLits(flow[0].attrs.find((a) => a.form === "class")?.class).includes("flex-1");
      if (fills && flow.length < j.children.length) return `view().relative().flex_1().min_h_0().min_w_0()${j.children.map((c) => this.element(c, false)).filter((k) => k !== "").map((k) => `.child(${k})`).join("")}`;
    }
    if (j.tagKind === "fragment") {
      return `[${j.children.map((c) => `${this.element(c, false)}.into_element()`).join(", ")}]`;
    }
    // HTML's form and its submit buttons (crate::form).
    if (j.k === "el" && j.tagKind === "host" && j.tag === "form") return this.form(j, root);
    if (j.k === "el" && j.tag !== "form") {
      const sub = this.submitOf(j);
      if (sub) return this.withSubmit(this.element({ ...j, attrs: j.attrs.filter((a) => !sub.attrs.includes(a)) }, root), sub.form, j);
    }
    // A one-line field in a form here: Return submits it (HTML's implicit submission).
    const kind = j.k === "el" ? j.attrs.find((a) => a.name === "type" && a.str)?.value : undefined;
    if (j.k === "el" && this.inForm > 0 && j.tagKind === "host" && j.tag === "input" && (!kind || /^(text|search|email|url|tel|password|number)$/.test(kind)) && !this.fieldInForm.has(j)) {
      this.fieldInForm.add(j);
      const el = this.element(j, root);
      if (topLevelCall(el, "on_submit") >= 0 || /^[{]|^when\(/.test(el.trim())) return el;
      return `${el}.on_submit({ let form = crate::form::current(); move |_: &str| crate::form::submit(form) })`;
    }
    // A React context's provider (`<ToneContext.Provider value={tone}>`, or React 19's `<Tone
    // value>`): at the root, the component provides its value as a memo to what it makes (nsh's
    // contexts are the component's); around a subtree, to that subtree alone (crate::node::scope),
    // a chain of providers around one child one scope.
    const ctxOf = (x: JsxIR) =>
      x.k === "el" && (x.tagKind === "provider" || (x.tagKind === "component" && !x.module && this.contextInfo(this.file, x.tag))) ? x.tag.replace(/\.Provider$/, "") : undefined;
    const ctxName = ctxOf(j);
    const ctx = ctxName ? this.contextInfo(this.file, ctxName) : undefined;
    if (ctx && j.k === "el") {
      const provides: string[] = [];
      let at: JsxIR & { k: "el" } = j;
      for (;;) {
        const name = ctxOf(at)!;
        const info = this.contextInfo(this.file, name)!;
        const va = at.attrs.find((a) => a.name === "value");
        try {
          const tx = new Tx(this.txScope());
          if (info.accessors) {
            // A struct of accessors, made once: given as it is.
            const inner = optOf(info.type)!;
            if (va?.value === undefined) throw new Todo("a provider of accessors without a value", name);
            provides.push(`provide_context(${info.path}(${tx.exprText(va.value, inner).code}));`);
          } else {
            const v = va?.value === undefined ? { code: info.default, type: info.type } : this.contextValue(va, info, tx);
            provides.push(`provide_context(${info.path}(computed(${thunk(v.code)})));`);
          }
          this.providedContexts.add(name);
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          this.todoStmt(`context value: ${e.message}`, va?.value ?? "");
        }
        const only = at.children.length === 1 ? at.children[0] : undefined;
        if (!root && only && only.k === "el" && ctxOf(only) && this.contextInfo(this.file, ctxOf(only)!)) {
          at = only;
          continue;
        }
        break;
      }
      // At the root its one element is the component's root (its classes, group and variables).
      const one = root && at.children.filter((c) => c.k !== "text" || c.v.trim()).length === 1;
      if (root) this.prelude.push(...provides);
      const kids = at.children.map((c) => this.element(c, one)).filter((k) => k !== "");
      const body = !kids.length ? "view()" : kids.length === 1 ? kids[0] : `[${kids.map((k) => `${k}.into_element()`).join(", ")}]`;
      if (root) {
        return kids.length > 1 ? `view()${kids.map((k) => `.child(${k})`).join("")}` : body;
      }
      return `crate::node::provided(move || { ${provides.join(" ")} }, move || ${body})`;
    }
    // A Provider part (base-ui's Tooltip.Provider): its children, as a transparent part.
    if (j.tagKind === "provider") {
      const kids = j.children.map((c) => this.element(c, false)).filter((k) => k !== "");
      if (!kids.length && j.attrs.some((a) => a.form === "spread")) {
        this.needsChildren = true;
        return "props.children";
      }
      return kids.length === 1 ? kids[0] : `view()${kids.map((k) => `.child(${k})`).join("")}`;
    }
    // A component of the same file wrapping one primitive with `{...props}` (DialogPortal,
    // DialogOverlay): that primitive, with the children given here.
    if (j.tagKind === "component" && !j.module) {
      const local = this.file.decls.find((d) => d.kind === "component" && d.name === j.tag) as ComponentIR | undefined;
      // Only a plain wrapper: one that reads a context or derives values is a component of its own.
      const el = local?.returns.length === 1 && !local.hooks.length && !local.locals.length ? local.returns[0].jsx : undefined;
      if (el && el.k === "el" && !el.children.length && el.attrs.some((a) => a.form === "spread" && a.value && /^\w+$/.test(a.value))) {
        // Its classes with the caller's where its `cn(.., className)` takes them (Viewer's own stay
        // with ViewerFrame's), else the caller's; the caller's other attributes after its own.
        const callerCls = j.attrs.find((a) => a.form === "class")?.class;
        const subst = (c: ClassIR): ClassIR => (c.k === "ref" && c.name === "className" ? (callerCls ?? { k: "lit", v: "" }) : c.k === "cn" ? { ...c, args: c.args.map(subst) } : c);
        const own = el.attrs.find((a) => a.form === "class");
        const takes = own?.class && JSON.stringify(own.class).includes('"name":"className"');
        const attrs = el.attrs
          .filter((a) => !(a.form === "class" && callerCls && !takes))
          .map((a) => (a.form === "class" && takes && a.class ? { ...a, class: subst(a.class) } : a))
          .concat(j.attrs.filter((a) => (a.form === "class" ? !takes : a.form !== "spread" && !el.attrs.some((x) => x.name === a.name && a.name !== "testID"))));
        // Hidden while it holds nothing (`empty:hidden`): what this call gives it says when.
        const present = this.emptyRule(j) ? this.presence(j.children) : undefined;
        // A hidden zero-size toolbar island still paints its 1pt spread
        // shadow at the row origin. Only mount populated trailing groups.
        // The lead has its own guard and the dock keeps its slot observers.
        if (
          this.c.name === "ViewerFrame" && j.tag === "ViewerToolGroup" && present && present !== "true" &&
          !j.attrs.some((a) => a.name === "data-viewer-edits" || a.value === "viewer-lead" || a.value === "viewer-dock-tools")
        ) {
          const group = this.element({ ...el, attrs, children: j.children }, root);
          return `when(move || ${present}, move || ${group})`;
        }
        this.pendingHidden = present && present !== "true" ? `.style_when(move || ${negate(present)}, |s| s.hidden())` : undefined;
        return this.element({ ...el, attrs, children: j.children }, root);
      }
    }
    // A held popup composed by its caller (`<Tooltip><TooltipTrigger render={..}/><TooltipContent>`).
    const composed = this.heldComposition(j, root);
    if (composed !== undefined) return composed;
    // Another module's parts of a held popup, wrapped (agentui's Menubar on DropdownMenu's parts):
    // its dropped Trigger is the element it renders (a button, or its `render`), its Content the
    // held component (api.json `held`: `<DropdownMenuContent ..>` is `DropdownMenu`, whose
    // `trigger` and open state the wrapper's spread passes on).
    if (j.tagKind === "component" && j.module) {
      const api = this.t.api?.(`${j.module.replace(/^@\//, "src/")}.tsx`);
      const held = Object.entries(api?.components ?? {}).find(([, c]) => c.held && c.from === j.tag);
      if (api?.drop?.includes(j.tag) && j.tag.endsWith("Trigger") && Object.values(api.components ?? {}).some((c) => c.held)) {
        const el = this.unwrapTrigger(j);
        if (el !== j) return this.element(el, root);
      }
      const info = held ? this.t.component?.(j.module, held[0]) : undefined;
      if (held && info) return this.componentCall({ ...j, tag: held[0] }, info, root);
    }
    // A part an area writes for nsh by hand.
    if (j.tagKind === "component" && this.t.areaElement) {
      const cx: AreaCx = {
        read: (n) => this.txName(n)?.read,
        slot: (n) => {
          const f = this.fields.find((x) => x.tsName === n && x.inner === "Slot");
          return f ? { place: `props.${f.field}.place(|e| e)`, given: `props.${f.field}.get().is_some()` } : undefined;
        },
        expr: (text, type) => new Tx(this.txScope()).exprAs(parse(text), type).code,
      };
      try {
        const a = this.t.areaElement(this.file.file, j, cx);
        if (a !== undefined) return a;
      } catch (e) {
        if (!(e instanceof Todo)) throw e;
        return this.todo(`${j.tag}: ${e.message}`, `<${j.tag} …>`);
      }
    }
    // Another generated module's component, or another of this file's: a call to its constructor.
    const info = j.tagKind === "component" ? (j.module ? this.t.component?.(j.module, j.tag) : this.localComponent?.(j.tag)) : undefined;
    if (info) return this.componentCall(j, info, root);
    // An inline `<svg>`: nsh's svg of its markup, written from its attributes (below).
    if (j.tagKind === "host" && j.tag === "svg") {
      const s = this.inlineSvg(j);
      if (!s) return this.todo("an <svg> of other than shapes with literal or typed attributes", `<svg …>`);
      this.svgRule = { rust: s.ctor };
      return this.element({ ...j, tag: "svg#inline", attrs: s.kept, children: [] }, root);
    }
    const rule = j.tagKind === "host" && j.tag === "svg#inline" && this.svgRule ? this.svgRule : this.t.element(j.tagKind === "host" ? "#host" : j.module, j.tag);
    if (!rule) return this.todo(`element <${j.tag}> (${j.tagKind}${j.module ? ` of ${j.module}` : ""})`, `<${j.tag} …>`);
    if (rule.omit) return "";
    if (rule.popup === "root") {
      // The Root owns the open state (base-ui's open/defaultOpen/onOpenChange) and the anchor.
      const open = this.addField({ tsName: "open", rust: "Option<bool>", doc: "Open (controlled; `defaultOpen` without it)." });
      const dflt = this.addField({ tsName: "defaultOpen", rust: "bool", doc: "Open at first, uncontrolled." });
      dflt.attrs = ["#[prop(default)]"];
      if (!this.events.some((e) => e.name === "OpenChange")) this.events.push({ name: "OpenChange", doc: "It opened or closed (`onOpenChange`).", args: { name: "open", rust: "bool" }, react: "onOpenChange" });
      this.prelude.push(`crate::popup::Popup::${rule.rootKind ? `${rule.rootKind}_root` : "root"}(move || props.${open.field}.get(), untracked(|| props.${dflt.field}.get()), move |open| cx.emit(${this.c.name}Event::OpenChange(open)));`);
      this.needsChildren = true;
      return "props.children";
    }
    if (rule.popup === "modal") return this.modal(j, rule);
    if (rule.popup === "close") return this.closePart(j);
    if (rule.popup === "menu-trigger") {
      // A menu's trigger is the held menu's `trigger` (api.json `held: "menu"`), not a part.
      return this.todo("a menu Trigger outside a held menu (api.json)", `<${j.tag} …>`);
    }
    if (rule.popup === "trigger" || rule.popup === "hover-trigger") {
      // The single press target: its `render` element (base-ui's composition), else a button.
      const render = this.addField({ tsName: "render", rust: "Option<Slot>", doc: "The element it renders as (base-ui's `render`), carrying the popup's anchor and toggle; without one, a button holding its children." });
      this.needsChildren = true;
      const hover = rule.popup === "hover-trigger";
      if (hover) {
        const delay = this.addField({ tsName: "delay", rust: "f64", doc: "How long the pointer rests on it before the card opens, in milliseconds (base-ui's `delay`)." });
        delay.attrs = ["#[prop(default = 600.0)]"];
        const close = this.addField({ tsName: "closeDelay", rust: "f64", doc: "How long the card stays once the pointer left the trigger and the card, in milliseconds (base-ui's `closeDelay`): time to move onto the card." });
        close.attrs = ["#[prop(default = 300.0)]"];
        this.prelude.push(`let popup = crate::popup::Popup::current();`, `effect(move || { if let Some(p) = popup { p.set_delay(std::time::Duration::from_millis(props.${delay.field}.get() as u64)); p.set_close_delay(std::time::Duration::from_millis(props.${close.field}.get() as u64)) } });`);
        return `crate::popup::trigger(popup, props.${render.field}, props.children, true)`;
      }
      return `crate::popup::trigger(crate::popup::Popup::current(), props.${render.field}, props.children, false)`;
    }
    if (rule.transparent) {
      const kids = j.children.map((c) => this.element(c, false)).filter((k) => k !== "");
      if (!kids.length && j.attrs.some((a) => a.form === "spread")) {
        this.needsChildren = true;
        return "props.children";
      }
      return kids.length === 1 ? kids[0] : `view()${kids.map((k) => `.child(${k})`).join("")}`;
    }
    if (rule.anchor && !(this.api?.held && rule.anchor === "overlay")) {
      const ctx = this.anchorType();
      if (rule.anchor === "provide") {
        if (!this.prelude.some((l) => l.includes("provide_context"))) this.prelude.push(`let anchor = element_ref();`, `provide_context(${ctx}(anchor));`);
      } else if (!this.prelude.some((l) => l.startsWith("let anchor"))) {
        this.prelude.push(`let anchor = use_context::<${ctx}>().map_or_else(element_ref, |a| a.0);`);
      }
    }
    if (rule.popup === "menu") {
      this.lazyChildren = true;
      return this.menuContent(j, rule);
    }
    for (const u of rule.uses ?? []) this.uses.add(u);
    if (rule.textProp) this.addField({ tsName: "text", rust: "Option<SharedString>", doc: "The submenu label (string children in TSX)." });
    if (rule.legend === "fieldset") {
      this.prelude.push("let legend = crate::label::fieldset();");
    }
    if (rule.legend === "legend") {
      const tx = this.addField({ tsName: "text", rust: "Option<SharedString>", doc: "Its text, the name of its fieldset (TSX: string children, through the face)." });
      this.prelude.push(`crate::label::legend(move || props.${tx.field}.get());`);
    }
    if (rule.naming) {
      const tx = this.addField({ tsName: "text", rust: "Option<SharedString>", doc: `Its text, the ${rule.naming === "title" ? "name" : "description"} of its popup's dialog (TSX: string children, through the face).` });
      this.prelude.push(`crate::popup::naming(crate::popup::Naming::${rule.naming === "title" ? "Title" : "Description"}, move || props.${tx.field}.get());`);
    }
    if (rule.label) {
      this.labelFor = true;
      const hf = this.addField({ tsName: "htmlFor", rust: "Option<SharedString>", doc: "The id of the control it names and activates (HTML's `for`); without one, the control inside it." });
      const tx = this.addField({ tsName: "text", rust: "Option<SharedString>", doc: "Its text, the name it gives its control (TSX: string children, through the face)." });
      this.prelude.push(`let label = crate::label::label(move || props.${hf.field}.get(), move || props.${tx.field}.get());`);
    }
    const parts: StylePart[] = [];
    if (root) this.ownParts = parts;
    const variants: VariantCall[] = [];
    const outerShimmers = this.shimmers;
    this.shimmers = [];
    this.elRoot = root;
    this.dataAttrs = new Map(j.attrs.filter((a) => a.form === "data" && a.value && /^\w+$/.test(a.value)).map((a) => [a.name, a.value!]));
    this.dataExprs = dataExprsOf(j);
    // An element whose slot some component tests with `in-data-[slot=x]:` marks what the component
    // makes (crate::slot): its content is inside it.
    const ownSlot = j.attrs.find((a) => a.name === "data-slot" && a.value)?.value;
    if (root && ownSlot && ["message-header", "message-footer", "bubble", "bubble-group", "bubble-reactions"].includes(ownSlot)) {
      this.prelude.push("let alignment = crate::slot::take_message_alignment();");
      this.token("self-end", rule, parts, "alignment.is_some_and(|align| align.get() == super::message::MessageAlign::End)");
    }
    const previousSlot = root && ownSlot ? JSON.stringify(this.file.decls).match(/\[\[data-slot=([\w-]+)\]~&\]:/)?.[1] : undefined;
    const siblingOwner = previousSlot && this.groups.find((group) => this.file.decls.some((decl) =>
      decl.kind === "component" && decl.name === group.owner && JSON.stringify(decl.returns).includes(`*:data-[slot=${previousSlot}]:`),
    ))?.owner;
    const followsSlot = previousSlot && classLits(j.attrs.find((attr) => attr.form === "class")?.class).some((token) => token.startsWith(`[[data-slot=${previousSlot}]~&]:`));
    const siblingSlot = siblingOwner && (ownSlot === previousSlot || followsSlot);
    if (siblingOwner === this.c.name) this.prelude.push(`crate::places::provide::<${siblingOwner}>(|_, style| style);`);
    if (siblingSlot) {
      this.prelude.push("let sibling_node = element_ref();");
      this.prelude.push(`let ${followsSlot ? "" : "_"}sibling_place = crate::places::take_slot::<${siblingOwner}>(Some(sibling_node), || 0, false, "${ownSlot}");`);
    }
    if (root && ownSlot === "button" && !this.prelude.includes('crate::has::count("button", || true);')) {
      this.prelude.push('crate::has::count("button", || true);');
      this.prelude.push('crate::slot::provide("button");');
    }
    if (ownSlot === "trace-line") {
      this.prelude.push('let interactive = crate::slot::inside("button") || crate::slot::inside("link");');
      this.prelude.push("let hovered = signal(false);");
      this.prelude.push("crate::ink::provide(move || if hovered.get() || props.status.get() == Some(TraceLineStatus::Error) { IconTone::Default } else { IconTone::Muted });");
      this.token("text-foreground", rule, parts, "hovered.get()");
    }
    if (root && ownSlot === "trace-icon") {
      this.prelude.push("let line = use_context::<TraceGroupGroup>();");
      this.token("opacity-60", rule, parts, "line.is_some_and(|g| g.status.get() == Some(TraceLineStatus::Pending))");
    }
    if (ownSlot && this.t.insideSlots?.has(ownSlot) && !this.prelude.includes(`crate::slot::provide("${ownSlot}");`)) this.prelude.push(`crate::slot::provide("${ownSlot}");`);
    if (root) {
      // A part whose root carries `data-k={prop}` (or local enum `data-k={state}`) an owner
      // somewhere tests (`has-data-[k=v]` / `peer-data-[k=v]`): it counts itself in while `v` holds.
      for (const a of j.attrs) {
        const k = a.name.match(/^data-([\w-]+)$/)?.[1];
        if (!k || !a.value || !/^\w+$/.test(a.value)) continue;
        const f = this.fields.find((x) => x.tsName === a.value);
        const loc = !f ? this.lowered.get(a.value) : undefined;
        const e = f?.enumName ? this.enumNamed(f.enumName) : loc ? this.enumNamed(loc.type) : undefined;
        const read = f ? `props.${f.field}.get()` : loc?.read;
        for (const test of this.t.hasData ?? []) {
          const [tk, tv] = test.split("=");
          const v = e?.variants.find((x) => x.literal === tv);
          if (tk !== k || !read || !v) continue;
          const line = `crate::has::count(${JSON.stringify(test)}, move || ${read} == ${e!.name}::${v.name});`;
          if (!this.prelude.includes(line)) this.prelude.push(line);
        }
      }
      const vars = this.provideVars(j);
      // A variable under a count of the group's (`has-data-[slot=x]:[--v:..]`) follows the count.
      if (vars.some((l) => /\bhas_/.test(l))) {
        this.provideGroup(j);
        this.prelude.push(...vars);
      } else {
        this.prelude.push(...vars);
        this.provideGroup(j);
      }
      if (this.siblings?.owner === this.c.name && !this.prelude.some((l) => l.startsWith("crate::siblings::provide"))) this.prelude.push(`crate::siblings::provide::<${this.c.name}>();`);
      if (this.direct && !this.prelude.includes("crate::label::direct();")) this.prelude.push("crate::label::direct();");
    }
    this.scroll = undefined;
    this.notMade = undefined;
    this.iconPad = {};
    const outerAppCls = this.appCls;
    this.appCls = [];
    const outerPseudo = this.pseudo;
    this.pseudo = { before: [], after: [] };
    const outerHitSlop = this.hitSlop;
    this.hitSlop = undefined;
    const outerJustify = this.justify;
    this.justify = [];
    const outerA11y = this.a11yState;
    const outerDynamic = this.a11yDynamic;
    this.a11yState = [];
    this.a11yDynamic = false;
    this.madeWhen = undefined;
    this.dropHidden = false;
    const parentSvg = this.svgSize;
    const parentSvgs = this.svgSizes;
    const parentSvgTokens = this.svgTokens;
    this.svgSize = undefined;
    this.svgSizes = [];
    this.svgTokens = [];
    let spread = false;
    const extra: string[] = [];
    if (root) {
      // Named peer mouse hover wiring on the peer's root element.
      for (const peer of this.peers.filter((p) => p.peer === this.c.name && p.hover)) {
        const local = `peer_${snake(peer.name)}`;
        extra.push(
          `.on_mouse_enter(move |_: &MouseEvent| { if let Some(p) = ${local} { p.hover.set(true); } })`,
          `.on_mouse_leave(move |_: &MouseEvent| { if let Some(p) = ${local} { p.hover.set(false); } })`,
        );
      }
    }
    if (root && this.roles && this.branch === undefined) {
      const role = this.addField({ tsName: "role", rust: "AccessibilityRole", doc: "Its role for screen readers, the caller's (agentui's `role` on its element)." });
      role.attrs = ["#[prop(default)]"];
      const live = this.addField({ tsName: "accessibilityLiveRegion", rust: "LiveRegion", doc: "How its changes are announced (a status: `polite`).", rename: "accessibilityLiveRegion" });
      live.attrs = [...live.attrs, "#[prop(default)]"];
      this.uses.add("nsh_core::LiveRegion");
      const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call it.", rename: "accessibilityLabel" });
      extra.push(`.role(props.${role.field})`, `.accessibility_live_region(props.${live.field})`, `.optional_label(move || props.${label.field}.get())`);
    }
    // `@container/name`: its width, by name, for the components made inside (crate::container).
    const cname = classLits(j.attrs.find((a) => a.form === "class")?.class).map((t) => t.match(/^@container\/([\w-]+)$/)?.[1]).find(Boolean);
    // Not on an owner's own root, whose group carries its queries: where it is inlined.
    const ownsQueries = root && this.groups.some((g) => g.owner === this.c.name && g.queries?.size);
    const owner = cname ? (this.file.decls.find((d) => d.kind === "component" && d.returns[0]?.jsx?.k === "el" && classLits(d.returns[0].jsx.attrs.find((a) => a.form === "class")?.class).includes(`@container/${cname}`)) as ComponentIR | undefined)?.name : undefined;
    const provides = !!cname && !ownsQueries && !!owner && ((this.inlinedElsewhere(owner) && this.c.name !== owner) || (root && cname === ownSlot));
    if (provides && (j.tagKind === "host" || this.branch !== undefined)) {
      const id = `width_${snake(cname)}`;
      const line = `let ${id} = crate::container::provide(${JSON.stringify(cname)});`;
      if (!this.prelude.includes(line)) this.prelude.push(line);
    }
    const qs = root ? [...(this.groups.find((x) => x.owner === this.c.name)?.queries ?? [])] : [];
    // A container's queries and width, as it is laid out (a signal set to an equal value wakes nothing).
    if (qs.length || cname) {
      const sets = [...(provides && (j.tagKind === "host" || this.branch !== undefined) ? [`width_${snake(cname!)}.set(w);`] : []), ...qs.map((q) => `q_${snake(q)}.set(${containerTest(q, "w")});`)];
      if (sets.length) extra.push(`.on_layout(move |b: &Bounds<Points>| { let w = b.size.width.0; ${sets.join(" ")} })`);
    }
    const todos: { what: string; ts: string }[] = [];
    /** Accessibility calls: on the element, or on the view an icon element sits in. */
    const wrapCalls: string[] = [];
    // The props a spread passes on are declared before the classes, which may read them (aria-invalid:).
    if (j.attrs.some((a) => a.form === "spread" && (!a.value || /^\w+$/.test(a.value)))) {
      // Its controlled values' reads, for the parts inside it (an Indicator) and its classes.
      for (const c of rule.controlled ?? []) {
        const value = this.addField({ tsName: c.value, rust: `Option<${c.rust}>`, doc: `${c.doc} (controlled; \`${c.default}\` without it).` });
        this.controlledReads.set(c.value, `props.${value.field}.get().unwrap_or_else(|| ${value.field}_own.get())`);
      }
      if (rule.member) this.controlledReads.set("checked", "checked.get()");
      for (const fw of Object.values(rule.forward ?? {})) {
        if (fw.event) continue;
        const ty = fw.rust ?? "()";
        for (const [n, path] of Object.entries(this.t.typeUses ?? {})) if (ty === n) this.uses.add(path);
        const f = this.addField({ tsName: fw.name, rust: ty, doc: fw.doc });
        const def = fw.default ? (fw.default === "default" ? "#[prop(default)]" : `#[prop(default = ${fw.default})]`) : ty === "bool" || ty === "f32" ? "#[prop(default)]" : "";
        if (def) f.attrs = [def];
      }
    }
    // `style={{ "--ratio": ratio }}`: CSS variables the classes read, set from props.
    this.cssVars = new Map();
    for (const a of j.attrs) {
      if (a.form !== "style" || !a.value) continue;
      for (const m of a.value.matchAll(/["'](--[\w-]+)["']\s*:\s*(\w+)/g)) {
        const f = this.fields.find((f) => f.tsName === m[2]);
        if (f) this.cssVars.set(m[1], f);
      }
    }
    if (this.pendingHidden) {
      extra.push(this.pendingHidden);
      this.pendingHidden = undefined;
    }
    for (const a of j.attrs) {
      // A held hint (agentui's Tooltip parts around this element, area-shell.ts): its tooltip.
      if (a.form === "hint" && a.jsx) {
        extra.push(`.tooltip(${this.element(a.jsx, false)})`);
        continue;
      }
      if (a.form === "data" || a.form === "key" || a.form === "render") continue;
      // A literal test id an area's rewrite gives a part (port-only automation ids).
      if (a.name === "testID" && a.str && a.value) {
        extra.push(`.test_id(${JSON.stringify(a.value)})`);
        continue;
      }
      // HTML's `<section aria-label>` is a region (a named landmark), as a browser exposes it.
      if (a.name === "aria-label" && j.tagKind === "host" && j.tag === "section" && !j.attrs.some((x) => x.name === "role")) wrapCalls.push(".role(AccessibilityRole::Region)");
      // An id relation (idRefs): the identified element carries its ref (unless it has one), the
      // controlling one names it (ARIA's `aria-controls`, nsh's `accessibility_controls`).
      if (a.name === "id" && !a.str && a.value && this.idRefs.has(a.value)) {
        if (!this.idRefs.get(a.value)!.ref) extra.push(`.element_ref(&${this.idRef(a.value)})`);
        continue;
      }
      if (a.name === "aria-controls" && !a.str && a.value && this.idRefs.has(a.value)) {
        extra.push(`.accessibility_controls(Some(${this.idRef(a.value)}))`);
        continue;
      }
      // A ref the body made (`useRef` given to `ref=`): the element carries it, with the listeners
      // the body's measuring effects became.
      if ((a.form === "ref" || a.name === "ref") && a.value && this.lowered.get(a.value)?.kind === "element") {
        const carried = [`.element_ref(&${this.lowered.get(a.value)!.read})`, ...this.attach.filter((x) => x.ref === a.value).map((at) => `.${at.method}(${at.code})`)];
        // A scroller whose only child is a virtualized list (a terminal's lines): the list scrolls,
        // so it takes the ref and its listeners (a follower's `follow_end`).
        const only = j.children.length === 1 ? j.children[0] : undefined;
        if (only?.k === "expr" && only.form === "map" && this.t.virtualList?.(this.file.file, this.c.name, only.text)) this.listCarry = carried;
        else extra.push(...carried);
        continue;
      }
      // A portal's element (`ref={setSlot}`, crate::node::Target): what fills it, placed in it.
      if ((a.form === "ref" || a.name === "ref") && a.value && this.lowered.get(a.value)?.target === "portal") {
        this.portalKids.push(`${this.lowered.get(a.value)!.read}.place()`);
        continue;
      }
      // A ref is the component's (forwarded refs are its methods: `methods`), never an attribute.
      if (a.form === "ref" || a.name === "ref") continue;
      // An attribute set from a dropped local (an id only relations read).
      if (a.value && /^\w+$/.test(a.value) && this.constants.has(a.value) && this.constants.get(a.value) === null) continue;
      // `x={c ? v : undefined}` with `c` false at compile time: not set.
      const un = a.value?.match(/^(\w+) \? .+ : undefined$/);
      if (un && this.constants.get(un[1]) === "false") continue;
      // `style={c ? x : style}` with `c` false at compile time: the caller's style, a host prop.
      const sc = a.form === "style" && a.value?.match(/^(\w+) \? .+ : (undefined|style)$/);
      if (sc && this.constants.get(sc[1]) === "false") continue;
      if (a.form === "style" && a.value && /^\{[^{}]*\}/.test(a.value) && [...a.value.matchAll(/["'](--[\w-]+)["']/g)].every((m) => this.cssVars.has(m[1]) || this.vars.get(m[1])?.owner === this.c.name)) continue;
      // `{ "--x": value, ...style }`: the module's style-object variables (the owner provides them)
      // and the caller's style, a host prop.
      if (a.form === "style" && a.value && /^\{[^{}]*\}( as [\w.]+)?$/.test(a.value.trim()) && [...a.value.matchAll(/["'](--[\w-]+)["']/g)].every((m) => this.styleVars.get(m[1])?.owner === this.c.name) && a.value.replace(/["']--[\w-]+["']\s*:\s*[\w.]+\s*,?|\.\.\.style\s*,?|as [\w.]+|[{}\s]/g, "") === "") continue;
      // A style made from a dropped local (`keyboardStyle`): dropped with it.
      if (a.form === "style" && a.value && [...this.constants].some(([k, v]) => v === null && new RegExp(`\\b${k}\\b`).test(a.value!))) continue;
      if (a.form === "class") {
        if (rule.parts?.self) {
          extra.push(this.partClasses(rule.parts.self, classLits(a.class)));
          continue;
        }
        const clsList = classLits(a.class);
        this.pseudoAll = clsList.join(" ");
        // `after:absolute after:-inset-N` (+ optional `pointer-fine:after:hidden`): nsh hit_slop.
        const hitInset = clsList.includes("after:absolute") && /^(view|nsh_base::button|nsh_base::link)\(\)/.test(rule.rust)
          ? clsList.map((t) => t.match(/^after:-inset-([\d.]+)$/)).find(Boolean)
          : undefined;
        if (hitInset) {
          const pts = (Number(hitInset[1]) * 4).toFixed(1);
          const fineHidden = clsList.includes("pointer-fine:after:hidden");
          extra.push(`.hit_slop(EdgeInsets::all(px(${fineHidden ? `if is_desktop() { 0.0 } else { ${pts} }` : pts})))`);
          this.hitSlopTokens = new Set(["after:absolute", hitInset[0], ...(fineHidden ? ["pointer-fine:after:hidden"] : [])]);
        }
        this.classes(this.idiomShown(a.class), rule, parts, variants);
        this.hitSlopTokens = undefined;
        this.pseudoAll = undefined;
        continue;
      }
      if (a.form === "spread") {
        // `{...(props as React.ComponentProps<"button">)}`: the props, retyped for the other branch.
        if (a.value && /^\(?\s*props\s+as\s+[\w.<>"' ]+\)?$/.test(a.value.trim())) {
          spread = true;
          continue;
        }
        // `{...(c ? { "aria-describedby": id } : {})}`: attributes an id relation sets, dropped with
        // the id (nsh relates elements by props); `{...props}` carries the props.
        if (a.value && !/^\w+$/.test(a.value)) {
          if (!/aria-(describedby|labelledby|controls)/.test(a.value)) todos.push({ what: "conditional attributes", ts: a.value });
          else this.gap("class", "an id relation (aria-describedby)", a.value);
          continue;
        }
        spread = true;
        continue;
      }
      if (rule.consumes?.includes(a.name)) continue;
      // A controlled value the component destructured and passes on (`checked={checked}`): its own.
      if (rule.controlled?.some((c) => c.value === a.name && a.value === a.name)) continue;
      const method = rule.props?.[a.name];
      const lit = a.value === undefined ? undefined : a.str ? { rust: JSON.stringify(a.value), kind: "string" as const } : literal(a.value);
      // A name the caller's `aria-label` overrides (a spread after it): the forwarded prop's default.
      if (a.name === "aria-label" && lit && rule.forward?.["aria-label"] && j.attrs.indexOf(a) < j.attrs.findIndex((x) => x.form === "spread")) {
        this.ariaDefault = lit.rust;
        continue;
      }
      if (a.name === "aria-label" && lit) {
        // A view names itself with `optional_label`; an nsh-base element by its own prop.
        const m = rule.props?.["aria-label"];
        wrapCalls.push(m && !rule.iconAttr ? `.${m}(${lit.rust})` : `.optional_label(move || Some(${lit.rust}.into()))`);
        continue;
      }
      // `aria-label={label}` before a spread forwarding the caller's: the forwarded prop's default.
      if (a.name === "aria-label" && !lit && a.value !== undefined && !a.str && rule.forward?.["aria-label"] && j.attrs.indexOf(a) < j.attrs.findIndex((x) => x.form === "spread")) {
        try {
          this.ariaDefault = new Tx(this.txScope()).exprAs(parse(a.value), "SharedString").code;
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // `aria-label={labels.x}`: its name, as it changes.
      if (a.name === "aria-label" && !lit && a.value !== undefined) {
        try {
          // A name that may be none (`label ?? labels?.x`): bound as an Option.
          const o = new Tx(this.txScope()).expr(parse(a.value));
          if (o.type === "Option<SharedString>" && !rule.props?.["aria-label"]) {
            wrapCalls.push(`.optional_label(move || ${o.code})`);
            continue;
          }
          const v = new Tx(this.txScope()).exprAs(parse(a.value), "SharedString");
          const m = rule.props?.["aria-label"];
          const fw = rule.forward?.["aria-label"]?.method;
          // The caller's `aria-label` (a spread after it) wins: this is the forwarded prop's default.
          if (fw && j.attrs.indexOf(a) < j.attrs.findIndex((x) => x.form === "spread")) {
            this.ariaDefault = v.code;
            continue;
          }
          wrapCalls.push(m && !rule.iconAttr ? `.${m}(move || ${v.code})` : fw ? `.${fw}(move || Some(${v.code}))` : `.optional_label(move || Some(${v.code}))`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // `role="log"`: a region of lines; what it announces is its `aria-live` (a log's own is polite).
      if (a.name === "role" && lit?.kind === "string" && JSON.parse(lit.rust) === "log") {
        if (!j.attrs.some((x) => x.name === "aria-live")) {
          this.uses.add("nsh_core::LiveRegion");
          wrapCalls.push(".accessibility_live_region(LiveRegion::Polite)");
        }
        continue;
      }
      // `aria-live="polite"`: announced as it changes; `"off"`: not (nsh's default).
      if (a.name === "aria-live" && lit?.kind === "string") {
        const live = ({ polite: "Polite", assertive: "Assertive", off: "" } as Record<string, string>)[JSON.parse(lit.rust)];
        if (live !== undefined) {
          if (live) {
            this.uses.add("nsh_core::LiveRegion");
            wrapCalls.push(`.accessibility_live_region(LiveRegion::${live})`);
          }
          continue;
        }
      }
      if (a.name === "role" && lit?.kind === "string") {
        const role = this.t.role?.(JSON.parse(lit.rust));
        // An alert with a `{...props}` spread after its role lets the caller make it polite
        // (`<Alert role="status">`): a `role` prop, the alert's own without one. (Other roles a
        // spread could override stay fixed: a prop is a node in every instance.)
        const later = j.attrs.indexOf(a) < j.attrs.findIndex((x) => x.form === "spread" && x.value && /^\w+$/.test(x.value));
        if (role && later && root && JSON.parse(lit.rust) === "alert") {
          const f = this.addField({ tsName: "role", rust: "Option<AccessibilityRole>", doc: `Its role for screen readers (default \`${JSON.parse(lit.rust)}\`).` });
          wrapCalls.push(`.role(move || props.${f.field}.get().unwrap_or(AccessibilityRole::${role}))`);
          continue;
        }
        if (role) {
          wrapCalls.push(`.role(AccessibilityRole::${role})`);
          continue;
        }
      }
      if (rule.iconAttr === a.name && a.value && this.t.iconName?.(a.value)) {
        extra.push(`.name(${this.t.iconName(a.value)})`);
        continue;
      }
      // `icon={muted ? MicOff01Icon : Mic01Icon}`: the icon follows the condition.
      const ic = rule.iconAttr === a.name ? a.value?.match(/^(.+?)\s*\?\s*(\w+Icon)\s*:\s*(\w+Icon)$/s) : null;
      if (ic && this.t.iconName?.(ic[2]) && this.t.iconName?.(ic[3])) {
        try {
          const c = new Tx(this.txScope()).cond(parse(ic[1]));
          extra.push(`.name(if ${c} { ${this.t.iconName(ic[2])} } else { ${this.t.iconName(ic[3])} })`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // A role screen readers skip (`presentation`, `none`): an nsh element without one is that.
      if (a.name === "role" && lit?.kind === "string" && /^"(presentation|none)"$/.test(lit.rust)) continue;
      // `aria-disabled`, `aria-current` (a breadcrumb's page): disabled, its accessibility state.
      if ((a.name === "aria-disabled" && (lit?.rust === "true" || lit?.rust === "\"true\"")) || (a.name === "aria-current" && lit?.kind === "string")) {
        const cur: Record<string, string> = { page: "Page", step: "Step", location: "Location", date: "Date", time: "Time", true: "True" };
        if (a.name === "aria-current" && !cur[JSON.parse(lit!.rust)]) {
          todos.push({ what: `attribute ${a.name}`, ts: `${a.name}={${a.value}}` });
          continue;
        }
        // Disabled: no presses, heard as dimmed (nsh's disabled view; React Native's aria-disabled).
        if (a.name === "aria-disabled") wrapCalls.push(".disabled(true)");
        else this.a11yState.push(`current: Some(nsh_core::AccessibilityCurrent::${cur[JSON.parse(lit!.rust)]})`);
        continue;
      }
      // `aria-pressed={pressed}` on a button: nsh-base's toggled trigger (`selected`), as it holds.
      if (a.name === "aria-pressed" && a.value !== undefined && !a.str && rule.rust === "nsh_base::button()") {
        try {
          extra.push(`.selected(move || ${new Tx(this.txScope()).cond(parse(a.value))})`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // `aria-busy={running || undefined}`, `aria-expanded={open}`: its accessibility state, as it holds.
      // `aria-current={current || undefined}` (the item shown among others): its current state.
      // `aria-current={selected ? "true" : undefined}` on a button (the item shown among others):
      // nsh-base's selected button, as React Native's `accessibilityState.selected` says it.
      if (a.name === "aria-current" && a.value !== undefined && !a.str && rule.rust === "nsh_base::button()") {
        try {
          extra.push(`.selected(move || ${new Tx(this.txScope()).cond(parse(ariaCondText(a.value)))})`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      if ((a.name === "aria-busy" || a.name === "aria-expanded" || a.name === "aria-current") && a.value !== undefined && !a.str) {
        try {
          const c = new Tx(this.txScope()).cond(parse(ariaCondText(a.value)));
          this.a11yState.push(a.name === "aria-busy" ? `busy: ${c}` : a.name === "aria-current" ? `current: (${c}).then_some(nsh_core::AccessibilityCurrent::True)` : `expanded: Some(${c})`);
          this.a11yDynamic = true;
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      if (a.name === "aria-hidden" && (lit?.rust === "true" || lit?.rust === "\"true\"")) {
        // An element holding content: what it holds is hidden from screen readers (and its name).
        extra.push(j.children.length && !rule.iconAttr ? ".accessibility_elements_hidden(true)" : ".accessible(false)");
        continue;
      }
      const map = rule.maps?.[a.name];
      if (method && map && a.value !== undefined) {
        const p = this.fields.find((f) => f.tsName === a.value);
        const e = p?.enumName ? this.enumNamed(p.enumName) : undefined;
        if (p && e) {
          const arms = e.variants.filter((v) => map[v.literal]).map((v) => `${e.name}::${v.name} => ${map[v.literal]},`);
          extra.push(`.${method}(move || match props.${p.field}.get() { ${arms.join(" ")}${arms.length < e.variants.length ? " _ => " + Object.values(map)[0] + "," : ""} })`);
          continue;
        }
        if (lit?.kind === "string" && map[JSON.parse(lit.rust)]) {
          extra.push(`.${method}(${map[JSON.parse(lit.rust)]})`);
          continue;
        }
      }
      if (method && a.value !== undefined) {
        const p = this.fields.find((f) => f.tsName === a.value);
        const conv = rule.convert?.[a.name];
        if (p && conv) {
          extra.push(`.${method}(move || ${conv.replace("$", `props.${p.field}.get()`)})`);
          continue;
        }
        if (p || lit) {
          extra.push(`.${method}(${p ? `props.${p.field}` : lit!.rust})`);
          continue;
        }
      }
      // An add-on's `onClick` focusing its group's input (`parentElement?.querySelector("input")?.focus()`):
      // a press focusing the field the group holds (crate::text_input), no DOM query. A press on a
      // button inside it is the button's.
      if (a.name === "onClick" && /querySelector\("input"\)\?\.focus\(\)/.test(a.value ?? "")) {
        if (!this.prelude.some((l) => l.startsWith("let field_group "))) this.prelude.push("let field_group = crate::text_input::group();");
        extra.push(".focusable(false)", ".on_press(move || { if let Some(g) = field_group { g.focus() } })");
        // What it is to the group's classes: an add-on by its `align` (`has-[>[data-align=x]]`).
        const al = j.attrs.find((x) => x.name === "data-align" && x.value && /^\w+$/.test(x.value));
        const f = al && this.fields.find((x) => x.tsName === al.value);
        const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
        if (f && e) this.prelude.push(`if let Some(g) = field_group { g.hold(match untracked(|| props.${f.field}.get()) { ${e.variants.map((v) => `${e.name}::${v.name} => "align=${v.literal}",`).join(" ")} }); }`);
        continue;
      }
      // A link's `href` (nsh's link opens it) and `download` (the name a browser saves it as: nsh
      // hands the URL to the system, which saves or shows it; reported).
      if (/^nsh_base::link\(\)/.test(rule.rust) && (a.name === "href" || a.name === "download") && a.value !== undefined) {
        if (a.name === "download") {
          this.gap("class", "a link's download name: the system takes the URL", `download={${a.value}}`);
          continue;
        }
        try {
          const v = a.str ? JSON.stringify(a.value) : new Tx(this.txScope()).expr(parse(a.value)).code;
          const t = a.str ? "SharedString" : new Tx(this.txScope()).expr(parse(a.value)).type;
          extra.push(t === "Option<SharedString>" ? `.href(move || ${v}.unwrap_or_default())` : a.str ? `.href(${v})` : `.href(move || ${v})`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // `tabIndex={0}` on an element of no role of its own (a scroller): in the keyboard's order.
      if (a.name === "tabIndex" && a.value?.trim() === "0") {
        extra.push(".focusable(true)");
        continue;
      }
      // `tabIndex={-1}`: out of the keyboard's order, as nsh's unfocusable view.
      if (a.name === "tabIndex" && a.value?.trim() === "-1") {
        extra.push(".focusable(false)");
        continue;
      }
      // HTML's `title`: the hint the pointer's rest shows (crate::ui::tooltip's held form).
      if (a.name === "title" && a.value !== undefined) {
        try {
          const v = a.str ? `SharedString::from(${JSON.stringify(a.value)})` : new Tx(this.txScope()).exprAs(parse(a.value), "SharedString").code;
          extra.push(`.tooltip(crate::ui::tooltip::tooltip().child(nsh_core::prelude::text(move || ${v})))`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // HTML's button `type` (a form's submit or not): nsh's buttons submit nothing.
      if (a.name === "type" && j.tagKind === "host" && (j.tag === "button" || this.branch !== undefined)) continue;
      if (a.form === "handler" && a.value) {
        const h = this.handler(a.name, a.value, rule);
        if (h) {
          extra.push(h);
          continue;
        }
      }
      todos.push({ what: `attribute ${a.name}`, ts: `${a.name}={${a.value}}` });
    }
    // The owner's `*:data-[slot=x]:cls` for this part: its classes, after its own (CSS's child
    // selector outranks them), under the owner's variant when it is in an arm.
    if (root && this.rootSlot) {
      for (const g of this.groups) {
        if (g.owner === this.c.name) continue;
        for (let st of g.slotStyles ?? []) {
          if (st.slot !== this.rootSlot) continue;
          if (st.part && st.part !== this.c.name) continue;
          // Beside an add-on of an align its field group holds.
          if (st.align) {
            if (!this.prelude.some((l) => l.startsWith("let in_group "))) this.prelude.push("let in_group = crate::text_input::group();");
            this.token(st.cls, rule, parts, `in_group.is_some_and(|g| g.holds("align=${st.align}"))`);
            continue;
          }
          // A sticky inset from the scroller's padding (CSS) is one from its edge in nsh: the padding added.
          const ins = g.stickyPad !== undefined ? st.cls.match(/^()(-?)(top|bottom)-(\d+(?:\.\d+)?)$/) : null;
          if (ins) st = { ...st, cls: `${ins[1]}${ins[3]}-[${(ins[2] ? -1 : 1) * Number(ins[4]) * 4 + g.stickyPad!}px]` };
          let when: string | undefined;
          if (st.prop) {
            const of = this.groupFields.get(g.owner)?.get(st.prop);
            // A boolean variant's arm (`rule: { true: .. }`): while the owner's bool is it.
            if (of?.kind === "bool" && (st.lit === "true" || st.lit === "false")) {
              this.token(st.cls, rule, parts, `${this.groupCtx(g)}.is_some_and(|g| ${st.lit === "true" ? "" : "!"}g.${snake(st.prop)}.get())`);
              continue;
            }
            const e = of?.enumName ? this.enumNamed(of.enumName) : undefined;
            const variant = e?.variants.find((x) => x.literal === st.lit);
            if (!variant) {
              this.gap("class", "an owner's class for its part under a variant", st.cls);
              continue;
            }
            const lit = of?.kind === "option" ? `Some(${e!.name}::${variant.name})` : `${e!.name}::${variant.name}`;
            when = `${this.groupCtx(g)}.is_some_and(|g| g.${snake(st.prop)}.get() ${st.not ? "!=" : "=="} ${lit})`;
          } else {
            // Only inside the owner (CSS's child selector): its context is there.
            when = `${this.groupCtx(g)}.is_some()`;
          }
          this.token(st.cls, rule, parts, when);
        }
      }
    }
    // nsh-base's tab list: its indicator is the tabs' `after:` underline of the line variant (agentui
    // draws one under each tab and shows the selected one's; nsh-base travels one to the selected tab).
    if (rule.rust === "nsh_base::tabs()") {
      const group = this.groups.find((g) => g.data.has("orientation"));
      const vertical = group && this.groupRead(group, "orientation", "vertical");
      this.prelude.push(`let axis = crate::ui::direction::tab_list(${vertical ?? "false"});`);
      extra.push(".orientation(Some(axis))");
      const ind = this.tabIndicator(parts);
      if (ind) extra.push(ind);
    }
    // A part of a joined group (ButtonGroup): its place there styles it (crate::joined).
    for (const g of root && ownSlot ? (this.t.joined ?? []).filter((g) => g.parts.includes(ownSlot)) : []) {
      if (!this.prelude.some((l) => l.startsWith("let joined "))) this.prelude.push("let joined = crate::joined::take();");
      for (const st of g.styles) {
        // Keep the native ring above adjacent borders. Changing a focused
        // sibling's z-index also reorders Tab stops in nsh-core 0.8.1
        // (src/core/mod.rs:5242-5246,8554-8575).
        if (/focus/.test(st.cls)) continue;
        const at = st.place === "last" ? " && j.last()" : st.place === "notFirst" ? " && !j.first()" : "";
        const or = st.orient === "vertical" ? "j.vertical()" : st.orient === "horizontal" ? "!j.vertical()" : "true";
        const cond = or === "true" && !at ? "joined.is_some()" : `joined.is_some_and(|j| ${[or === "true" ? "" : or, at.replace(/^ && /, "")].filter(Boolean).join(" && ")})`;
        this.token(st.cls, rule, parts, cond);
      }
      if (ownSlot === "input") this.token("flex-1", rule, parts, "joined.is_some()");
    }
    // The owner of a joined group: its parts join along its orientation.
    if (root && ownSlot && this.t.joined?.some((g) => g.owner === ownSlot)) {
      const o = this.fields.find((f) => f.tsName === "orientation");
      const e = o?.enumName ? this.enumNamed(o.enumName) : undefined;
      const v = e?.variants.find((x) => x.literal === "vertical");
      this.prelude.push(`crate::joined::provide(move || ${v ? `props.${o!.field}.get() == ${e!.name}::${v.name}` : "false"});`);
    }
    // `[&_x]:cls` of an element around it (x its tag or slot): `in-data-[slot=S]:cls`.
    for (const d of this.t.descendantStyles ?? []) {
      if (d.x !== (ownSlot ? `slot:${ownSlot}` : "") && !(j.tagKind === "host" && d.x === j.tag && d.file === this.file.file)) continue;
      // What it has already (TableRow's own `border-b`): nothing to add.
      if (parts.some((p) => p.lowered.token === d.cls && !p.when)) continue;
      this.token(`in-data-[slot=${d.slot}]:${d.cls}`, rule, parts);
    }
    const scrollCtor = this.scroll;
    this.scroll = undefined;
    const notMade = this.notMade;
    this.notMade = undefined;
    // A border width with no color of its own takes the base layer's border color.
    const base = this.t.baseBorderColor;
    const widthIdx = parts.findIndex((p) => /^border(_[1-9]|_[tblrxyse])?$/.test(p.lowered.call?.method ?? "") && !/px\(0\.0\)/.test(JSON.stringify(p.lowered.call?.args)));
    if (base && widthIdx >= 0 && !parts.some((p) => p.lowered.call?.method === "border_color") && !variants.length) {
      const w = parts[widthIdx];
      // The base layer's color holds whatever condition the width is under (`* { border-color }`).
      parts.splice(w.when ? 0 : widthIdx + 1, 0, { lowered: { token: "(border color)", status: "typed", refine: [], conds: [], element: w.lowered.element, call: { method: "border_color", args: [{ k: "color", token: base }] } }, when: undefined });
    }
    // `flex flex-col` is a column, nsh's default: neither call.
    const plain = (p: StylePart, m: string) => !p.when && !p.lowered.element && !p.lowered.refine.length && p.lowered.call?.method === m;
    if (parts.some((p) => plain(p, "flex_col"))) for (let i = parts.length - 1; i >= 0; i--) if (plain(parts[i], "flex_col") || plain(parts[i], "flex_row")) parts.splice(i, 1);
    // Children that are its parts give their classes to the part's method.
    if (rule.parts) {
      for (const c of j.children) {
        if (c.k !== "el") continue;
        const m = rule.parts[`${c.module ?? "#host"}#${c.tag}`];
        const cl = c.attrs.find((a) => a.form === "class");
        if (m && cl) extra.push(this.partClasses(m, classLits(cl.class)));
      }
    }
    // The icons it holds follow its text color (CSS's currentColor): the nearest text-color class,
    // a cva group's per variant, or one under a state (`data-checked:`), as an icon tone.
    this.inks.push(this.inkOf(parts, j));
    // An icon child takes this element's `[&>svg]:size-N`.
    const popupOverlay = rule.popup === "positioner" || rule.popup === "hint";
    if (popupOverlay) this.regionHost = true;
    let hostClass = "";
    let children = j.children;
    if (rule.indicatorHost) {
      // base-ui's ItemIndicator inside an element: the nsh-base item's indicator, shown while
      // checked; the element around it gives its classes.
      const holds = (c: JsxIR): boolean => c.k === "el" && (this.t.element(c.tagKind === "host" ? "#host" : c.module, c.tag)?.indicator === true || c.children.some(holds));
      const wrap = children.find(holds);
      if (wrap && wrap.k === "el") {
        children = children.filter((c) => c !== wrap);
        const ind = wrap.tagKind === "host" ? wrap.children.find(holds) : wrap;
        const cls = classLits(wrap.attrs.find((a) => a.form === "class")?.class).filter(
          (t) => this.t.lowerToken(t).status === "typed" && !/^pointer-events-/.test(t) && !/^\[/.test(t),
        );
        extra.push(`.indicator_class(crate::popup::indicator_class(${JSON.stringify(cls.join(" "))}))`);
        const mark = ind && ind.k === "el" ? ind.children.map((c) => this.element(c, false)).filter(Boolean) : [];
        if (mark.length) extra.push(`.indicator(${mark[0]})`);
      }
    }
    const hasLead = children.some((c) => c.k === "el" && classLits(c.attrs.find((a) => a.form === "class")?.class).some((t) => t.startsWith("[span:has(>svg:first-child)+&]:")));
    if (hasLead && !this.prelude.includes("let lead_icon = signal(false);")) this.prelude.push("let lead_icon = signal(false);");
    // A descendant style an element above gave this slot (`**:data-[slot=x]:ml-auto`): after its own
    // classes, as CSS's descendant selector outranks them.
    for (const t of (ownSlot && this.slotDesc.get(ownSlot)) || []) this.token(t, rule, parts);
    // Classes under a state the typed styles lack (`group-aria-expanded/name:`): a class string nsh's
    // parser applies with the element's states, with the element's display (`hidden`), which they override.
    if (this.appCls.length) {
      const hid = parts.findIndex((p) => p.lowered.token === "hidden" && !p.when);
      if (hid >= 0) {
        parts.splice(hid, 1);
        this.appCls.unshift("hidden");
      }
      const classes = JSON.stringify(this.appCls.join(" "));
      const runtime = this.appCls.includes("auto-rows-min") && this.fields.some((f) => f.tsName === "class")
        ? `move || Some(SharedString::from(format!(${JSON.stringify(this.appCls.join(" ") + " {}")}, props.class.get().as_deref().unwrap_or_default())))`
        : `Some(SharedString::from(${classes}))`;
      parts.push({ lowered: { token: "(class string)", status: "typed", refine: [], conds: [], call: { method: "app_class", args: [{ k: "const", rust: runtime }] } } });
    }
    this.appCls = outerAppCls;
    if (this.justify.length) {
      // The last class that holds wins (CSS's cascade, conditions outranking none).
      const sorted = [...this.justify].sort((a, b) => (a.cond ? 1 : 0) - (b.cond ? 1 : 0));
      const base = sorted.filter((x) => !x.cond).pop()?.v ?? "stretch";
      const conds = sorted.filter((x) => x.cond).reverse();
      const pick = conds.reduceRight((acc, x) => `if ${x.cond} { ${JSON.stringify(x.v)} } else { ${acc} }`, JSON.stringify(base));
      extra.push(conds.length ? `.inline_style(move || crate::style::justify_items(${pick}))` : `.inline_style(crate::style::justify_items(${pick}))`);
    }
    this.justify = outerJustify;
    if (this.a11yState.length) wrapCalls.push(`.accessibility_state(${this.a11yDynamic ? "move || " : ""}AccessibilityState { ${this.a11yState.join(", ")}, ..AccessibilityState::default() })`);
    this.a11yState = outerA11y;
    this.a11yDynamic = outerDynamic;
    const madeWhen = this.madeWhen;
    if (this.dropHidden) {
      const hid = parts.findIndex((p) => p.lowered.token === "hidden" && !p.when);
      if (hid >= 0) parts.splice(hid, 1);
    }
    // An open state the module's parts read: the list's open values (a context), an item's open.
    if (rule.expanded === "item") {
      const v = this.fields.find((f) => f.tsName === "value");
      if (v) this.prelude.push(`if let Some(values) = use_context::<${this.expandedType("OpenValues")}>() { provide_context(${this.expandedType("Open")}(computed(move || values.0.with(|l| l.contains(&props.${v.field}.get()))))); }`);
    }
    const outerRuns = this.runsLayout;
    this.runsLayout = rule.textRuns || /^(view|scroll)\(\)/.test(rule.rust) ? styleChain(parts.filter((p) => !p.when && !p.lowered.element && !p.lowered.refine.length && /^(flex_row|flex_col|items_|justify_|gap)/.test(p.lowered.call?.method ?? "")), [], this.writer) : undefined;
    // A screen reader's text in its own JSX (`<span className="sr-only">More</span>`): its name,
    // not shown; nothing under `aria-hidden` (screen readers skip both).
    const srText = (c: JsxIR) => (c.k === "el" && c.tagKind === "host" && classLits(c.attrs.find((a) => a.form === "class")?.class).includes("sr-only") ? c : undefined);
    for (const c of children) {
      const sr = srText(c);
      if (!sr) continue;
      const hidden = j.attrs.some((a) => a.name === "aria-hidden" && /^"?true"?$/.test(a.value ?? ""));
      const t = sr.children.length === 1 && sr.children[0].k === "text" ? sr.children[0].v.trim() : undefined;
      // An expression (`{label}`): its value, translated as a string.
      let v: string | undefined;
      const x = sr.children.length === 1 && sr.children[0].k === "expr" ? sr.children[0].text : undefined;
      if (!hidden && !t && x !== undefined) {
        try {
          v = new Tx(this.txScope()).exprAs(parse(x), "SharedString").code;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      if (!hidden && t) wrapCalls.push(`.optional_label(move || Some(${JSON.stringify(t)}.into()))`);
      else if (!hidden && v) wrapCalls.push(`.optional_label(move || Some(${v}))`);
      else if (!hidden) this.gap("class", "a screen reader's text that is not a string", "sr-only");
    }
    children = children.filter((c) => !srText(c));
    // Text and values in a run (`{title}: {count}`): one text, as the browser lays them out.
    if (children.length > 1 && children.every((c) => c.k === "text" || (c.k === "expr" && (c.form === "value" || c.form === "reactive"))) && children.some((c) => c.k === "expr")) {
      const tpl = children.map((c, i) => (c.k === "text" ? (i ? c.v : c.v.trimStart()).replace(/[`$\\]/g, "\\$&") : `\${${(c as { text: string }).text}}`)).join("");
      children = [{ k: "expr", form: "reactive", text: `\`${tpl.trimEnd()}\``, loc: j.loc }];
    }
    const ownPseudo = this.pseudo;
    this.pseudo = { before: [], after: [] };
    // A virtualized list among the children takes the holder's gap, and its padding when it is the
    // only child (the rows scroll under it, as a CSS scroller's padding scrolls with its content).
    const outerHolder = this.holder;
    this.holder = { tokens: classLits(j.attrs.find((a) => a.form === "class")?.class), only: children.length === 1, took: false };
    const portal = this.portalKids;
    this.portalKids = [];
    const kids = [...portal, ...mergeIconPairs(children.map((c) => this.element(c, false)).filter((k) => k !== ""))];
    const tookPadding = this.holder.took;
    this.holder = outerHolder;
    this.pseudo = ownPseudo;
    const beforeViews = this.pseudoViews("before");
    const afterViews = this.pseudoViews("after");
    this.pseudo = outerPseudo;
    const ownHitSlop = this.hitSlop;
    this.hitSlop = outerHitSlop;
    this.runsLayout = outerRuns;
    this.inks.pop();
    const ownSvg = this.svgSize;
    this.svgSize = parentSvg;
    this.svgSizes = parentSvgs;
    this.svgTokens = parentSvgTokens;
    // `{...props}` carries the props the element takes to it, declared on the component under
    // their nsh names (`aria-label` → `accessibilityLabel`).
    if (spread) {
      // A value the element shows and reports (base-ui's checked/defaultChecked/onCheckedChange):
      // controlled when the prop is given, else the component's own signal from the default; a
      // change is set (uncontrolled) and emitted as a typed event (`CheckedChange(bool)`).
      for (const c of rule.controlled ?? []) {
        const value = this.addField({ tsName: c.value, rust: `Option<${c.rust}>`, doc: `${c.doc} (controlled; \`${c.default}\` without it).` });
        const dflt = this.addField({ tsName: c.default, rust: c.rust, doc: `${c.doc} at first, uncontrolled.` });
        dflt.attrs = ["#[prop(default)]"];
        const own = `${value.field}_own`;
        if (!this.prelude.some((l) => l.includes(`let ${own} `))) this.prelude.push(`let ${own} = signal(untracked(|| props.${dflt.field}.get()));`);
        const read = `props.${value.field}.get().unwrap_or_else(|| ${own}.get())`;
        this.controlledReads.set(c.value, read);
        if (rule.expanded === "values") {
          // The open values its items read: one memo, given to the element and provided.
          this.prelude.push(`let open_values = computed(move || ${read});`, `provide_context(${this.expandedType("OpenValues")}(open_values));`);
          extra.push(`.${c.method}(open_values)`);
        } else extra.push(`.${c.method}(move || ${c.show ? c.show.replace("$", read) : read})`);
        if (!this.events.some((e) => e.name === c.variant)) this.events.push({ name: c.variant, doc: `${c.doc} changed (\`${c.event}\`).`, args: { name: c.arg, rust: c.rust }, react: c.event });
        if (!c.argType) {
          // A handler with no value (a menu item's choice): the value it asks for from the current one.
          extra.push(`.${c.handler}(move || { let v = ${c.from.replace("$", `(${read})`)}; ${own}.set(v); cx.emit(${this.c.name}Event::${c.variant}(v)) })`);
          continue;
        }
        const v = c.from.replace("$", "v");
        extra.push(`.${c.handler}(move |v: &${c.argType}| { ${own}.set(${v}); cx.emit(${this.c.name}Event::${c.variant}(${v})) })`);
      }
      for (const [react, fw] of Object.entries(rule.forward ?? {})) {
        // An event the element handles itself (`onClick={onInterrupt}`) with a value, or by a
        // handler that is not a plain closure: its own handler (nsh keeps one per event; a caller's
        // handler is not merged in). A plain one takes the caller's event after it (below).
        const mergeable = !fw.arg && fw.method && extra.some((x) => x.startsWith(`.${fw.method}(move || `) && x.endsWith(")"));
        if (fw.event && !mergeable && j.attrs.some((x) => x.name === react && x.form === "handler")) {
          this.gap("class", `the caller's ${react} beside the element's own`, react);
          continue;
        }
        if (fw.event) {
          // A callback: an Event variant, emitted by the element's handler (with its value).
          if (!this.events.some((e) => e.name === fw.event)) this.events.push({ name: fw.event, doc: fw.doc, args: fw.arg ? { name: fw.arg.name, rust: fw.arg.rust } : undefined, react });
          // A forwarded ref's focus follows the element's own focus handlers.
          const track = rule.methods && fw.method === "on_focus" ? "focused.set(true); " : rule.methods && fw.method === "on_blur" ? "focused.set(false); " : "";
          // Return in a one-line field submits the form around it (crate::form), then tells the app.
          if (fw.form && !this.prelude.includes("let form = crate::form::current();")) this.prelude.push("let form = crate::form::current();");
          const submits = fw.form ? "crate::form::submit(form); " : "";
          const before = fw.before ? `${fw.before}; ` : "";
          if (fw.arg) extra.push(`.${fw.method}(move |v: &${fw.arg.argType}| { ${track}${submits}${before}cx.emit(${this.c.name}Event::${fw.event}(${fw.arg.from.replace("$", "v")})) })`);
          else {
            // The element's own handler of it (`onClick={toggleSidebar}`): both, its own first.
            const mine = extra.findIndex((x) => x.startsWith(`.${fw.method}(move || `) && x.endsWith(")"));
            if (mine >= 0) {
              // Its body's statements, unwrapped from their block (no block as a statement).
              const own = extra[mine].slice(`.${fw.method}(move || `.length, -1).trim();
              const stmts = /^\{[^]*\}$/.test(own) ? own.slice(1, -1).trim() : own;
              extra[mine] = `.${fw.method}(move || { ${stmts}${/[;}]$/.test(stmts) ? "" : ";"} ${track}${before}cx.emit(${this.c.name}Event::${fw.event}) })`;
            }
            else extra.push(`.${fw.method}(move || { ${track}${before}cx.emit(${this.c.name}Event::${fw.event}) })`);
          }
          continue;
        }
        let f = this.fields.find((f) => f.tsName === fw.name);
        if (!f) {
          const ty = fw.rust ?? "()";
          for (const [n, path] of Object.entries(this.t.typeUses ?? {})) if (ty === n) this.uses.add(path);
          const def = fw.default ? (fw.default === "default" ? "#[prop(default)]" : `#[prop(default = ${fw.default})]`) : ty === "bool" || ty === "f32" ? "#[prop(default)]" : "";
          f = { tsName: fw.name, field: rustIdent(snake(fw.name)), rust: `Prop<${ty}>`, inner: ty.replace(/^Option<(.*)>$/, "$1"), doc: fw.doc, attrs: def ? [def] : [], kind: ty === "bool" ? "bool" : ty.startsWith("Option<") ? "option" : "value" };
          this.fields.push(f);
        }
        if (!fw.method) continue;
        // `@name` in a conversion reads another forwarded prop.
        const conv = (show: string) => show.replace("$", `props.${f!.field}.get()`).replace(/@(\w+)/g, (_, n) => `props.${this.fields.find((x) => x.tsName === n)?.field ?? snake(n)}.get()`);
        if (react === "aria-label" && this.ariaDefault) {
          extra.push(`.${fw.method}(move || props.${f.field}.get().or_else(|| Some(${/^"/.test(this.ariaDefault) ? `${this.ariaDefault}.into()` : this.ariaDefault})))`);
          this.ariaDefault = undefined;
          continue;
        }
        extra.push(fw.show ? `.${fw.method}(move || ${conv(fw.show)})` : `.${fw.method}(props.${f.field})`);
        for (const a of fw.also ?? []) extra.push(`.${a.method}(move || ${conv(a.show)})`);
      }
      this.groupParts(rule, extra, j.tag);
    }
    if (ownHitSlop) {
      const conds = [ownHitSlop.coarse ? "!matches!(idiom(), Idiom::Desktop)" : undefined, ownHitSlop.when].filter(Boolean);
      const v = conds.length ? `if ${conds.join(" && ")} { ${ownHitSlop.slop.toFixed(1)} } else { 0.0 }` : ownHitSlop.slop.toFixed(1);
      if (rule.rust === "nsh_base::button()" || rule.rust === "nsh_base::link()" || rule.rust === "nsh_base::toggle()") {
        if (ownHitSlop.coarse) this.uses.add("nsh_core::element::Idiom");
        extra.push(`.hit_slop(EdgeInsets::all(px(${v})))`);
      } else if (rule.rust === "crate::press::press_button()") {
        if (ownHitSlop.coarse) this.uses.add("nsh_core::element::Idiom");
        const hi = extra.findIndex((x) => x.startsWith(".hit_slop("));
        if (hi >= 0) extra[hi] = `.hit_slop(move || props.hit_slop.get().max(${v}))`;
        else extra.push(`.hit_slop(${v})`);
      }
    }
    // `{...props}` carries children to the element it is spread on.
    // (Explicit JSX children replace them, even parts nsh's element draws itself: a Switch's Thumb.)
    if (!kids.length && !j.children.length && spread && rule.children !== false) {
      this.needsChildren = true;
      kids.push("props.children");
    }
    // A caller's icons inside it follow its text color (CSS's currentColor): it provides that tone
    // (crate::ink), which an icon given no tone reads where it is made. Only an element holding the
    // caller's children, with a text color of its own at rest.
    const holds = kids.includes("props.children") || (!kids.length && !j.children.length && spread && rule.children !== false);
    const inkHere = this.inkOf(parts, j);
    if (holds && inkHere && !inkHere.state && !rule.iconAttr && !this.prelude.some((l) => l.startsWith("crate::ink::provide"))) {
      // A tone that is one path (a part's one text color) is fixed: a context, no memo.
      this.prelude.push(/^[\w:]+$/.test(inkHere.tone) ? `crate::ink::provide_fixed(${inkHere.tone});` : `crate::ink::provide(move || ${inkHere.tone});`);
      for (const [ty, path] of Object.entries(this.t.typeUses ?? {})) if (inkHere.tone.includes(`${ty}::`)) this.uses.add(path);
    }
    // A caller's icons without a size take the one its classes give the icons it holds
    // (`[&_svg:not([class*='size-'])]:size-4`): it provides that side (crate::ink).
    if (holds && ownSvg !== undefined && !rule.iconAttr && !this.prelude.some((l) => l.startsWith("crate::ink::provide_size"))) {
      if (["InputGroupAddon", "InputGroupText"].includes(this.c.name)) {
        this.prelude.push("crate::ink::provide_addon_size();");
      } else this.prelude.push(`crate::ink::provide_size(${ownSvg.toFixed(1)});`);
    }
    // A scroller of one virtualized list (a terminal's lines): the list scrolls, its holder does not.
    const only = j.children.length === 1 ? j.children[0] : undefined;
    const virtHolder = only?.k === "expr" && only.form === "map" && !!this.t.virtualList?.(this.file.file, this.c.name, only.text);
    let ctor = (virtHolder ? undefined : scrollCtor) ?? rule.rust;
    // An element made from an attribute (`<img src>`: nsh's `image(src)`); its `alt` its name, an
    // empty one decorative (out of the screen reader's tree, as a browser leaves it).
    if (ctor.includes("$src")) {
      const sa = j.attrs.find((a) => a.name === "src");
      let src = 'SharedString::from("")';
      if (sa?.str) src = `SharedString::from(${JSON.stringify(sa.value)})`;
      else if (sa?.value) {
        try {
          const v = new Tx(this.txScope()).expr(parse(sa.value));
          src = optOf(v.type) !== undefined ? `${v.code}.unwrap_or_default()` : new Tx(this.txScope()).coerce(v, "SharedString");
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          return this.todo(`<${j.tag}> src: ${e.message}`, sa.value);
        }
      }
      ctor = ctor.replace("$src", `move || nsh_core::element::ImageSrc::from(${src})`);
      const alt = j.attrs.find((a) => a.name === "alt");
      if (alt?.str && !alt.value) wrapCalls.push(".accessible(false)");
      else if (alt?.str) wrapCalls.push(`.accessibility_label(${JSON.stringify(alt.value)})`);
      else if (alt?.value) {
        try {
          const v = new Tx(this.txScope()).exprAs(parse(alt.value), "SharedString");
          wrapCalls.push(`.optional_label(move || Some(${v.code}))`);
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
    }
    // A block of inline content with an inline box among it (a line and its cursor, `inline-block`):
    // one line, as CSS lays inline boxes out (nsh's view is a column).
    const inlineBox = (c: JsxIR): boolean => c.k === "el" ? c.tagKind === "host" && /(^|\s)inline-block(\s|$)/.test(classLits(c.attrs.find((a) => a.form === "class")?.class).join(" ")) : c.k === "expr" && c.form === "and" && !!c.then && inlineBox(c.then);
    const ownTokens = classLits(j.attrs.find((a) => a.form === "class")?.class);
    if (j.tagKind === "host" && ctor === "view()" && !ownTokens.some((t) => /^(flex|inline-flex|grid)$/.test(t)) && j.children.some(inlineBox) && j.children.every((c) => c.k !== "el" || inlineBox(c))) wrapCalls.push(".flex_row().flex_wrap()");
    // Children passed through to a view: each text run goes in a text node, other children stay
    // its items (CSS's anonymous inline boxes; nsh shows text only in a text element). Text
    // classes stay on the view: nsh cascades text style to the texts inside it, as CSS does.
    let eachChild = "";
    // A held popup's content is made each time it opens (`#[prop(lazy)]`): placed as it is, since
    // nsh 0.8 cannot place lazy children one by one (`children_each` keeps rows that are gone).
    // A joined group's children are its parts (ButtonGroupText holds its text): placed whole. Placed
    // one by one, nsh 0.8 made a held menu's lazy items among them stops of the keyboard focus.
    const joinedOwner = root && !!ownSlot && !!this.t.joined?.some((g) => g.owner === ownSlot);
    // Its `before:`/`after:` decorations, first and last among its children.
    if (beforeViews.length || afterViews.length) {
      if (!kids.length && holds) kids.push("props.children");
      kids.unshift(...beforeViews);
      kids.push(...afterViews);
    }
    // A container whose children are parts (a Field: its label, control, description): placed whole.
    // nsh 0.8 loses the rows of `children_each` when the caller's children change (an error shown).
    const lazyRuns = (this.lazyChildren && (this.api?.held === "popup" || this.api?.held === "dialog")) || joinedOwner || this.whole;
    // A hint's content is made each time it shows; nsh 0.8 places a caller's Rust children one by
    // one (`children_each`) only the first time, so they go whole to a component of the module's
    // own, made with the hint, which places them one by one, each text run in a wrapping text.
    if (!lazyRuns && this.api?.held === "hint" && /^view\(\)/.test(ctor) && kids.length === 1 && kids[0] === "props.children" && this.t.textRun) {
      const runs = `${this.c.name}Runs`;
      const runsFn = `${snake(this.c.name)}_runs`;
      kids[0] = `${runsFn}().child(props.children)`;
      this.moduleItems.set(runs, `/// The props of [\`${runs}\`].\n#[derive(Debug, Clone, PartialEq, Props)]\nstruct ${runs}Props {\n/// The hint's content.\nchildren: Prop<Children>,\n}\n\n/// A hint's content, made each time the hint shows: each text run in a text that wraps.\n#[component]\nfn ${runs}(props: ${runs}Props) -> impl IntoElement {\nview().flex_row().min_w_0().flex_shrink(1.0).items_center().gap_1().children_each(props.children, move |child, _| -> AnyElement { if child.is_text() { ${this.t.textRun}.child(child).into_element() } else { child.into_element() } })\n}`);
    }
    if (!lazyRuns && (/^(view|scroll)\(\)/.test(ctor) || rule.textRuns) && kids.length === 1 && kids[0] === "props.children" && this.t.textRun) {
      kids.length = 0;
      // shadcn's base layer colors the body's text (`color: foreground`); nsh's root text is black,
      // so an element holding text runs and no color of its own starts with that color (the
      // caller's classes, applied after, still override it).
      // A link takes its color from the text around it (Tailwind's preflight: `color: inherit`).
      const inheritsText = ownSlot === "trace-title" || ownSlot === "trace-icon";
      const baseText = inheritsText || /^nsh_base::link\(\)/.test(ctor) ? undefined : this.t.baseTextColor;
      if (baseText && !this.insideOwner && !parts.some((p) => p.lowered.call?.method === "text_color" && !p.when && !p.lowered.element && !p.lowered.refine.length)) {
        parts.unshift({ lowered: { token: "(base text color)", status: "typed", refine: [], conds: [], call: { method: "text_color", args: [{ k: "color", token: baseText }] } } });
      }
      // The element's own horizontal padding, against which an icon's padding is a margin.
      const padOf = (m: RegExp) => {
        const p = parts.find((p) => !p.when && !p.lowered.element && m.test(p.lowered.call?.method ?? ""));
        const step = p?.lowered.call?.method.match(/_(\d+)(p5)?$/);
        return step ? Number(step[1]) * 4 + (step[2] ? 2 : 0) : undefined;
      };
      const base = padOf(/^px_/) ?? 0;
      const edge = (side: "start" | "end", test: string, margin: string) => {
        const pad = this.iconPad[side];
        if (pad === undefined || pad === base) return "";
        return ` else if ${test} { view().${margin}(px(${(pad - base).toFixed(1)})).child(child).into_element() }`;
      };
      const at = this.iconPad.start !== undefined || this.iconPad.end !== undefined ? "at" : "_";
      const leads = this.prelude.includes("let lead_icon = signal(false);") || this.leadSoon;
      // An owner reading `has-[>svg]`: it reports its first child and how many it has; an icon
      // first is placed in a view taking the owner's `*:[svg]:` classes.
      const svgs = root && this.prelude.includes("let lead_svg = signal(false);");
      const lastImage = ownTokens.includes("*:[img:last-child]:rounded-b-xl");
      const paragraph = ownTokens.includes("[&_p:not(:last-child)]:mb-4") ? ".when(at.index() + 1 < at.count(), |s| s.mb_4())" : "";
      const toggle = root && this.c.name === "Toggle";
      const at2 = leads || svgs || lastImage || paragraph || toggle ? "at" : at;
      let report = leads ? "if at.index() == 0 { lead_icon.set(!child.is_text()); } " : "";
      if (toggle) {
        this.prelude.push("let edges = use_context::<super::toggle_group::ToggleEdges>();");
        report += `if let Some(edges) = edges {
          if at.index() == 0 { edges.start.set(at.count() > 1 && !child.is_text()); }
          if at.index() + 1 == at.count() { edges.end.set(at.count() > 1 && !child.is_text()); }
        }`;
      }
      let iconWrap = "";
      if (lastImage) {
        const last = this.addField({ tsName: "lastImage", rust: "bool", doc: "The last child is an image with rounded bottom corners." });
        last.attrs = ["#[prop(default)]"];
        iconWrap = ` else if at.index() + 1 == at.count() { when(move || props.${last.field}.get(), move || view().overflow_hidden().rounded_b(px(number::radius_xl())).child(child)).otherwise(move || child).into_element() }`;
      }
      if (svgs) {
        report += "if at.index() == 0 { lead_svg.set(!child.is_text()); kids.set(at.count() as u32); } ";
        const wrapParts: StylePart[] = [];
        for (const t of this.svgWrap) this.token(t, undefined, wrapParts);
        if (wrapParts.length) iconWrap = ` else if at.index() == 0 { when(move || svg.get(), move || view()${styleChain(wrapParts, [], this.writer)}.child(child)).otherwise(move || child).into_element() }`;
      }
      // Truncation on a view does not carry down to its synthesized text runs in nsh: forward it.
      const trunc = parts.some((p) => !p.when && !p.lowered.element && p.lowered.call?.method === "truncate")
        ? ".truncate()"
        : "";
      eachChild = `.children_each(props.children, move |child, ${at2}| -> AnyElement { ${report}if child.is_text() { ${this.t.textRun}${trunc}${paragraph}.child(child).into_element() }${iconWrap}${edge("start", "at.index() == 0", "ml")}${edge("end", "at.index() + 1 == at.count()", "mr")} else { child.into_element() } })`;
    }
    // The caller's children among the element's own (`{children}` before an icon): placed one by
    // one where they are, each text run in a text node.
    const ci = kids.indexOf("props.children");
    if (!eachChild && !lazyRuns && !rule.textProp && ci >= 0 && kids.length > 1 && (/^(view|scroll)\(\)/.test(ctor) || rule.textRuns) && this.t.textRun) {
      kids[ci] = `\u0000.children_each(props.children, move |child, _| -> AnyElement { if child.is_text() { ${this.t.textRun}.child(child).into_element() } else { child.into_element() } })`;
    }
    let extraText = "";
    if (rule.textProp) {
      // Its sibling Content realizes this row in the submenu's trigger slot.

      const tx = this.fields.find((f) => f.tsName === "text")!;
      extraText = `.child(when(move || props.${tx.field}.get().is_some(), move || nsh_core::prelude::text(move || props.${tx.field}.get().unwrap_or_default())))`;
      const i = kids.indexOf("props.children");
      if (i >= 0) kids.splice(i, 1);
      if (this.c.name === "ContextMenuSubTrigger") {
        // A renderer carries the trigger host into its sibling's menu. A children
        // placeholder here would read the Content's items as its own label.
        this.addField({ tsName: "renderLabel", rust: "Option<Renderer<SharedString>>", doc: "Composed submenu label, rendered in the trigger row." });
        extraText += `.child(dynamic(move || props.render_label.get().map(|render| render.render("label", SharedString::default()))))`;
      }
    }
    if (rule.legend === "legend") {
      const tx = this.fields.find((f) => f.tsName === "text")!;
      extraText = `.child(when(move || props.${tx.field}.get().is_some(), move || nsh_core::prelude::text(move || props.${tx.field}.get().unwrap_or_default())))`;
    }
    if (rule.legend === "fieldset") extra.push(".optional_label(move || legend.get())");
    if (rule.naming) {
      const tx = this.fields.find((f) => f.tsName === "text")!;
      extraText = `.child(when(move || props.${tx.field}.get().is_some(), move || nsh_core::prelude::text(move || props.${tx.field}.get().unwrap_or_default())))`;
    }
    if (rule.label) {
      // A press activates the control it names; the label is no stop of the keyboard focus, and
      // takes no presses while that control is disabled (agentui's pointer-events-none).
      extra.push(".focusable(false)", ".on_press(move || label.activate())", ".disabled(move || label.disabled())");
      const tx = this.fields.find((f) => f.tsName === "text")!;
      extraText = `.child(when(move || props.${tx.field}.get().is_some(), move || nsh_core::prelude::text(move || props.${tx.field}.get().unwrap_or_default())))`;
      this.labelFor = false;
    }
    // A spread on an inner element (a Trigger inside its Header): the caller's test id goes there.
    // Not under a container of agentui's own (a table's scroll): the container keeps the test id.
    if (!root && spread && !this.regionHost && !rule.iconAttr && !this.api && !/^(view|scroll)\(\)/.test(this.t.element(this.c.returns[0]?.jsx?.k === "el" ? (this.c.returns[0].jsx as JsxIR & { k: "el" }).module : undefined, this.c.returns[0]?.jsx?.k === "el" ? (this.c.returns[0].jsx as JsxIR & { k: "el" }).tag : "")?.rust ?? "view()")) {
      const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on the element agentui's props reach.", rename: "testID" });
      this.uses.add("crate::style::PartTestId");
      wrapCalls.push(`.part_test_id(props.${tid.field})`);
    }
    if (this.regionHost && spread) {
      // The popup element takes the host props its region root cannot.
      const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on its popup element.", rename: "testID" });
      const cls = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for its popup element." });
      this.uses.add("crate::style::PartTestId");
      wrapCalls.push(`.part_test_id(props.${tid.field})`);
      hostClass = `.app_class(props.${cls.field})`;
      this.regionHost = false;
    }
    // A part of its own JSX automation names (api.json `partIds`: slot → suffix): `<testID>:<suffix>`,
    // as the TSX library's stable part ids (port-only).
    const partId = ownSlot && !root ? this.t.api?.(this.file.file)?.partIds?.[this.c.name]?.[ownSlot] : undefined;
    if (partId) {
      const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on whichever element it renders as.", rename: "testID" });
      extra.push(`.when_some(untracked(|| props.${tid.field}.get()), |e, id| e.test_id(&format!("{id}:${partId}")))`);
    }
    if (rule.anchor === "host") extra.unshift(".element_ref(&anchor)");
    const held = this.api?.held === "hint" && rule.anchor === "overlay";
    if (rule.anchor === "overlay" && !held) extra.unshift(".anchor(&anchor)");
    if (held) this.holdHint(extra);
    let out: string;
    if (rule.iconAttr) {
      // An icon fills a view that takes its classes, role and name: the crate's icon is an image
      // whose size and accessibility are its own props, so a class or role given to the icon
      // (`size-4 animate-spin`, `role="status"`) is the view's, and the icon follows its size.
      // Its own text color first (`<HugeiconsIcon className="text-muted-foreground">`), then its holders'.
      // Its holder's classes for its icons (`[&>svg]:mt-0.5`) before its own.
      if (parentSvgTokens.length) {
        const given: StylePart[] = [];
        for (const t of parentSvgTokens) this.token(t, rule, given);
        parts.unshift(...given);
      }
      const ink = this.inkOf(parts, j) ?? [...this.inks].reverse().find((i) => i);
      const tone = ink && !extra.some((e) => e.startsWith(".tone(")) ? `.tone(${ink.tone})` : "";
      for (const [ty, path] of Object.entries(this.t.typeUses ?? {})) if (tone.includes(`${ty}::`)) this.uses.add(path);
      // Its text color is the icon's tone: no style of the element.
      if (tone) for (let i = parts.length - 1; i >= 0; i--) if (parts[i].lowered.call?.method === "text_color" && !parts[i].when && !parts[i].lowered.element && !parts[i].lowered.refine.length) parts.splice(i, 1);
      if (!parts.some((p) => /^(size|w|h)(_|$)/.test(p.lowered.call?.method ?? ""))) {
        const base = `${(parentSvg ?? 16).toFixed(1)}`;
        const sized = parentSvgs.length ? `move || px(${parentSvgs.reduceRight((acc, x) => `if ${x.when} { ${x.size.toFixed(1)} } else { ${acc} }`, base)})` : `px(${base})`;
        parts.push({ lowered: { token: "(parent's svg size)", status: "typed", refine: [], conds: [], call: { method: "size", args: [{ k: "const", rust: sized }] } } });
      }
      // Its name and tone known here: the crate's glyph, an image taking the icon's classes (no
      // Icon component, no view around it) unless it has a role or a name of its own.
      const nameCall = extra.find((e) => e.startsWith(".name("));
      const toneCall = [...extra.filter((e) => e.startsWith(".tone(")), tone].filter(Boolean).pop();
      const others = extra.filter((e) => e !== nameCall && !e.startsWith(".tone(") && !/^\.(accessible|accessibility_elements_hidden)\(/.test(e));
      if (nameCall && !others.length && !(rule.calls ?? []).length) {
        const nm = nameCall.slice(".name(".length, -1);
        const tn = toneCall ? `Some(${toneCall.slice(".tone(".length, -1)})` : "None";
        // agentui's `strokeWidth` (2 on its own icons; the icons' own is 1.5).
        const stroke = j.attrs.find((a) => a.name === "strokeWidth")?.value?.replace(/"/g, "");
        const strokeOk = stroke && /^\d+(\.\d+)?$/.test(stroke) && stroke !== "1.5";
        this.uses.add(strokeOk ? "super::icon::glyph_stroked" : "super::icon::glyph");
        const glyph = strokeOk ? `glyph_stroked(move || ${nm}, ${tn}, ${JSON.stringify(stroke)})` : `glyph(move || ${nm}, ${tn})`;
        out = wrapCalls.length ? `view()${wrapCalls.join("")}${styleChain(parts, variants, this.writer)}.child(${glyph}.w_full().h_full())` : `${glyph}${styleChain(parts, variants, this.writer)}`;
      } else {
        const icon = ctor + (rule.calls ?? []).join("") + extra.join("") + tone + ".w_full().h_full()";
        out = `view()${wrapCalls.join("")}${styleChain(parts, variants, this.writer)}.child(${icon})`;
      }
    } else {
      const clash = new Set([...(rule.controlled ?? []).map((c) => c.method), ...Object.values(rule.forward ?? {}).map((f) => f.method)]);
      const own = tookPadding ? parts.filter((p) => p.when || !/^(p|px|py|pt|pb|ps|pe|pl|pr)_/.test(p.lowered.call?.method ?? "")) : parts;
      out = ctor + (rule.calls ?? []).join("") + wrapCalls.join("") + extra.join("") + styleChain(bySpecificity(own), variants, this.writer, clash) + hostClass + extraText;
    }
    if (held) out = out.replace(".hint(std::time::Duration::ZERO)", "");
    // A held hint's content is made only while it shows: a row of triggers costs their tooltips nothing.
    for (const k of kids) out += k.startsWith("\u0000") ? k.slice(1) : held ? `.child(when(shown, move || ${k}))` : `.child(${k})`;
    out += eachChild;
    if (rule.rust === "nsh_base::tab()") out += ".map(|tab| crate::ui::direction::tab(tab, checked, props.disabled, select))";
    // A popup's overlay: shown while open against the trigger (crate::popup).
    if (rule.popup === "sub-trigger") {
      // In RTL the row receives presses directly. Native Submenu places its own handler in LTR.
      out += ".when_some(submenu, |row, popup| row.on_select(move || popup.set_open(true)))";
      out = `crate::popup::sub_trigger_row(crate::popup::Popup::current(), props.disabled, move |anchor, submenu| ${out}.element_ref(&anchor).into_element())`;
    } else if (rule.rust === "nsh_base::menu_item()") {
      const disabled = rule.member ? "item_disabled" : "props.disabled";
      out += `.when_some(crate::popup::menu_item_ref(${disabled}), |item, node| item.element_ref(&node))`;
    }
    // A held popup (api.json `held: "popup"`): its Root's state and its trigger in this component.
    const heldPopup = this.api?.held === "popup" && (rule.popup === "positioner" || rule.popup === "hint");
    if (heldPopup) this.holdPopup(rule.popup === "hint");
    // Opened by the pointer's rest and by a press (api.json `hoverPress`): a hover popup, its trigger toggling.
    const hp = heldPopup && rule.popup !== "hint" ? this.api?.hoverPress : undefined;
    if (hp) {
      const at = this.prelude.findIndex((l) => l.startsWith("let popup = crate::popup::Popup::held("));
      this.prelude[at] = this.prelude[at].replace(/, false\);$/, ", true);");
      this.prelude.splice(at + 1, 0, `popup.set_delay(std::time::Duration::from_millis(${hp.delay})); popup.set_close_delay(std::time::Duration::from_millis(${hp.closeDelay}));`);
    }
    const current = heldPopup ? "Some(popup)" : "crate::popup::Popup::current()";
    // A held popup's content is inside its slot, its trigger is not: the mark goes in the overlay.
    const marks = heldPopup ? this.prelude.filter((l) => l.startsWith("crate::slot::provide(")) : [];
    if (marks.length) this.prelude = this.prelude.filter((l) => !marks.includes(l));
    const built = (o: string) => (marks.length ? `{ ${marks.join(" ")} ${o} }` : o);
    if (rule.popup === "hint") out = `crate::popup::hint(${current}, move |o| ${built(out.replace(/^overlay\(\)/, "o"))})`;
    if (rule.popup === "positioner") {
      // Shown: base-ui's `initialFocus` (refs in it name their views), as nsh-base Popover's `Open`.
      if (!this.events.some((e) => e.name === "Open")) this.events.push({ name: "Open", doc: "It is shown, its content made: focusing a ref in it here moves the keyboard focus in (base-ui's `initialFocus`)." });
      // agentui's phone sheet (`sheet`, `sheetTitle`): nsh-base's bottom Sheet on a phone.
      const sh = this.fields.find((f) => f.tsName === "sheet");
      const st = this.fields.find((f) => f.tsName === "sheetTitle");
      if (sh || st) this.needsChildren = true;
      const sheet = sh && st ? `Some(crate::popup::PhoneSheet { enabled: props.${sh.field}, title: props.${st.field}, children: props.children })` : "None";
      out = hp?.shared === "nav-menu"
        ? `crate::shell::navigation_menu::content(popup, props.trigger, move || cx.emit(${this.c.name}Event::Open), move |o| ${built(out.replace(/^overlay\(\)/, "o"))})`
        : `crate::popup::positioner(${current}, ${sheet}, move || cx.emit(${this.c.name}Event::Open), move |o| ${built(out.replace(/^overlay\(\)/, "o"))})`;
    }
    if (heldPopup && hp?.shared !== "nav-menu") out = hp ? `view().child(crate::popup::held_hover_trigger(popup, props.trigger)).child(${out})` : `view().child(crate::popup::held_trigger(popup, props.trigger, ${rule.popup === "hint"})).child(${out})`;
    if (notMade) out = `when(move || !(${notMade}), move || ${out})`;
    if (madeWhen) out = `when(move || ${madeWhen}, move || ${out})`;
    // A panel is hidden while its value does not hold: nsh places a component's children once.
    if (rule.hiddenUnless) {
      const read = this.controlledReads.get(rule.hiddenUnless);
      if (read) out += `.style_when(move || !${read}, |s| s.hidden())`;
    }
    // base-ui renders an Indicator only while its value holds.
    if (rule.showWhen) {
      const read = this.controlledReads.get(rule.showWhen);
      out = read ? `when(move || ${read}, move || ${out})` : out;
    }
    if (siblingSlot) out += ".element_ref(&sibling_node)";
    if (ownSlot === "trace-line") {
      out += ".on_mouse_enter(move |_: &MouseEvent| hovered.set(interactive)).on_mouse_leave(move |_: &MouseEvent| hovered.set(false))";
    }
    // The shimmer over it while its conditions hold (crate::shimmer).
    if (this.shimmers.length) {
      const size = { xs: 12, sm: 14, base: 16, lg: 18 }[classLits(j.attrs.find((a) => a.form === "class")?.class).map((t) => t.match(/^text-(xs|sm|base|lg)$/)?.[1]).find(Boolean) ?? "sm"] ?? 14;
      const on = this.shimmers.includes("true") ? "true" : this.shimmers.length === 1 ? this.shimmers[0] : this.shimmers.map((c) => `(${c})`).join(" || ");
      out = `crate::shimmer::shimmer(move || ${on}, ${size.toFixed(1)}, ${out})`;
    }
    this.shimmers = outerShimmers;
    if (todos.length) {
      for (const t of todos) this.gaps.push({ component: this.c.name, kind: "todo", what: t.what, ts: t.ts });
      const comments = todos.map((t) => `// ${t.ts.replace(/\n/g, " ")}`).join("\n");
      out = `{\n${comments}\n${todoPlaceholder(todos.map((t) => t.what).join(", "))}\n${out}\n}`;
    }
    return out;
  }

  /** The shimmer conditions of the element being built (its `shimmer` classes'). */
  shimmers?: string[];

  /** Classes that place a modal popup in the window (`fixed top-1/2 left-1/2 -translate-*`,
   * `inset-8`, `max-sm:bottom-0`): the dialog layer's (crate::popup::ModalPlace), not the popup's.
   * Each is taken out of the class expression with the condition it is under. */
  stripPlace(c: ClassIR | undefined, test: string[] = []): ClassIR | undefined {
    if (!c) return c;
    const placing = (tok: string) => {
      const sv = splitVariants(tok);
      const u = sv.pop()!;
      if (sv.some((v) => /^data-(open|closed|ending-style|starting-style)$/.test(v))) return true;
      if (sv.some((v) => /^supports-/.test(v))) return true;
      if (/^(fixed|absolute|isolate|z-\d+|outline-none|m-auto|motion-\w+|transition|transition-\w+|animate-\w+|-?translate-.+|(top|left|right|bottom|inset|inset-[xy])-.+|max-w-\[calc\(100%-[\d.]+rem\)\]|max-h-\[min\(calc\(100%-[\d.]+rem\),\d+px\)\]|max-h-dvh-\d+|max-h-\[calc\(.*|bg-clip-padding|pb-safe(-or-\d+)?|pt-\[calc\(.*|h-dvh|[wh]-auto|w-full)$/.test(u)) {
        this.places.push({ tok, test: [...test] });
        return true;
      }
      return false;
    };
    switch (c.k) {
      case "lit": {
        const v = c.v.split(/\s+/).filter((t) => t && !placing(t)).join(" ");
        return { k: "lit", v };
      }
      case "cn":
        return { ...c, args: c.args.map((a) => this.stripPlace(a, test)!).filter(Boolean) };
      case "cond":
        return { ...c, then: this.stripPlace(c.then, [...test, c.test])!, else: c.else && this.stripPlace(c.else, [...test, `!(${c.test})`]) };
      default:
        return c;
    }
  }

  /** The condition (Rust) the place classes recorded by `stripPlace` matching `re` are under, "false" for none. */
  placeWhen(re: RegExp): string {
    const arms: string[] = [];
    for (const p of this.places) {
      if (!re.test(p.tok)) continue;
      if (!p.test.length) return "true";
      try {
        arms.push(p.test.length === 1 ? cond(p.test[0], this.scope()) : p.test.map((t) => `(${cond(t, this.scope())})`).join(" && "));
      } catch {
        this.gap("class", "a modal place's condition", p.test.join(" && "));
      }
    }
    const set = [...new Set(arms)];
    return set.length > 1 ? set.map((a) => `(${a})`).join(" || ") : set[0] ?? "false";
  }

  /** base-ui's Dialog (AlertDialog) Portal on nsh-base's dialog layer (crate::popup::modal): shown
   * while open, its Backdrop and Popup in it. The Popup's placing classes are the layer's place
   * (centred 1rem in; `inset-8` filling the window 2rem in; on a phone a sheet across the bottom or
   * the whole screen); its look stays its own. Escape closes it, a press on the backdrop too unless
   * it is an alert dialog; the layer keeps the keyboard focus and screen readers in it and gives the
   * focus back as it goes. Held (api.json `held: "dialog"`), its Root's state and its trigger are
   * this component's and its content is made each time it opens. */
  modal(j: JsxIR & { k: "el" }, rule: ElementRule): string {
    const els = j.children.filter((c): c is JsxIR & { k: "el" } => c.k === "el");
    const ruleOf = (c: JsxIR & { k: "el" }) => this.t.element(c.tagKind === "host" ? "#host" : c.module, c.tag);
    const local = (c: JsxIR & { k: "el" }): JsxIR & { k: "el" } => {
      if (c.tagKind !== "component" || c.module) return c;
      const d = this.file.decls.find((d) => d.kind === "component" && d.name === c.tag) as ComponentIR | undefined;
      const r = d?.returns[0]?.jsx;
      return r && r.k === "el" ? r : c;
    };
    const backdrop = els.map(local).find((c) => ruleOf(c)?.popup === "backdrop");
    const popupEl = els.map(local).find((c) => ruleOf(c)?.popup === "modal-popup");
    if (!popupEl) return this.todo("a dialog Portal without its Popup", `<${j.tag} …>`);
    const alert = !!rule.alert;
    // The backdrop's tint (agentui's index.css darkens it in dark: the theme's `overlay`).
    const bd = classLits(backdrop?.attrs.find((a) => a.form === "class")?.class);
    const tint = bd.find((t) => /^bg-black\/\d+$/.test(t));
    const backdropCls = tint === "bg-black/10" ? "bg-overlay" : tint ? `${tint} dark:bg-black/${Math.round((1 - (1 - Number(tint.split("/")[1]) / 100) * 0.65) * 100)}` : "bg-overlay";
    // A popup at a side (agentui's Sheet, `data-side={side}`): crate::popup::sheet_modal.
    const sideAttr = popupEl.attrs.find((a) => a.name === "data-side" && a.value && /^\w+$/.test(a.value));
    if (sideAttr) return this.sheetModal(popupEl, sideAttr.value!, backdropCls);
    // The popup: its look; its place is the layer's.
    this.places = [];
    const cls = popupEl.attrs.find((a) => a.form === "class");
    // agentui's index.css gives a dialog's popup the dialog shadow (`--tw-shadow: var(--shadow-dialog)`).
    const shadow: ClassIR = { k: "lit", v: "shadow-dialog" };
    const stripped = { ...popupEl, attrs: popupEl.attrs.map((a) => (a === cls ? { ...a, class: { k: "cn", fn: "cn", args: [shadow, this.stripPlace(a.class)!] } as ClassIR } : a)) };
    this.provideGroup(popupEl);
    this.regionHost = true;
    const content = this.element(stripped, false);
    this.regionHost = false;
    this.uses.add("crate::popup::ModalPlace");
    const fill = this.placeWhen(/^sm:inset-\d+$/);
    const tall = this.placeWhen(/^sm:max-h-\[min\(calc\(100%-4rem\)/);
    const bottom = this.placeWhen(/^max-sm:bottom-0$/);
    const screen = this.placeWhen(/^max-sm:inset-0$/);
    this.uses.add("nsh_core::element::Idiom");
    // An if-chain with the arms known at compile time folded.
    const chain = (arms: [string, string][], last: string): string => {
      const live = arms.filter(([c]) => c !== "false");
      const t = live.findIndex(([c]) => c === "true");
      const used = t >= 0 ? live.slice(0, t) : live;
      const end = t >= 0 ? live[t][1] : last;
      return used.length ? `${used.map(([c, v]) => `if ${c} { ${v} }`).join(" else ")} else { ${end} }` : end;
    };
    const phone = chain([[bottom, "ModalPlace::Bottom"], [screen, "ModalPlace::Screen"]], "ModalPlace::CENTER");
    const desk = chain([[fill, "ModalPlace::Fill(32.0)"], [tall, "ModalPlace::Center { x: 16.0, y: 32.0 }"]], "ModalPlace::CENTER");
    const place = phone === desk ? `move || ${desk}` : `move || if matches!(idiom(), Idiom::Phone) { ${phone} } else { ${desk} }`;
    if (!this.events.some((e) => e.name === "Open")) this.events.push({ name: "Open", doc: "It is shown, its content made: focusing a ref in it here moves the keyboard focus in (base-ui's `initialFocus`)." });
    const tid = this.fields.find((f) => f.tsName === "testID");
    const look = `crate::popup::ModalLook { alert: ${alert}, backdrop: ${JSON.stringify(backdropCls)}, backdrop_id: ${tid ? `props.${tid.field}` : "Prop::from(None)"} }`;
    const body = `move |place| ${content}.style_with(move |s| crate::popup::place_popup(s, place.get())).into_element()`;
    if (this.api?.held === "dialog") {
      this.holdPopup(false);
      return `view().child(crate::popup::held_trigger(popup, props.trigger, false)).child(crate::popup::modal(Some(popup), ${look}, ${place}, move || cx.emit(${this.c.name}Event::Open), ${body}))`;
    }
    return `crate::popup::modal(crate::popup::Popup::current(), ${look}, ${place}, move || cx.emit(${this.c.name}Event::Open), ${body})`;
  }

  /** agentui's Sheet (a Dialog Popup with `data-side={side}`) on nsh-base's dialog layer (crate::popup::
   * sheet_modal): the panel at its side, coming the distance its starting style translates it and
   * fading in over the backdrop (agentui's motion, natively); the panel's size per side is its classes (`data-[side=right]:w-3/4 data-[side=right]:sm:max-w-sm`),
   * the rest of the popup's look (its border on that side, its fill, its shadow) its content's. */
  sheetModal(popupEl: JsxIR & { k: "el" }, side: string, backdropCls: string): string {
    const f = this.fields.find((x) => x.tsName === side);
    const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
    if (!f || !e) return this.todo("a sheet's side that is not an enum prop", side);
    const cls = popupEl.attrs.find((a) => a.form === "class");
    const lits = classLits(cls?.class);
    // The panel's size per side (its width at the left and right), on a phone without `sm:`.
    const size = (lit: string, phone: boolean) =>
      lits
        .map((t) => t.match(new RegExp(`^data-\\[side=${lit}\\]:((?:sm:)?)((?:max-)?w-.+)$`)))
        .filter((m): m is RegExpMatchArray => !!m && !(phone && m[1]))
        .map((m) => m[2])
        .join(" ");
    const arms = e.variants.map((v) => {
      const d = size(v.literal, false);
      const p = size(v.literal, true);
      const str = (x: string) => (x ? `Some(SharedString::from(${JSON.stringify(x)}))` : "None");
      return `${e.name}::${v.name} => ${d === p ? str(d) : `if matches!(idiom(), Idiom::Phone) { ${str(p)} } else { ${str(d)} }`},`;
    });
    if (arms.some((a) => a.includes("Idiom::"))) this.uses.add("nsh_core::element::Idiom");
    const placement: Record<string, string> = { top: "Placement::Top", bottom: "Placement::Bottom", left: "Placement::Left", right: "Placement::Right" };
    const sides = e.variants.map((v) => `${e.name}::${v.name} => ${placement[v.literal] ?? "Placement::Right"},`);
    // The content: the popup's look, without what places it (nsh-base's) or sizes the panel.
    const strip = (c: ClassIR | undefined): ClassIR | undefined => {
      if (!c) return c;
      if (c.k === "lit") {
        const v = c.v.split(/\s+/).filter((t) => {
          if (!t) return false;
          const sv = splitVariants(t);
          const u = sv.pop()!;
          if (sv.some((x) => /^data-(ending-style|starting-style|open|closed)$/.test(x))) return false;
          if (/^(fixed|z-\d+|transition|transition-\w+|motion-\w+|bg-clip-padding|-?translate-.+|(top|left|right|bottom|inset|inset-[xy])-.+)$/.test(u)) return false;
          if (sv.some((x) => /^data-\[side=/.test(x)) && /^(h|w|max-w)-/.test(u)) return false;
          return true;
        });
        return { k: "lit", v: v.join(" ") };
      }
      if (c.k === "cn") return { ...c, args: c.args.map((a) => strip(a)!).filter(Boolean) };
      return c;
    };
    const stripped = { ...popupEl, attrs: popupEl.attrs.map((a) => (a === cls ? { ...a, class: strip(a.class) } : a)) };
    this.provideGroup(popupEl);
    this.regionHost = true;
    const content = this.element(stripped, false);
    this.regionHost = false;
    if (!this.events.some((x) => x.name === "Open")) this.events.push({ name: "Open", doc: "It is shown, its content made: focusing a ref in it here moves the keyboard focus in (base-ui's `initialFocus`)." });
    const tid = this.fields.find((x) => x.tsName === "testID");
    // How far the panel comes from its side as it enters (`data-starting-style:translate-x-[2.5rem]`).
    const slideTok = lits.map((t) => t.match(/data-starting-style:-?translate-[xy]-\[(-?[\d.]+)(rem|px)\]$/)).find(Boolean);
    const slide = slideTok ? Math.abs(Number(slideTok[1])) * (slideTok[2] === "rem" ? 16 : 1) : 0;
    const clsField = this.fields.find((x) => x.field === "class");
    const look = `crate::popup::SheetLook { backdrop: ${JSON.stringify(backdropCls)}, backdrop_id: props.${tid?.field ?? "test_id"}, slide: ${slide.toFixed(1)}, class: ${clsField ? "props.class" : "Prop::from(None)"} }`;
    // agentui's sheet does not scroll as a dialog's popup does (index.css): a view.
    let panel = content.replace(/^scroll\(\)/, "view()");
    if (clsField) {
      panel = panel.replace(
        ".app_class(props.class)",
        ".app_class(move || crate::popup::sheet_content_class(props.class.get()))",
      );
    }
    const args = `${look}, move || match props.${f.field}.get() { ${sides.join(" ")} }, move || match props.${f.field}.get() { ${arms.join(" ")} }, move || cx.emit(${this.c.name}Event::Open), move || ${panel}.w_full().flex_grow(1.0).into_element()`;
    if (this.api?.held === "dialog") {
      this.holdPopup(false);
      return `view().child(crate::popup::held_trigger(popup, props.trigger, false)).child(crate::popup::sheet_modal(Some(popup), ${args}))`;
    }
    return `crate::popup::sheet_modal(crate::popup::Popup::current(), ${args})`;
  }

  /** base-ui's Close: a press closing the popup it is in. Its static `render` element (a Button,
   * its children merged in at compile time) takes the press; as a part (`{...props}`), the
   * caller's `render` element, else a button holding its children. */
  closePart(j: JsxIR & { k: "el" }): string {
    let r = j.attrs.find((a) => a.form === "render")?.jsx;
    // A part (`{...props}`) rendering as a static element: the caller's props go to that element.
    const sp = j.attrs.find((a) => a.form === "spread" && a.value && /^\w+$/.test(a.value));
    if (r && r.k === "el" && sp && !r.children.length) r = { ...r, attrs: [...r.attrs, sp] };
    if (r) {
      // The caller's press handler runs, then it closes (base-ui's Close).
      const el = this.element(r, false);
      const own = el.match(/\.on_press\(move \|\| (cx\.emit\(\w+::Press\))\)/);
      const close = "if let Some(p) = popup { p.set_open(false) }";
      // Positioned over the content the caller gives, which may be made after it: on top (CSS paints
      // a positioned element over in-flow siblings).
      if (r.k === "el" && classLits(r.attrs.find((a) => a.form === "class")?.class).includes("absolute")) {
        const z = `${own ? el.replace(own[0], `.on_press(move || { ${own[1]}; ${close} })`) : `${el}.on_press(move || { ${close} })`}.z_index(1)`;
        return `{ let popup = crate::popup::Popup::current(); ${z} }`;
      }
      return `{ let popup = crate::popup::Popup::current(); ${own ? el.replace(own[0], `.on_press(move || { ${own[1]}; ${close} })`) : `${el}.on_press(move || { ${close} })`} }`;
    }
    const render = this.addField({ tsName: "render", rust: "Option<Slot>", doc: "The element it renders as (base-ui's `render`), a press on which closes its popup; without one, a button holding its children." });
    this.needsChildren = true;
    return `crate::popup::close(crate::popup::Popup::current(), props.${render.field}, props.children)`;
  }

  /** A class string as a module constant (rustfmt formats no chain holding a long literal). */
  classConst(name: string, doc: string, cls: string): string {
    const n = `${snake(this.c.name).toUpperCase()}_${name}`;
    this.moduleItems.set(n, `/// ${doc}\nconst ${n}: &str = ${JSON.stringify(cls)};`);
    return n;
  }

  /** A part's class tokens. */
  partTokens(c: ComponentIR | undefined): string[] {
    const root = c?.returns[0]?.jsx;
    return classLits(root?.k === "el" ? root.attrs.find((a) => a.form === "class")?.class : undefined);
  }

  /** Class tokens under an enum prop's `data-[k=v]:` / `group-data-[k=v]/x:` conditions → one class
   * string per variant (a `match`, `&'static str` each), for a widget part's hook. */
  classPerVariant(name: string, doc: string, tokens: string[], field: FieldDef, key: string): string {
    const e = field.enumName ? this.enumNamed(field.enumName) : undefined;
    if (!e) return this.classConst(name, doc, this.nshClasses(tokens).join(" "));
    const arms = e.variants.map((v) => {
      const picked = tokens.flatMap((t) => {
        const m = t.match(new RegExp(`^(?:group-)?data-\\[${key}=([\\w-]+)\\](?:/[\\w-]+)?:(.+)$`));
        if (!m) return [t];
        return m[1] === v.literal ? [m[2]] : [];
      });
      return `${e.name}::${v.name} => ${this.classConst(`${name}_${snake(v.name).toUpperCase()}`, `${doc} (${v.literal}).`, this.nshClasses(picked).join(" "))},`;
    });
    return `match props.${field.field}.get() { ${arms.join(" ")} }`;
  }

  /** agentui's Avatar parts on nsh-base's avatar (the TSX library's single component: `src`,
   * `name`, `size`, `fallback`, children over the picture): the root's classes on the avatar,
   * AvatarImage's as its `imageClass`, AvatarFallback's as its `fallbackClass` (per size: its
   * `group-data-[size=sm]/avatar:` classes), the root's `after:` ring a view over the picture. It
   * gives its size to its parts (AvatarBadge's group classes) and counts itself in an AvatarGroup
   * around it by size (AvatarGroupCount's `group-has-data-[size=x]/avatar-group:`). */
  nativeAvatar(): string {
    const size = this.fields.find((f) => f.tsName === "size");
    this.fields = size ? [size] : [];
    const src = this.addField({ tsName: "src", rust: "Option<SharedString>", doc: "The picture's URL (agentui's AvatarImage's `src`): it shows once loaded, the fallback until then and when it fails." });
    const name = this.addField({ tsName: "name", rust: "Option<SharedString>", doc: "The person's name: what screen readers say, and the initials without a `fallback`." });
    const fb = this.addField({ tsName: "fallback", rust: "Option<Slot>", doc: "The fallback's content in place of the initials (agentui's AvatarFallback)." });
    this.needsChildren = true;
    if (!this.events.some((e) => e.name === "StatusChange")) this.events.push({ name: "StatusChange", doc: "The picture started loading, loaded or failed (base-ui's `onLoadingStatusChange`).", args: { name: "status", rust: "nsh_base::AvatarStatus" } });
    const root = this.c.returns[0]?.jsx as JsxIR & { k: "el" };
    this.provideGroup(root);
    const parts: StylePart[] = [];
    const after: string[] = [];
    this.dataAttrs = new Map(root.attrs.filter((a) => a.form === "data" && a.value && /^\w+$/.test(a.value)).map((a) => [a.name, a.value!]));
    for (const t of this.partTokens(this.c)) {
      const af = splitVariants(t);
      if (af.includes("after")) {
        // The `after:` ring: a view over the picture (rules.md, before:/after: as child views).
        if (!/^mix-blend-/.test(af[af.length - 1])) after.push(af.filter((v) => v !== "after").join(":"));
        else this.gap("class", "a blend mode", t);
        continue;
      }
      this.token(t, undefined, parts);
    }
    this.dataAttrs = new Map();
    const ring: StylePart[] = [];
    for (const t of after) this.token(t, undefined, ring);
    // Inside an AvatarGroup: the group's `*:data-[slot=avatar]:` classes, and its size counted in.
    const groupCls = this.partTokens(this.file.decls.find((d) => d.kind === "component" && d.name === "AvatarGroup") as ComponentIR | undefined).flatMap((t) => t.match(/^\*:data-\[slot=avatar\]:(.+)$/)?.[1] ?? []);
    if (groupCls.length) {
      this.prelude.push(`let in_group = crate::slot::inside("avatar-group");`);
      for (const t of groupCls) this.token(t, undefined, parts, "in_group");
    }
    const sizes = [...new Set([...JSON.stringify(this.file.decls).matchAll(/group-has-data-\[size=([\w-]+)\]\/avatar-group:/g)].map((m) => m[1]))];
    if (sizes.length && size?.enumName) {
      const e = this.enumNamed(size.enumName)!;
      this.prelude.push(`if let Some(h) = use_context::<AvatarGroupSizes>() { let s = untracked(|| props.${size.field}.get()); ${sizes.map((v) => { const ev = e.variants.find((x) => x.literal === v); return ev ? `if s == ${e.name}::${ev.name} { h.${snake(v)}.update(|n| *n += 1); cleanup(move || { if let Some(n) = h.${snake(v)}.try_get() { h.${snake(v)}.try_set(n.saturating_sub(1)); } }); }` : ""; }).join(" ")} }`);
    }
    const img = this.nshClasses(this.partTokens(this.part("image")).filter((t) => !/^(size-full|aspect-square)$/.test(t))).join(" ");
    const fallbackCls = size ? this.classPerVariant("FALLBACK_CLASS", "The fallback's classes (agentui's AvatarFallback's)", this.partTokens(this.part("fallback")).filter((t) => !/^(flex|size-full)$/.test(t)), size, "size") : "None";
    return [
      "nsh_base::avatar()",
      `.src(move || props.${src.field}.get().map(nsh_core::element::ImageSrc::from))`,
      `.name(props.${name.field})`,
      img ? `.image_class(Some(SharedString::from(${this.classConst("IMAGE_CLASS", "The picture's classes (agentui's AvatarImage's).", img)})))` : "",
      `.fallback_class(move || Some(SharedString::from(${fallbackCls})))`,
      // A slot handed on: placed in the avatar's own slot when the caller gave one (else the initials).
      `.when(untracked(|| props.${fb.field}.with(Option::is_some)), |a| a.fallback(props.${fb.field}.place(|e| e)))`,
      `.on_status_change(move |s: &nsh_base::AvatarStatus| cx.emit(${this.c.name}Event::StatusChange(*s)))`,
      styleChain(parts, [], this.writer),
      ring.length ? `.child(view()${styleChain(ring, [], this.writer)}.pointer_events(PointerEvents::None))` : "",
      ".child(props.children)",
    ].filter(Boolean).join("\n");
  }

  /** A part whose element is the widget's own (AvatarFallback, inside nsh-base's fallback, which
   * takes its classes): its children, each text run in a text node. */
  nativeTextRuns(): string {
    this.fields = [];
    this.needsChildren = true;
    return `view().flex_row().items_center().justify_center().children_each(props.children, move |child, _| -> AnyElement { if child.is_text() { ${this.t.textRun}.child(child).into_element() } else { child.into_element() } })`;
  }

  /** agentui's AvatarGroup on nsh-base's avatar group: its classes as the group's class string (nsh's
   * parser has `-space-x-*`), every avatar shown unless `limit` says otherwise (agentui shows all),
   * `total` and `overflow` (the TSX library's), the avatars inside it marked (their ring) and
   * counted by size (AvatarGroupCount's classes). */
  nativeAvatarGroup(): string {
    this.fields = [];
    const limit = this.addField({ tsName: "limit", rust: "u32", doc: "At most this many of its avatars show (default: all, as agentui's)." });
    limit.attrs = ["#[prop(default = u32::MAX)]"];
    const total = this.addField({ tsName: "total", rust: "Option<u32>", doc: "How many people it stands for, when only the first are its children." });
    const over = this.addField({ tsName: "overflow", rust: "Option<Slot>", doc: "What stands for the people not shown (an AvatarGroupCount)." });
    this.needsChildren = true;
    const sizes = [...new Set([...JSON.stringify(this.file.decls).matchAll(/group-has-data-\[size=([\w-]+)\]\/avatar-group:/g)].map((m) => m[1]))];
    if (sizes.length) {
      this.moduleItems.set("AvatarGroupSizes", `/// How many avatars of each size an AvatarGroup holds (AvatarGroupCount's \`group-has-data-[size=x]\` classes).\n#[derive(Clone, Copy)]\nstruct AvatarGroupSizes {\n${sizes.map((v) => `${snake(v)}: Signal<u32>,`).join("\n")}\n}`);
      this.prelude.push(`provide_context(AvatarGroupSizes { ${sizes.map((v) => `${snake(v)}: signal(0u32)`).join(", ")} });`);
    }
    this.prelude.push(`crate::slot::provide("avatar-group");`);
    const cls = this.partTokens(this.c).filter((t) => !/^(group\/|\*:)/.test(t));
    const known = cls.filter((t) => /^-?space-[xy]-/.test(t));
    const parts: StylePart[] = [];
    for (const t of cls.filter((t) => !known.includes(t))) this.token(t, undefined, parts);
    if (!parts.some((p) => /^flex_(row|col)$/.test(p.lowered.call?.method ?? ""))) this.token("flex-row", undefined, parts);
    return [
      "nsh_base::avatar_group()",
      `.limit(props.${limit.field})`,
      `.total(props.${total.field})`,
      `.when(untracked(|| props.${over.field}.with(Option::is_some)), |g| g.overflow(props.${over.field}.place(|e| e)))`,
      known.length ? `.app_class(Some(SharedString::from(${JSON.stringify(known.join(" "))})))` : "",
      styleChain(parts, [], this.writer),
      ".child(props.children)",
    ].filter(Boolean).join("\n");
  }

  /** agentui's FieldError: its children, else its `errors`' messages (one as its text, several as a
   * list, the same message once, an empty one never: agentui's filter), hidden while it has neither (agentui returns nothing). */
  nativeFieldError(): string {
    this.fields = [];
    const errors = this.addField({ tsName: "errors", rust: "Vec<FieldErrorItem>", doc: "Errors whose messages it shows when it has no children (react-hook-form's)." });
    errors.attrs = ["#[prop(default)]"];
    this.needsChildren = true;
    this.moduleItems.set("FieldErrorItem", "/// An error a FieldError shows (react-hook-form's: its `message`).\n#[derive(Debug, Clone, PartialEq, Default, JsObject)]\npub struct FieldErrorItem {\n/// What it says.\n#[prop(skip_none)]\npub message: Option<SharedString>,\n}");
    const parts: StylePart[] = [];
    for (const t of this.partTokens(this.c)) this.token(t, undefined, parts);
    this.prelude.push(
      `let messages = computed(move || props.${errors.field}.with(|e| { let mut seen: Vec<SharedString> = Vec::new(); for m in e.iter().filter_map(|x| x.message.clone()).filter(|m| !m.is_empty()) { if !seen.contains(&m) { seen.push(m); } } seen }));`,
      "let own = computed(move || !props.children.get().is_empty());",
    );
    return [
      "view()",
      ".role(AccessibilityRole::Alert)",
      styleChain(parts, [], this.writer),
      ".style_when(move || !own.get() && messages.with(Vec::is_empty), |s| s.hidden())",
      `.children_each(props.children, move |child, _| -> AnyElement { if child.is_text() { ${this.t.textRun}.child(child).into_element() } else { child.into_element() } })`,
      ".child(when(move || !own.get() && messages.with(|m| m.len() == 1), move || nsh_core::prelude::text(move || messages.with(|m| m.first().cloned().unwrap_or_default()))))",
      // agentui's `ml-4 flex list-disc flex-col gap-1` list: a bullet before each message.
      ".child(when(move || !own.get() && messages.with(|m| m.len() > 1), move || view().ml_4().flex_col().gap_1().child(dynamic(move || messages.get().into_iter().map(|m| nsh_core::prelude::text(format!(\"• {m}\")).into_element()).collect::<Vec<_>>()))))",
    ].join("\n");
  }

  /** agentui's ToggleGroup on nsh-base's toggle group (its keys, one stop of the keyboard focus):
   * base-ui's group value, a list (`value`/`defaultValue`/`onValueChange`, `multiple`), kept here
   * and given to its items with the group's `variant`, `size`, `spacing` and `orientation` (its
   * React context and data attributes); its classes, `gap` its spacing in steps of 4 points. */
  nativeToggleGroup(): string {
    const toggle = this.t.component?.("@/components/ui/toggle", "Toggle");
    for (const e of toggle?.enums ?? []) if (!this.foreignEnums.some((x) => x.name === e.name)) this.foreignEnums.push(e);
    const keep = this.fields.filter((f) => f.tsName === "orientation");
    this.fields = keep;
    const tv = toggle?.fields.find((f) => f.tsName === "variant")?.enumName ?? "ToggleVariant";
    const ts = toggle?.fields.find((f) => f.tsName === "size")?.enumName ?? "ToggleSize";
    this.uses.add(`super::toggle::${tv}`);
    this.uses.add(`super::toggle::${ts}`);
    const variant = this.addField({ tsName: "variant", rust: `Option<${tv}>`, doc: "Its items' variant (agentui's `variant`), over their own." });
    Object.assign(variant, { enumName: tv, kind: "option" });
    const size = this.addField({ tsName: "size", rust: `Option<${ts}>`, doc: "Its items' size (agentui's `size`), over their own." });
    Object.assign(size, { enumName: ts, kind: "option" });
    const spacing = this.addField({ tsName: "spacing", rust: "f32", doc: "The gap between its items in steps of 4 points (default 2); 0 joins them." });
    spacing.attrs = ["#[prop(default = 2.0)]"];
    spacing.kind = "value";
    const value = this.addField({ tsName: "value", rust: "Option<Vec<SharedString>>", doc: "The pressed items' values (controlled; `defaultValue` without it)." });
    const dflt = this.addField({ tsName: "defaultValue", rust: "Vec<SharedString>", doc: "The pressed items' values at first, uncontrolled." });
    dflt.attrs = ["#[prop(default)]"];
    const multiple = this.addField({ tsName: "multiple", rust: "bool", doc: "Several items pressed at once (base-ui's `multiple`); else pressing one leaves only it." });
    multiple.attrs = ["#[prop(default)]"];
    const disabled = this.addField({ tsName: "disabled", rust: "bool", doc: "Every item is disabled." });
    disabled.attrs = ["#[prop(default)]"];
    this.needsChildren = true;
    if (!this.events.some((e) => e.name === "ValueChange")) this.events.push({ name: "ValueChange", doc: "The pressed items' values changed (`onValueChange`).", args: { name: "value", rust: "Vec<SharedString>" }, react: "onValueChange" });
    const orient = keep[0];
    const oe = orient?.enumName ? this.enumNamed(orient.enumName) : undefined;
    const vert = oe?.variants.find((v) => v.literal === "vertical");
    const isVert = vert ? `props.${orient!.field}.get() == ${oe!.name}::${vert.name}` : "false";
    this.moduleItems.set("ToggleGroupState", `/// What a [\`ToggleGroup\`] gives its items: its value, how an item asks to be pressed, and its look.\n#[derive(Clone, Copy)]\nstruct ToggleGroupState {\nvalue: Memo<Vec<SharedString>>,\nselect: Stored<std::rc::Rc<dyn Fn(SharedString)>>,\nvariant: Prop<Option<${tv}>>,\nsize: Prop<Option<${ts}>>,\nspacing: Prop<f32>,\nvertical: Memo<bool>,\n}`);
    this.prelude.push(
      `let value_own = signal(untracked(|| props.${dflt.field}.get()));`,
      `let value = computed(move || props.${value.field}.get().unwrap_or_else(|| value_own.get()));`,
      `provide_context(ToggleGroupState { value, select: stored(std::rc::Rc::new(move |v: SharedString| { let mut next = value.get_untracked(); if let Some(at) = next.iter().position(|x| *x == v) { next.remove(at); } else if props.${multiple.field}.get_untracked() { next.push(v); } else { next = vec![v]; } value_own.set(next.clone()); cx.emit(ToggleGroupEvent::ValueChange(next)) })), variant: props.${variant.field}, size: props.${size.field}, spacing: props.${spacing.field}, vertical: computed(move || ${isVert}) });`,
      "crate::siblings::provide::<ToggleGroup>();",
    );
    const parts: StylePart[] = [];
    this.dataAttrs = new Map([["data-size", "size"]]);
    for (const t of this.partTokens(this.c)) {
      // `gap-[--spacing(var(--gap))]`, `--gap` its spacing: a binding of its own (below).
      if (/^gap-\[--spacing\(var\(--gap\)\)\]$/.test(t)) continue;
      const dv = t.match(/^data-vertical:(.+)$/);
      if (dv) {
        this.token(dv[1], undefined, parts, isVert);
        continue;
      }
      const ds = t.match(/^data-\[size=([\w-]+)\]:(.+)$/);
      if (ds) {
        const e = this.enumNamed(ts);
        const v = e?.variants.find((x) => x.literal === ds[1]);
        if (v) this.token(ds[2], undefined, parts, `props.${size.field}.get() == Some(${ts}::${v.name})`);
        continue;
      }
      this.token(t, undefined, parts);
    }
    this.dataAttrs = new Map();
    return [
      "nsh_base::toggle_group()",
      `.axis(move || Some(if ${isVert} { nsh_core::geometry::Axis::Vertical } else { nsh_core::geometry::Axis::Horizontal }))`,
      `.disabled(props.${disabled.field})`,
      styleChain(parts, [], this.writer),
      `.style_with(move |s| s.gap(px(props.${spacing.field}.get() * 4.0)))`,
      ".child(props.children)",
    ].join("\n");
  }

  /** agentui's ToggleGroupItem: agentui's Toggle (TogglePrimitive with `toggleVariants`, the toggle
   * module's component) pressed while its group's value holds its `value`, its group's variant and
   * size over its own, and its classes: joined corners and borders by its place among the group's
   * items when the group's spacing is 0 (crate::siblings). */
  nativeToggleGroupItem(): string {
    this.moduleItems.set("ToggleEdges", `#[derive(Clone, Copy)]
      pub(crate) struct ToggleEdges { pub(crate) start: Signal<bool>, pub(crate) end: Signal<bool> }`);
    this.prelude.push("let edges = ToggleEdges { start: signal(false), end: signal(false) };", "provide_context(edges);");
    const toggle = this.t.component?.("@/components/ui/toggle", "Toggle");
    for (const e of toggle?.enums ?? []) if (!this.foreignEnums.some((x) => x.name === e.name)) this.foreignEnums.push(e);
    const tv = toggle?.fields.find((f) => f.tsName === "variant")?.enumName ?? "ToggleVariant";
    const ts = toggle?.fields.find((f) => f.tsName === "size")?.enumName ?? "ToggleSize";
    this.uses.add(`super::toggle::${tv}`);
    this.uses.add(`super::toggle::${ts}`);
    this.fields = [];
    const variant = this.addField({ tsName: "variant", rust: tv, doc: "agentui's `variant` (default `\"default\"`), under its group's." });
    Object.assign(variant, { enumName: tv, kind: "enum", attrs: ["#[prop(default)]"] });
    const size = this.addField({ tsName: "size", rust: ts, doc: "agentui's `size` (default `\"default\"`), under its group's." });
    Object.assign(size, { enumName: ts, kind: "enum", attrs: ["#[prop(default)]"] });
    const value = this.addField({ tsName: "value", rust: "SharedString", doc: "The value it stands for in its group (pressed while the group's value holds it)." });
    const disabled = this.addField({ tsName: "disabled", rust: "bool", doc: "No presses, shown disabled." });
    disabled.attrs = ["#[prop(default)]"];
    const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call it (`aria-label`)." });
    this.needsChildren = true;
    this.prelude.push(
      "let group = use_context::<ToggleGroupState>();",
      "let place = crate::siblings::take::<ToggleGroup>();",
      `let pressed = computed(move || group.is_some_and(|g| { let v = props.${value.field}.get(); g.value.with(|l| l.contains(&v)) }));`,
    );
    const joined = "group.is_some_and(|g| g.spacing.get() == 0.0)";
    const vert = "group.is_some_and(|g| g.vertical.get())";
    const outline = `group.and_then(|g| g.variant.get()).unwrap_or(props.${variant.field}.get()) == ${tv}::Outline`;
    const parts: StylePart[] = [];
    for (const t0 of this.partTokens(this.c)) {
      const sv = splitVariants(t0);
      const last = sv.pop()!;
      const conds: string[] = [];
      for (const v of sv) {
        if (v === "group-data-[spacing=0]/toggle-group" || v === "data-[spacing=0]") conds.push(joined);
        else if (v === "group-data-horizontal/toggle-group") conds.push(`!${vert}`);
        else if (v === "group-data-vertical/toggle-group") conds.push(vert);
        else if (v === "data-[variant=outline]") conds.push(outline);
        else if (v === "first") conds.push("place.first()");
        else if (v === "last") conds.push("place.last()");
        else if (v === "has-data-[icon=inline-start]") conds.push("edges.start.get()");
        else if (v === "has-data-[icon=inline-end]") conds.push("edges.end.get()");
        else conds.push(`\u0001${v}`);
      }
      const states = conds.filter((c) => c.startsWith("\u0001")).map((c) => c.slice(1));
      const plain = conds.filter((c) => !c.startsWith("\u0001"));
      const when = plain.length > 1 ? plain.map((c) => `(${c})`).join(" && ") : plain[0];
      this.token([...states, last].join(":"), undefined, parts, when || undefined);
    }
    const pick = (f: FieldDef, k: string) => `move || group.and_then(|g| g.${k}.get()).unwrap_or(props.${f.field}.get())`;
    return [
      "super::toggle::toggle()",
      `.variant(${pick(variant, "variant")})`,
      `.size(${pick(size, "size")})`,
      ".pressed(move || Some(pressed.get()))",
      `.disabled(props.${disabled.field})`,
      `.accessibility_label(props.${label.field})`,
      `.on_pressed_change(move |_: &bool| { if let Some(g) = group { let f = g.select.with(|f| f.clone()); f(props.${value.field}.get_untracked()) } })`,
      styleChain(parts, [], this.writer),
      ".child(props.children)",
    ].join("\n");
  }

  /** A class string with a phone's own classes: chosen once (the idiom does not change). */
  idiomClass(name: string, doc: string, base: string[], phone: string[]): string {
    if (!phone.length) return this.classConst(name, doc, base.join(" "));
    const b = this.classConst(name, doc, base.join(" "));
    const p = this.classConst(`${name}_PHONE`, `${doc} On a phone.`, [...base, ...phone].join(" "));
    this.uses.add("nsh_core::element::Idiom");
    return `if matches!(idiom(), Idiom::Phone) { ${p} } else { ${b} }`;
  }

  /** A part of the file by the role it plays in a native shape (api.json `parts`). */
  part(role: string): ComponentIR | undefined {
    const name = this.api?.parts?.[role];
    return name ? (this.file.decls.find((d) => d.kind === "component" && d.name === name) as ComponentIR | undefined) : undefined;
  }

  /** Class tokens nsh's class parser applies to a native widget's part (`itemClass`): typed
   * utilities under the states nsh-base's parts have; the rest is dropped and reported. */
  nshClasses(tokens: string[], prefix = "", phone?: string[]): string[] {
    // `first:`/`last:`: nsh's parser places a part among its siblings (a group's cells).
    const states = new Set(["hover", "active", "focus-visible", "focus", "disabled", "dark", "selected", "aria-expanded", "checked", "first", "last", "placeholder",
      // nsh-base's calendar items: their data attributes, and their states read inside (`group-*`).
      "data-range-start", "data-range-end", "data-range-middle", "data-today", "data-outside",
      "group-hover", "group-focus-visible", "group-disabled", "group-selected", "group-data-range-start", "group-data-range-end", "group-data-range-middle"]);
    // A theme size or radius by its token, as the TSX library writes them: nsh's parser reads the
    // theme's variables (the app's sizes, its reader size) only so.
    const themed = (u: string) => {
      const ts = u.match(/^text-(2xs|xs|2sm|sm|md|base|lg|display|readout)$/);
      if (ts) return `text-(length:--text-${ts[1]}) leading-(--leading-${ts[1]})`;
      const r = u.match(/^rounded(-[tblr]{1,2})?-(xs|sm|md|lg|xl|2xl)$/);
      return r ? `rounded${r[1] ?? ""}-(--radius-${r[2]})` : u;
    };
    return tokens.filter((tok) => {
      // On a phone only (`in-data-phone-sheet:`, `max-sm:`): the phone's classes, when asked for.
      const ph = tok.match(/^(in-data-phone-sheet|max-sm|max-md):(.+)$/);
      if (ph && phone) {
        phone.push(...this.nshClasses([ph[2]], prefix));
        return false;
      }
      const sv = splitVariants(tok);
      const u = sv.pop()!.replace(/!$/, "");
      // A display class would show the parts the widget hides (a compact pager's pages): the widget's.
      if (/^(inline-flex|flex|block|inline-block|inline|hidden|grid)$/.test(u)) return false;
      const ok = sv.every((v) => states.has(v)) && (this.t.lowerToken(u).status === "typed" || /^border-[xy]$/.test(u)) && !/^(group|peer)(\/|$)/.test(u);
      if (!ok && this.t.lowerToken(u).status !== "ignored") this.gap("class", "a class nsh-base's part cannot apply", tok);
      return ok;
    }).map((t) => {
      const sv = splitVariants(t);
      const u = themed(sv.pop()!);
      return u.split(" ").map((x) => [prefix, ...sv, x].filter(Boolean).join(":")).join(" ");
    });
  }

  /** A cva call's classes for given variant values (the declaration's defaults for the rest). */
  cvaTokens(decl: VariantsIR, values: Record<string, string>): string[] {
    const out = decl.base.split(/\s+/).filter(Boolean);
    for (const [k, arms] of Object.entries(decl.variants)) {
      const v = values[k] ?? decl.defaults[k];
      if (v !== undefined && arms[v]) out.push(...arms[v].split(/\s+/).filter(Boolean));
    }
    return out;
  }

  /** The body of a component on nsh-base's own widget (api.json `native`). */
  native(): string {
    if (this.api?.native === "toast") return nativeToast(this as unknown as import("./area-shell-toast.ts").ToastEmitter);
    if (this.api?.native === "pagination") return this.nativePagination();
    if (this.api?.native === "select") return this.nativeSelect();
    if (this.api?.native === "scroll") return this.nativeScroll();
    if (this.api?.native === "progress") return this.nativeProgress();
    if (this.api?.native === "slider") return this.nativeSlider();
    if (this.api?.native === "otp") return this.nativeOtp();
    if (this.api?.native === "drawer") return this.nativeDrawer();
    if (this.api?.native === "resizable") return this.nativeResizable();
    if (this.api?.native === "resizable-panel") return this.nativeResizablePanel();
    if (this.api?.native === "native-select") return this.nativeNativeSelect();
    if (this.api?.native === "combobox") return this.nativeCombobox();
    if (this.api?.native === "calendar") return this.nativeCalendar();
    if (this.api?.native?.startsWith("carousel")) return this.nativeCarousel(this.api.native);
    if (this.api?.native?.startsWith("chart")) return this.nativeChart(this.api.native);
    if (this.api?.native === "avatar") return this.nativeAvatar();
    if (this.api?.native === "avatar-fallback") return this.nativeTextRuns();
    if (this.api?.native === "avatar-group") return this.nativeAvatarGroup();
    if (this.api?.native === "toggle-group") return this.nativeToggleGroup();
    if (this.api?.native === "field-error") return this.nativeFieldError();
    if (this.api?.native === "toggle-group-item") return this.nativeToggleGroupItem();
    if (this.api?.native?.startsWith("collapsible")) return this.nativeCollapsible(this.api.native);
    if (this.api?.native === "progress-label" || this.api?.native === "progress-value") return this.nativeProgressText(this.api.native === "progress-label");
    return this.todo(`native shape ${this.api?.native}`, this.c.name);
  }

  /** agentui's Pagination parts on nsh-base's pagination, the TSX library's single component
   * (`page`, `totalPages`, `onChange`): the navigation and its content's look on the widget, each
   * item PaginationLink's (`buttonVariants`: ghost, outline on the current page, `selected:`),
   * drawn by crate::pager; Previous and Next their parts' content (an icon, the `text` shown from `sm`), an ellipsis
   * PaginationEllipsis's icon. The size of a link is its content's: a page is `size="icon"`,
   * Previous and Next `size="default"` with their padding override. */
  nativePagination(): string {
    const add = (tsName: string, rust: string, doc: string, attrs: string[] = []) => {
      const f = this.addField({ tsName, rust, doc });
      f.attrs = attrs;
      return f;
    };
    this.fields = this.fields.filter((f) => f.tsName === "children");
    const page = add("page", "u32", "The current page, from 1 (controlled: set it in `onChange`).");
    const total = add("totalPages", "u32", "How many pages there are.");
    const visible = add("visiblePages", "u32", "The most pages shown at once, the first and the last included (at least 5).", ["#[prop(default = 5)]"]);
    const compact = add("compact", "bool", "Only Previous, the children and Next: the page shown in the children.", ["#[prop(default)]"]);
    const disabled = add("disabled", "bool", "No item takes a press.", ["#[prop(default)]"]);
    const label = add("accessibilityLabel", "Option<SharedString>", "What screen readers call the navigation (agentui's `aria-label`, default `\"pagination\"`).");
    this.needsChildren = true;
    if (!this.events.some((e) => e.name === "Change")) this.events.push({ name: "Change", doc: "A page was picked (`onChange`).", args: { name: "page", rust: "u32" } });
    // The navigation and its content: one row.
    const parts: StylePart[] = [];
    const variants: VariantCall[] = [];
    const rootEl = (c: ComponentIR | undefined) => (c?.returns[0]?.jsx?.k === "el" ? (c.returns[0].jsx as JsxIR & { k: "el" }) : undefined);
    const navEl = rootEl(this.c);
    const navLabel = navEl?.attrs.find((a) => a.name === "aria-label")?.value ?? "pagination";
    for (const el of [navEl, rootEl(this.part("content"))]) this.classes(el?.attrs.find((a) => a.form === "class")?.class, undefined, parts, variants);
    // The item: PaginationLink's cva call, ghost, and outline while it is the current page.
    const link = rootEl(this.part("item"));
    const call = link?.attrs.find((a) => a.form === "class")?.class;
    const cva = call?.k === "cn" ? call.args.find((x) => x.k === "variants") : call?.k === "variants" ? call : undefined;
    const decl = cva?.k === "variants" ? (this.variantsDecls.get(cva.fn) ?? this.t.variants?.(this.file.imports.find((i) => i.names.includes(cva.fn))?.module ?? "", cva.fn)) : undefined;
    let item = "";
    let sizeOf = (_size: string) => [] as string[];
    if (decl && cva?.k === "variants") {
      const m = cva.args.match(/variant:\s*\w+\s*\?\s*"([\w-]+)"\s*:\s*"([\w-]+)"/);
      const [on, off] = m ? [m[1], m[2]] : ["outline", "ghost"];
      const plain = this.cvaTokens({ ...decl, variants: { variant: decl.variants.variant } }, { variant: off });
      const sel = (decl.variants.variant?.[on] ?? "").split(/\s+/).filter(Boolean).filter((t) => !plain.includes(t));
      item = [...this.nshClasses(plain), ...this.nshClasses(sel, "selected")].join(" ");
      sizeOf = (size: string) => (decl.variants.size?.[size] ?? "").split(/\s+/).filter(Boolean);
    } else this.gap("class", "the item's classes (a cva call)", JSON.stringify(call));
    // An item's content: its link's size, then its part's classes and children.
    const content = (role: string, size: string): string => {
      const c = this.part(role);
      const el = rootEl(c);
      const ps: StylePart[] = [];
      const vs: VariantCall[] = [];
      const own = el?.attrs.find((a) => a.form === "class")?.class;
      const sized = el?.tag === this.api?.parts?.item ? [...sizeOf(el.attrs.find((a) => a.name === "size")?.value ?? size), ...classLits(own).map((t) => t.replace(/!$/, ""))] : classLits(own);
      const saved = this.fields;
      // The part's own props are this component's, named by its role (`text` → `previousText`).
      for (const p of c?.props.filter((p) => !p.inherited && p.default && /^".*"$/.test(p.default)) ?? []) {
        const f = add(`${role}${pascal(p.name)}`, "SharedString", `Its ${role} item's \`${p.name}\` (agentui's ${c!.name}'s, default \`${p.default}\`).`, [`#[prop(default = ${p.default}.into())]`]);
        this.fields = [...this.fields.filter((x) => x.tsName !== p.name), { ...f, tsName: p.name }];
      }
      this.svgSize = undefined;
      for (const t of sized) this.token(t, undefined, ps);
      const svg = this.svgSize;
      if (!ps.some((p) => /^(flex_col|flex_row)$/.test(p.lowered.call?.method ?? ""))) this.token("flex-row", undefined, ps);
      for (const t of ["items-center", "justify-center"]) if (!sized.includes(t)) this.token(t, undefined, ps);
      this.svgSize = svg ?? 16;
      // A screen reader's text (`sr-only`) inside an item nsh-base names itself: not shown.
      const kids = (el?.children ?? []).filter((k) => !(k.k === "el" && classLits(k.attrs.find((a) => a.form === "class")?.class).includes("sr-only"))).map((k) => this.element(k, false)).filter((k) => k !== "");
      this.svgSize = undefined;
      const named = this.fields;
      this.fields = [...saved, ...named.filter((f) => !saved.includes(f) && f.tsName.startsWith(role))];
      return `view()${styleChain(ps, vs, this.writer)}${kids.map((k) => `.child(${k})`).join("")}.into_element()`;
    };
    // A page link's size (`size="icon"`: `size-8`) is every item's least (`h-8 min-w-8`): a page is
    // its number alone, Previous and Next their padded content (measured: a view per page cost
    // 1,000 paginations a third of their mount and most of an update, tests/rows.rs).
    const pageSize = sizeOf(this.part("item")?.props.find((p) => p.name === "size")?.default?.replace(/"/g, "") ?? "icon");
    const least = pageSize.flatMap((t) => {
      const m = t.match(/^size-([\d.]+)$/);
      return m ? [`h-${m[1]}`, `min-w-${m[1]}`] : [t];
    });
    item = [item, ...this.nshClasses(least)].filter(Boolean).join(" ");
    const prev = content("previous", "default");
    const next = content("next", "default");
    const ell = content("ellipsis", "icon");
    const aria = (role: string) => rootEl(this.part(role))?.attrs.find((a) => a.name === "aria-label")?.value ?? "";
    // nsh-base's pagination draws its items through a renderItem that renders an item again on each
    // change of its state; agentui's items are drawn by crate::pager instead (nsh-base's places and
    // keyboard, each place's content made once: rules.md, "Native widgets").
    return [
      `crate::pager::pagination(crate::pager::Pager { page: props.${page.field}, total_pages: props.${total.field}, visible_pages: props.${visible.field}, compact: props.${compact.field}, disabled: props.${disabled.field},`,
      `item_class: ${this.classConst("ITEM_CLASS", "Each item's classes (agentui's PaginationLink's `buttonVariants`: ghost, outline on the current page).", item)},`,
      `previous_label: ${JSON.stringify(aria("previous"))}, next_label: ${JSON.stringify(aria("next"))},`,
      `previous: Box::new(move || ${prev}), next: Box::new(move || ${next}), ellipsis: std::rc::Rc::new(move || ${ell}),`,
      `change: std::rc::Rc::new(move |page| cx.emit(${this.c.name}Event::Change(page))) }, props.children)`,
      `.optional_label(move || Some(props.${label.field}.get().unwrap_or_else(|| ${JSON.stringify(navLabel)}.into())))`,
      styleChain(parts, variants, this.writer),
    ].filter(Boolean).join("\n");
  }

  /** The first element under `j` (render elements included) that `test` accepts. */
  findEl(j: JsxIR | null | undefined, test: (e: JsxIR & { k: "el" }) => boolean): (JsxIR & { k: "el" }) | undefined {
    if (!j) return undefined;
    if (j.k === "expr") return this.findEl(j.then, test) ?? this.findEl(j.else, test) ?? this.findEl(j.body, test);
    if (j.k !== "el") return undefined;
    if (test(j)) return j;
    for (const a of j.attrs) {
      const r = a.jsx && this.findEl(a.jsx, test);
      if (r) return r;
    }
    for (const c of j.children) {
      const r = this.findEl(c, test);
      if (r) return r;
    }
    return undefined;
  }

  /** A part's root JSX, and its element of a tag (`Select.List`). */
  partEl(role: string, tag?: string): (JsxIR & { k: "el" }) | undefined {
    const root = this.part(role)?.returns[0]?.jsx;
    return this.findEl(root, (e) => (tag ? e.tag === tag : e.tagKind !== "fragment" && e.tagKind !== "provider" && !/\.(Portal|Positioner)$/.test(e.tag)));
  }

  /** Class tokens merged as `cn` (tailwind-merge) does: a later class setting what an earlier one
   * sets under the same variants replaces it (`rounded-none` after `rounded-lg`). */
  mergeClasses(tokens: string[]): string[] {
    const family = (u: string) => {
      const m = this.t.lowerToken(u).call?.method;
      if (!m) return `raw:${u}`;
      if (/^rounded(_none|_full)?$/.test(m)) return "rounded";
      if (/^rounded_/.test(m)) return m;
      if (/^shadow/.test(m)) return "shadow";
      if (/^border(_\d+)?$/.test(m)) return "border-width";
      if (/^flex_(row|col)$/.test(m)) return "flex-direction";
      if (/^ring$/.test(m)) return "ring";
      return m.replace(/_(\d+(p\d+)?|full|none|auto)$/, "");
    };
    // What a family also sets (tailwind-merge's conflicts): `size-*` the width and height, `p-*` each side.
    const covers: Record<string, string[]> = { rounded: ["rounded_l", "rounded_r", "rounded_t", "rounded_b", "rounded_tl", "rounded_tr", "rounded_bl", "rounded_br"], size: ["w", "h"], p: ["px", "py", "pl", "pr", "pt", "pb"], px: ["pl", "pr"], py: ["pt", "pb"] };
    const out: { key: string; tok: string }[] = [];
    for (const tok of tokens) {
      const sv = splitVariants(tok);
      const u = sv.pop()!.replace(/!$/, "");
      const f = family(u);
      const pre = sv.join(":");
      const key = `${pre}|${f}`;
      for (const k of [key, ...(covers[f] ?? []).map((c) => `${pre}|${c}`)]) {
        const at = out.findIndex((o) => o.key === k);
        if (at >= 0) out.splice(at, 1);
      }
      out.push({ key, tok });
    }
    return out.map((o) => o.tok);
  }

  /** agentui's Combobox parts on nsh-base's combobox, the TSX library's single component (`items`,
   * `value` a list, `multiple`, `query`, `cleanable`, `onChange`): ComboboxInput's look (its
   * InputGroup's, the input InputGroupInput's, the chevron ComboboxTrigger's in an InputGroupButton,
   * the clear button ComboboxClear's) on the widget's row and parts; with `multiple`, the row
   * ComboboxChips' and the chosen values ComboboxChip's (a Remove button each, Backspace in an
   * empty query removing the last); the popup ComboboxContent's, the list ComboboxList's, a row
   * ComboboxItem's with its `indicator` (the tick, or the checkbox before it), a section's header
   * ComboboxLabel's, what shows while no item does ComboboxEmpty's. */
  nativeCombobox(): string {
    const add = (tsName: string, rust: string, doc: string, attrs: string[] = [], rename?: string) => {
      const f = this.addField({ tsName, rust, doc, rename });
      f.attrs = [...attrs, ...f.attrs];
      return f;
    };
    this.fields = [];
    const ev = this.c.name;
    const items = add("items", "Vec<nsh_base::SelectItem>", "Its items (value, title, disabled, group).", ["#[prop(default)]"]);
    const multiple = add("multiple", "bool", "Several values: a choice toggles its item and the list stays open; the chosen ones show as chips (agentui's ComboboxChips).", ["#[prop(default)]"]);
    const value = add("value", "Option<Vec<SharedString>>", "The chosen items' values (controlled; `defaultValue` without it).");
    const dflt = add("defaultValue", "Vec<SharedString>", "The chosen items' values at first, uncontrolled.", ["#[prop(default)]"]);
    const query = add("query", "Option<SharedString>", "What is typed in the input (controlled; set it in `onQueryChange`).");
    const dquery = add("defaultQuery", "Option<SharedString>", "The query each opening starts with, uncontrolled.");
    const open = add("open", "Option<bool>", "Open (controlled; `defaultOpen` without it).");
    const dopen = add("defaultOpen", "bool", "Open at first, uncontrolled.", ["#[prop(default)]"]);
    const placeholder = add("placeholder", "Option<SharedString>", "What the input shows while it is empty.");
    const cleanable = add("cleanable", "bool", "A button clearing the value while one is chosen (agentui's ComboboxInput `showClear`), in the chevron's place.", ["#[prop(default)]"]);
    const disabled = add("disabled", "bool", "No editing, no presses, shown disabled.", ["#[prop(default)]"]);
    const invalid = add("invalid", "bool", "The app's checks reject it (agentui's `aria-invalid`).", ["#[prop(default)]"]);
    const empty = add("empty", "Option<SharedString>", "What the list shows while no item does (agentui's ComboboxEmpty's text); nothing without it.");
    const label = add("accessibilityLabel", "Option<SharedString>", "What screen readers call it (else the text of the Label naming it).");
    const id = add("id", "Option<SharedString>", "Its id, which a Label's `htmlFor` names (HTML's `id`).");
    const inputTid = add("inputTestID", "Option<SharedString>", "The test id of its input.", [], "inputTestID");
    // ComboboxItem's `indicator`: the tick after a chosen row, or a checkbox before each.
    const indProp = this.part("item")?.props.find((p) => p.name === "indicator");
    const indEnum = indProp ? this.enumFor(indProp) : undefined;
    if (indEnum && indProp) this.fields.push({ tsName: "indicator", field: "indicator", rust: `Prop<${indEnum.name}>`, inner: indEnum.name, doc: `agentui's ComboboxItem's \`indicator\` (default \`${indProp.default}\`).`, attrs: ["#[prop(default)]"], kind: "enum", enumName: indEnum.name });
    for (const [n, doc, args] of [
      ["Change", "The chosen values changed (a choice, the clear button, a chip's Remove, Backspace).", { name: "value", rust: "Vec<SharedString>" }],
      ["QueryChange", "The user typed in the input: the query.", { name: "query", rust: "SharedString" }],
      ["OpenChange", "The list opened or closed.", { name: "open", rust: "bool" }],
    ] as const) {
      if (!this.events.some((e) => e.name === n)) this.events.push({ name: n, doc, args });
    }
    const lits = (e: (JsxIR & { k: "el" }) | undefined) => classLits(e?.attrs.find((a) => a.form === "class")?.class);
    const rootOf = (c: ComponentIR | undefined) => {
      const r = c?.returns[0]?.jsx;
      return r && r.k === "el" ? r : undefined;
    };
    const ig = "@/components/ui/input-group";
    const decl = (m: string, n: string) => this.t.decl?.(m, n);
    // The field: ComboboxInput renders an InputGroup (its classes and the input's className), the
    // input an InputGroupInput (Input's classes under InputGroupInput's), the add-on at its end.
    const inputPart = this.part("input");
    const groupEl = this.findEl(inputPart?.returns[0]?.jsx, (e) => e.tag === "InputGroup");
    const groupLits = lits(rootOf(decl(ig, "InputGroup")));
    const ownGroup = (() => {
      const c = groupEl?.attrs.find((a) => a.form === "class")?.class;
      // Its literal classes; those under `inPopup` are the popup's search row (not this shape).
      return c?.k === "cn" ? c.args.filter((a) => a.k === "lit").flatMap((a) => (a as { v: string }).v.split(/\s+/).filter(Boolean)) : classLits(c);
    })();
    const inputLits = lits(rootOf(decl("@/components/ui/input", "Input")));
    const igInputLits = lits(rootOf(decl(ig, "InputGroupInput")));
    // The add-on at the end (`inline-end`): its padding, less its button's pull (`has-[>button]:mr-`).
    const addon = this.t.variants?.(ig, "inputGroupAddonVariants");
    const addonEnd = addon ? this.cvaTokens(addon, { align: "inline-end" }) : [];
    const rem = (v: string) => (v.endsWith("rem") ? Number(v.slice(0, -3)) * 16 : Number(v.replace(/px$/, "")));
    const endPad = Number(addonEnd.map((t) => t.match(/^pr-([\d.]+)$/)?.[1]).find(Boolean) ?? 0) * 4 + Number(addonEnd.map((t) => t.match(/^has-\[>button\]:mr-\[(-?[\d.]+(?:rem|px))\]$/)?.[1]).filter(Boolean).map((v) => rem(v!))[0] ?? 0);
    // The field's own look: the group's classes, its `has-` tests read as the input's state.
    const parts: StylePart[] = [];
    const multi = `props.${multiple.field}.get()`;
    const single = `!${multi}`;
    if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, parts);
    const inputExtra: string[] = [];
    for (const t of [...groupLits, ...ownGroup]) {
      const sv = splitVariants(t);
      const u = sv[sv.length - 1];
      if (/^(group\/|relative$|transition-|outline-none$)/.test(u) || sv.some((v) => /^in-data-/.test(v))) continue;
      const hasInput = t.match(/^has-\[>\[data-align=inline-end\]\]:\[&>input\]:(.+)$/);
      if (hasInput) {
        inputExtra.push(hasInput[1]);
        continue;
      }
      if (/^has-\[>(\[data-align=(block|inline-start)|textarea)/.test(t) || /contenteditable/.test(t)) continue;
      const rest = t
        .replace(/has-\[\[data-slot=input-group-control\]:focus-visible\]:/, "focus-within:")
        .replace(/has-\[\[data-slot=input-group-control\]:disabled\]:/, "@disabled:")
        .replace(/has-\[\[data-slot\]\[aria-invalid=true\]\]:/, "@invalid:");
      const conds: string[] = [single];
      let tok = rest;
      if (tok.includes("@disabled:")) {
        conds.push(`props.${disabled.field}.get()`);
        tok = tok.replace("@disabled:", "");
      }
      if (tok.includes("@invalid:")) {
        conds.push(`props.${invalid.field}.get()`);
        tok = tok.replace("@invalid:", "");
      }
      this.token(tok, undefined, parts, conds.join(" && "));
    }
    // The add-on's padding at the field's end (nsh-base's buttons are the row's own children).
    if (endPad) parts.push({ lowered: { token: "(the end add-on's padding)", status: "typed", refine: [], conds: [], call: { method: "pr", args: [{ k: "const", rust: `px(${endPad.toFixed(1)})` }] } }, when: single });
    // With `multiple`, the field is ComboboxChips: the chips, then the input.
    const chipsLits = lits(this.partEl("chips"));
    for (const t of chipsLits) {
      if (/^(bg-clip-padding|transition-colors)$/.test(t)) continue;
      const conds = [multi];
      let tok = t;
      if (/^(dark:)?has-aria-invalid:/.test(tok)) {
        conds.push(`props.${invalid.field}.get()`);
        tok = tok.replace("has-aria-invalid:", "");
      }
      const chipPad = tok.match(/^has-data-\[slot=combobox-chip\]:(.+)$/);
      if (chipPad) {
        conds.push("value.with(|v| !v.is_empty())");
        tok = chipPad[1];
      }
      this.token(tok, undefined, parts, conds.join(" && "));
    }
    // The input's classes: Input's under InputGroupInput's (`cn`), its padding beside the end add-on;
    // as ComboboxChipsInput, its own. `md:` is the desktops' (a phone keeps the base).
    const inputCls = (desktop: boolean, chips: boolean) => {
      const toks = chips ? lits(this.partEl("chipsInput")) : [...inputLits.filter((t) => !/^(file:|w-full$)/.test(t)), ...igInputLits, ...inputExtra];
      const idiomed = toks.flatMap((t) => {
        const m = t.match(/^(md|sm):(.+)$/);
        return m ? (desktop ? [m[2]] : []) : [t];
      });
      const states = idiomed.map((t) => t.replace(/^aria-invalid:/, "@invalid:")).filter((t) => !t.includes("@invalid:") && !/^dark:aria-invalid:/.test(t));
      return this.nshClasses(this.mergeClasses(states).filter((t) => !/^(outline-none|transition-colors|outline-hidden|(disabled:)?cursor-.*|(disabled:)?pointer-events-none)$/.test(t)));
    };
    const inputDesk = inputCls(true, false);
    const inputPhone = inputCls(false, false);
    this.uses.add("nsh_core::element::Idiom");
    const inputC = this.classConst("INPUT_CLASS", "The input's classes (agentui's InputGroupInput's).", inputDesk.join(" "));
    const inputCP = inputPhone.join(" ") !== inputDesk.join(" ") ? this.classConst("INPUT_CLASS_PHONE", "The input's classes on a phone.", inputPhone.join(" ")) : inputC;
    const chipsInputC = this.classConst("CHIPS_INPUT_CLASS", "The input's classes among chips (agentui's ComboboxChipsInput's).", ["text-(length:--text-sm) leading-(--leading-sm) placeholder:text-muted-foreground", ...inputCls(true, true)].join(" "));
    // The add-on's buttons: InputGroupButton (`size="icon-xs"`, ghost) over Button's.
    const bv = this.t.variants?.("@/components/ui/button", "buttonVariants");
    const igb = this.t.variants?.(ig, "inputGroupButtonVariants");
    // `rounded-[calc(var(--radius)-3px)]`: evaluated against the theme (nsh's parser reads no calc).
    const evalCalc = (t: string) => {
      const sv = splitVariants(t);
      const u = sv.pop()!;
      if (!/calc\(var\(--/.test(u)) return t;
      const px = this.t.lowerToken(u).call?.args[0];
      const n = px?.k === "const" ? px.rust.match(/^px\(([\d.]+)\)$/)?.[1] : undefined;
      return n ? [...sv, u.replace(/\[calc\(.*\)\]$/, `[${Number(n)}px]`)].join(":") : t;
    };
    const btnTokens = (extra: string[]) =>
      this.nshClasses(this.mergeClasses([...(bv ? this.cvaTokens(bv, { variant: "ghost", size: "icon-xs" }) : []), ...(igb ? this.cvaTokens(igb, { size: "icon-xs" }) : []), ...extra].filter((t) => !/^(has-\[|aria-|dark:aria-|active:not-|\[&|in-data-|group\/|bg-clip-padding|whitespace-nowrap|transition-|outline-none|select-none|focus-visible:)/.test(t)).map((t) => evalCalc(t.replace(/^data-pressed:/, "active:"))))).join(" ");
    const trigPart = this.part("trigger");
    const trigUse = this.findEl(inputPart?.returns[0]?.jsx, (e) => e.tag === "InputGroupButton");
    const trigExtra = lits(trigUse).filter((t) => !/^group-has-/.test(t));
    const clearPart = this.part("clear");
    const clearUse = rootOf(clearPart);
    const trigC = this.classConst("TRIGGER_CLASS", "The chevron's button (agentui's ComboboxTrigger in an InputGroupButton).", btnTokens([...lits(rootOf(trigPart)), ...trigExtra]));
    const clearC = this.classConst("CLEAR_CLASS", "The clear button (agentui's ComboboxClear, an InputGroupButton).", btnTokens(lits(clearUse)));
    const clearLabel = clearUse?.attrs.find((a) => a.name === "aria-label")?.value ?? "Clear";
    // An icon of the parts, its size and tone (its own classes, else its holder's).
    const glyphOf = (el: (JsxIR & { k: "el" }) | undefined, side: number, tone?: string) => {
      if (!el) return "";
      this.svgSize = side;
      this.inks.push(tone ? { tone } : undefined);
      const out = this.element(el, false);
      this.inks.pop();
      this.svgSize = undefined;
      return out;
    };
    this.uses.add("super::icon::IconTone");
    const chevron = glyphOf(this.findEl(trigPart?.returns[0]?.jsx, (e) => !!this.t.element(e.module, e.tag)?.iconAttr), 16);
    const svgOf = (cls: string[]) => Number([...cls].reverse().map((t) => t.match(/^\[&_svg:not\(\[class\*='size-'\]\)\]:size-([\d.]+)$/)?.[1]).find(Boolean) ?? 4) * 4;
    const clearIcon = glyphOf(this.findEl(clearUse, (e) => !!this.t.element(e.module, e.tag)?.iconAttr), svgOf(bv ? this.cvaTokens(bv, { variant: "ghost", size: "icon-xs" }) : []));
    // The popup, the list, a row, a section's header: class strings for nsh-base's parts.
    const popup = this.findEl(this.part("content")?.returns[0]?.jsx, (e) => /\.Popup$/.test(e.tag));
    const popupCls = this.nshClasses(lits(popup).filter((t) => !/^(group\/|origin-|max-h-|max-w-|min-w-|w-\(|data-\[|data-(open|closed)|motion-|isolate|relative|z-)/.test(t))).join(" ");
    const listCls = this.nshClasses(
      lits(this.partEl("list")).flatMap((t) => {
        // `max-h-[min(calc(--spacing(72)---spacing(9)),..)]`: the first term, in points (nsh-base keeps it in the room).
        const mh = t.match(/^max-h-\[min\(calc\(--spacing\((\d+)\)---spacing\((\d+)\)\)/);
        if (mh) return [`max-h-[${(Number(mh[1]) - Number(mh[2])) * 4}px]`];
        return /^(no-scrollbar|scroll-py-|overflow-|overscroll-|data-empty:)/.test(t) ? [] : [t];
      }),
    ).join(" ");
    const itemEl = this.partEl("item");
    const itemTok = (checkbox: boolean) =>
      this.nshClasses(
        this.mergeClasses(
          lits(itemEl).flatMap((t) => {
            const ind = t.match(/^data-\[indicator=(\w+)\]:(.+)$/);
            if (ind) return (ind[1] === "checkbox") === checkbox ? [ind[2]] : [];
            if (/^group\//.test(t)) return [];
            return [t.replace(/^data-highlighted:/, "focus:").replace(/^data-disabled:/, "disabled:")];
          }),
        ).filter((t) => !/^(relative|w-full|cursor-|outline-|select-|\[&)/.test(t)),
      ).concat("group");
    const itemPhone: string[] = [];
    const itemCheck = this.idiomClass("ITEM_CLASS", "Each row's classes (agentui's ComboboxItem's).", itemTok(false), itemPhone);
    const itemBox = this.idiomClass("ITEM_CLASS_CHECKBOX", "Each row's classes with a checkbox before it.", itemTok(true), []);
    const groupCls = this.nshClasses(lits(this.partEl("label"))).join(" ");
    // A row: its checkbox (`indicator="checkbox"`), its title, and the tick while chosen (`"check"`).
    const boxEl = this.findEl(itemEl, (e) => e.attrs.some((a) => a.name === "data-slot" && a.value === "combobox-item-checkbox"));
    const sel = "value.with(|v| v.contains(&v0))";
    const boxParts: StylePart[] = [];
    for (const t of lits(boxEl)) {
      if (/^(flex|transition-colors)$/.test(t)) continue;
      const g = t.match(/^((?:dark:)?)group-aria-selected\/combobox-item:(.+)$/);
      if (g) this.token(`${g[1]}${g[2]}`, undefined, boxParts, sel);
      else this.token(t, undefined, boxParts);
    }
    const boxTick = this.findEl(boxEl, (e) => !!this.t.element(e.module, e.tag)?.iconAttr);
    const boxTickName = this.t.iconName?.(boxTick?.attrs.find((a) => a.name === "icon")?.value ?? "");
    const boxTickSide = Number(lits(boxTick).map((t) => t.replace(/!$/, "").match(/^size-([\d.]+)$/)?.[1]).find(Boolean) ?? 4) * 4;
    const boxStroke = boxTick?.attrs.find((a) => a.name === "strokeWidth")?.value?.replace(/"/g, "");
    this.uses.add(boxStroke ? "super::icon::glyph_stroked" : "super::icon::glyph");
    const box = boxEl && boxTickName ? `view().flex_row()${styleChain(boxParts, [], this.writer)}.child(when(move || value.with(|v| v.contains(&v1)), move || ${boxStroke ? "glyph_stroked" : "glyph"}(move || ${boxTickName}, Some(IconTone::PrimaryForeground)${boxStroke ? `, ${JSON.stringify(boxStroke)}` : ""}).size(px(${boxTickSide.toFixed(1)}))))` : "";
    const ind = this.findEl(itemEl, (e) => /\.ItemIndicator$/.test(e.tag));
    const indSpan = ind?.attrs.find((a) => a.form === "render")?.jsx;
    const ip: StylePart[] = [];
    const indLits = classLits(indSpan?.k === "el" ? indSpan.attrs.find((a) => a.form === "class")?.class : undefined);
    for (const t of indLits.filter((t) => !/^(pointer-events-|flex$|text-)/.test(t))) this.token(t, undefined, ip);
    const indTone = indLits.map((t) => t.match(/^text-([\w-]+)$/)?.[1]).find(Boolean);
    const tick = glyphOf(this.findEl(ind, (e) => !!this.t.element(e.module, e.tag)?.iconAttr), 16, indTone ? this.t.icon?.toneOf?.(indTone) : undefined);
    const ck = indEnum?.variants.find((v) => v.literal === "check")?.name;
    const cb = indEnum?.variants.find((v) => v.literal === "checkbox")?.name;
    const row = [
      "view().flex_row().items_center().gap_2().flex_1().min_w_0()",
      box && cb ? `.child(when(move || props.indicator.get() == ${indEnum!.name}::${cb}, { let v0 = v0.clone(); move || { let v0 = v0.clone(); let v1 = v0.clone(); ${box} } }))` : "",
      ".child(nsh_core::prelude::text(e.title.clone()).min_w_0().flex_1())",
      tick && ck ? `.child(when({ let v0 = v0.clone(); move || props.indicator.get() == ${indEnum!.name}::${ck} && ${sel} }, move || view()${styleChain(ip, [], this.writer)}.items_center().justify_center().child(${tick})))` : "",
    ].join("");
    // What shows while no item does: ComboboxEmpty's classes around its text.
    const ep: StylePart[] = [];
    for (const t of lits(this.partEl("empty")).filter((t) => !/^(hidden|group-data-)/.test(t))) this.token(t, undefined, ep);
    // A chip: ComboboxChip's classes, its title, and its Remove (a ghost `icon-xs` Button).
    const chipEl = this.partEl("chip");
    const cp: StylePart[] = [];
    for (const t of lits(chipEl)) {
      if (/^(w-fit|whitespace-nowrap|has-disabled:(pointer-events-none|cursor-))/.test(t)) continue;
      const hr = t.match(/^has-data-\[slot=combobox-chip-remove\]:(.+)$/);
      if (hr) this.token(hr[1], undefined, cp);
      else if (/^has-disabled:/.test(t)) this.token(t.replace(/^has-disabled:/, ""), undefined, cp, `props.${disabled.field}.get()`);
      else this.token(t, undefined, cp);
    }
    const rm = this.findEl(chipEl, (e) => /\.ChipRemove$/.test(e.tag));
    const rmLabel = rm?.attrs.find((a) => a.name === "aria-label")?.value ?? "Remove";
    const rp: StylePart[] = [];
    for (const t of lits(rm)) this.token(t, undefined, rp);
    const btn = this.t.component?.("@/components/ui/button", "Button");
    const rmIcon = glyphOf(this.findEl(rm, (e) => !!this.t.element(e.module, e.tag)?.iconAttr), svgOf(bv ? this.cvaTokens(bv, { variant: "ghost", size: "icon-xs" }) : []));
    const btnVariant = btn?.enums.find((e) => e.name.endsWith("Variant"));
    const btnSize = btn?.enums.find((e) => e.name.endsWith("Size"));
    if (btn) for (const e of [btnVariant, btnSize]) if (e) this.uses.add(`${btn.path}::${e.name}`);
    const chip = btn && btnVariant && btnSize
      ? `view().flex_row()${styleChain(cp, [], this.writer)}.child(nsh_core::prelude::text(move || { let v = v.get(); props.${items.field}.with(|items| items.iter().find(|i| i.value == v).map(|i| i.title.clone())).unwrap_or(v) }).number_of_lines(1)).child(${btn.path}::${btn.ctor}().variant(${btnVariant.name}::${btnVariant.variants.find((x) => x.literal === "ghost")!.name}).size(${btnSize.name}::${btnSize.variants.find((x) => x.literal === "icon-xs")!.name}).accessibility_label(${JSON.stringify(rmLabel)}).disabled(props.${disabled.field})${styleChain(rp, [], this.writer)}.on_press(move || { let gone = v.get_untracked(); set_value(value.with_untracked(|now| now.iter().filter(|x| **x != gone).cloned().collect())) }).child(${rmIcon}))`
      : "";
    const off = Number(this.part("content")?.props.find((p) => p.name === "sideOffset")?.default ?? 0);
    this.uses.add("nsh_core::keymap::When");
    this.prelude.push(
      "let open_own = crate::popup::control_open(props.open, props.default_open);",
      `let value_own = signal(untracked(|| props.${dflt.field}.get()));`,
      `let value = computed(move || props.${value.field}.get().unwrap_or_else(|| value_own.get()));`,
      `let set_value = move |next: Vec<SharedString>| { value_own.set(next.clone()); cx.emit(${ev}Event::Change(next)) };`,
      "let row = element_ref();",
      "let prefix = element_ref();",
      `let labelled = crate::label::control(move || props.${id.field}.get(), move || props.${disabled.field}.get(), move || row.focus_past(prefix, true));`,
      // What is typed: the app's query, else the widget's (reported), empty again as it opens or closes.
      "let typed = signal(SharedString::default());",
      // With `multiple`, Backspace in an empty query removes the last chosen value (base-ui's chips).
      `if untracked(|| props.${multiple.field}.get()) { let within = signal(false); row.on_focus_in(move || within.set(true)); row.on_focus_out(move || within.set(false)); effect(move || { let q = props.${query.field}.get().unwrap_or_else(|| typed.get()); if !within.get() || !q.is_empty() || props.${disabled.field}.get() || value.with(Vec::is_empty) { return; } on_key_with("backspace", KeyOptions { when: When::Always, repeat: false, ..Default::default() }, move |_| { let mut next = value.get_untracked(); next.pop(); set_value(next); }); }); }`,
    );
    return [
      "nsh_base::combobox()",
      ".element_ref(&row)",
      `.items(props.${items.field})`,
      `.multiple(props.${multiple.field})`,
      `.value(move || Some(value.get()))`,
      `.query(props.${query.field})`,
      `.default_query(props.${dquery.field})`,
      `.open(props.${open.field})`,
      `.default_open(props.${dopen.field})`,
      `.placeholder(props.${placeholder.field})`,
      `.cleanable(move || props.${cleanable.field}.get() && !props.${multiple.field}.get())`,
      `.disabled(props.${disabled.field})`,
      `.accessibility_label(move || props.${label.field}.get().or_else(|| labelled.get()))`,
      `.input_test_id(props.${inputTid.field})`,
      `.offset(px(${off.toFixed(1)}))`,
      popupCls ? `.popup_class(Some(SharedString::from(${this.classConst("POPUP_CLASS", "The popup's classes (agentui's ComboboxContent's).", popupCls)})))` : "",
      listCls ? `.list_class(Some(SharedString::from(${JSON.stringify(listCls)})))` : "",
      indEnum && cb ? `.item_class(move || Some(SharedString::from(if props.indicator.get() == ${indEnum.name}::${cb} { ${itemBox} } else { ${itemCheck} })))` : `.item_class(Some(SharedString::from(${itemCheck})))`,
      groupCls ? `.group_class(Some(SharedString::from(${JSON.stringify(groupCls)})))` : "",
      `.input_class(move || Some(SharedString::from(if props.${multiple.field}.get() { ${chipsInputC} } else if matches!(idiom(), Idiom::Phone) { ${inputCP} } else { ${inputC} })))`,
      `.clear_button_class(Some(SharedString::from(${clearC})))`,
      clearIcon ? `.clear_button(${clearIcon})` : "",
      `.clear_button_accessibility_label(Some(SharedString::from(${JSON.stringify(clearLabel)})))`,
      // The chevron (nsh-base hides it from screen readers: the input says whether the list is
      // open, so agentui's "Show options" is not taken); hidden while the clear button shows (`group-has-data-[slot=combobox-clear]`), and with chips.
      chevron ? `.trigger_button(view().app_class(Some(SharedString::from(${trigC}))).style_with(move |s| if props.${multiple.field}.get() || (props.${cleanable.field}.get() && value.with(|v| !v.is_empty())) { s.hidden() } else { s }).child(${chevron}))` : "",
      chip ? `.when(untracked(|| props.${multiple.field}.get()), |c| c.prefix(view().element_ref(&prefix).flex_row().flex_wrap().items_center().gap_1().child(each(move || value.get(), |v| v.clone(), move |v, _| ${chip}))))` : "",
      `.when(untracked(|| props.${empty.field}.with(Option::is_some)), |c| c.empty(nsh_core::prelude::text(move || props.${empty.field}.get().unwrap_or_default())${styleChain(ep, [], this.writer)}))`,
      `.render_item(move |e: &nsh_base::SelectEntry| { let v0 = e.value.clone(); ${row} })`,
      `.on_change(move |v: &Vec<SharedString>| set_value(v.clone()))`,
      `.on_query_change(move |q: &SharedString| { typed.set(q.clone()); cx.emit(${ev}Event::QueryChange(q.clone())) })`,
      `.on_open_change(move |e: &nsh_base::ComboboxEvent| { if let nsh_base::ComboboxEvent::OpenChange(open, _) = e { open_own.set(*open); typed.set(SharedString::default()); cx.emit(${ev}Event::OpenChange(*open)) } })`,
      styleChain(parts, [], this.writer),
    ].filter(Boolean).join("\n");
  }

  /** agentui's Calendar (react-day-picker's DayPicker with its `classNames`) on nsh-base's
   * calendar, the TSX library's shape (`value`, `range`, `numberOfMonths`, `onChange`,
   * `onChangeStart`): each `classNames` key goes to the hook that draws that part (rules.md,
   * "Calendar"): the root's own; `months` the body, `month` a month, `nav` and `month_caption` the
   * header, `weekdays` and `week` a row; `day` and its modifiers (`range_*`, `today`, `outside`,
   * `disabled`) each item's classes under the data attributes nsh-base sets; the day button
   * (CalendarDayButton's Button), Previous and Next (`button_*`), the caption (`caption_label`)
   * and a weekday (`weekday`) the content `renderItem` draws, their states the item's
   * (`group-*`). Weekday names and captions are formatted in Rust (crate::dates). */
  nativeCalendar(): string {
    const add = (tsName: string, rust: string, doc: string, attrs: string[] = []) => {
      const f = this.addField({ tsName, rust, doc });
      f.attrs = attrs;
      return f;
    };
    this.fields = [];
    const value = add("value", "nsh_base::CalendarValue", "The value (controlled: set it in `onChange`): one date, or with `range` a start and an end.", ["#[prop(default)]"]);
    const dflt = add("defaultValue", "nsh_base::Date", "The value at first, uncontrolled.", ["#[prop(default)]"]);
    const range = add("range", "bool", "Pick a range (react-day-picker's `mode=\"range\"`): the first press starts it, the second ends it.", ["#[prop(default)]"]);
    const months = add("numberOfMonths", "u32", "How many months show side by side.", ["#[prop(default = 1)]"]);
    const first = add("firstDayOfWeek", "u32", "The day the weeks start on, `0` Sunday (react-day-picker's `weekStartsOn`).", ["#[prop(default)]"]);
    add("showOutsideDays", "bool", "Show adjacent months' days in the first and last weeks.", ["#[prop(default = true)]"]);
    add("showWeekNumber", "bool", "Show the local week number before each week.", ["#[prop(default)]"]);
    add("captionLayout", "Option<SharedString>", "Use dropdown, dropdown-months or dropdown-years to mark the corresponding pickers.");
    this.uses.add("super::button::ButtonVariant");
    this.uses.add("super::icon::IconTone");
    this.uses.add("crate::dates::CalendarPart");
    add("buttonVariant", "ButtonVariant", "Previous and Next button variant.", ["#[prop(default = ButtonVariant::Ghost)]"]);
    add("formatItem", "Option<crate::dates::CalendarText>", "Format captions, picker options, weekdays, weeks and days. Return None for the localized default.");
    add("labelItem", "Option<crate::dates::CalendarText>", "Override content labels. The native button keeps its own name.");
    add("renderPart", "Option<crate::dates::CalendarContent>", "Override any item's content, including navigation icons. None keeps the formatted default or renderDay.");
    add("renderDay", "Option<Renderer<nsh_base::CalendarEntry>>", "Custom day content inside the native date button.");
    this.uses.add("nsh_core::element::Renderer");
    const matcher = add("disabledMatcher", "Option<nsh_base::Matcher>", "The dates that cannot be picked (react-day-picker's `disabled`).");
    const prev = add("previousAccessibilityLabel", "Option<SharedString>", "What screen readers call Previous (react-day-picker's \"Go to the Previous Month\").");
    const next = add("nextAccessibilityLabel", "Option<SharedString>", "What screen readers call Next (react-day-picker's \"Go to the Next Month\").");
    for (const [n, doc] of [
      ["Change", "The user picked a complete value: a day, or a range's end (react-day-picker's `onSelect`)."],
      ["ChangeStart", "The user started a range (`[start, null]`)."],
    ] as const) {
      if (!this.events.some((e) => e.name === n)) this.events.push({ name: n, doc, args: { name: "value", rust: "nsh_base::Date" } });
    }
    const root = this.c.returns[0]?.jsx;
    const picker = root && root.k === "el" ? root : undefined;
    const map = picker?.attrs.find((a) => a.classes)?.classes ?? {};
    const lits = (c: ClassIR | undefined) => classLits(c);
    // The day picker's CSS variables, from the root's classes (`[--cell-size:--spacing(7)]`).
    const rootLits = lits(picker?.attrs.find((a) => a.form === "class")?.class);
    const cellSize = rootLits.map((t) => t.match(/^\[--cell-size:--spacing\(([\d.]+)\)\]$/)?.[1]).find(Boolean) ?? "7";
    const cellRadius = rootLits.map((t) => t.match(/^\[--cell-radius:var\(--radius-(\w+)\)\]$/)?.[1]).find(Boolean) ?? "md";
    const vars = (t: string) => t.replace(/\(--cell-size\)/g, cellSize).replace(/\(--cell-radius\)/g, cellRadius);
    // A key's classes: its literals, the arms its conditions take with agentui's defaults
    // (`captionLayout="label"`, no week numbers), a cva call's at its defaults (`buttonVariant`).
    const conds: Record<string, boolean> = { 'captionLayout === "label"': true, "props.showWeekNumber": false };
    const tokensOf = (c: ClassIR | undefined, variant?: string): string[] => {
      if (!c) return [];
      if (c.k === "lit") return c.v.split(/\s+/).filter(Boolean).map(vars);
      if (c.k === "cn") return c.args.flatMap(arg => tokensOf(arg, variant));
      if (c.k === "cond") return conds[c.test] === undefined ? [] : tokensOf(conds[c.test] ? c.then : c.else, variant);
      if (c.k === "variants") {
        const decl = this.variantsDecls.get(c.fn) ?? this.t.variants?.(this.file.imports.find((i) => i.names.includes(c.fn))?.module ?? "", c.fn);
        const v = variant ?? this.c.props.find((p) => p.name === "buttonVariant")?.default?.replace(/"/g, "");
        return decl ? this.cvaTokens(decl, v ? { variant: v } : {}).map(vars) : [];
      }
      return [];
    };
    const key = (k: string) => tokensOf(map[k]);
    const cls = (tokens: string[]) => this.nshClasses(this.mergeClasses(tokens)).join(" ");
    // An item's own state as its content reads it (`group-*`, the item being the group).
    const asGroup = (t: string) => {
      const sv = splitVariants(t);
      const u = sv.pop()!;
      const out: string[] = [];
      for (const v of sv) {
        const m: Record<string, string> = { hover: "group-hover", "focus-visible": "group-focus-visible", disabled: "group-disabled", "aria-disabled": "group-disabled", "data-[selected-single=true]": "group-selected", "group-data-[focused=true]/day": "group-focus-visible" };
        const r = v.match(/^data-\[(range-(?:start|end|middle))=true\]$/);
        if (r) out.push(`group-data-${r[1]}`);
        else if (m[v]) out.push(m[v]);
        else if (v === "dark") out.push(v);
        else return undefined;
      }
      return [...out, u].join(":");
    };
    const contentCls = (tokens: string[], keep: RegExp) => {
      const out: string[] = [];
      for (const t of tokens) {
        const u = splitVariants(t).pop()!;
        if (!keep.test(u) && splitVariants(t).length === 1) continue;
        const g = asGroup(t);
        if (!g || /^(relative|isolate|z-|select-|outline-|transition-|whitespace-|bg-clip-|\[&|after:|has-|in-data-|group\/|flex-col$|gap-1$|border-0$|border$|border-transparent$|shrink-0$|inline-flex$|flex$)/.test(u)) continue;
        if (/^active:/.test(t)) continue;
        out.push(g.replace(/ring-\[3px\]$/, "ring-3"));
      }
      return this.nshClasses(this.mergeClasses(out));
    };
    // The day's button: CalendarDayButton's Button (`variant="ghost" size="icon"`) and its classes.
    const dayButton = this.file.decls.find((d): d is ComponentIR => d.kind === "component" && d.name === "CalendarDayButton");
    const dbEl = dayButton?.returns[0]?.jsx?.k === "el" ? (dayButton.returns[0].jsx as JsxIR & { k: "el" }) : undefined;
    const bv = this.t.variants?.("@/components/ui/button", "buttonVariants");
    const dbVariant = dbEl?.attrs.find((a) => a.name === "variant")?.value?.replace(/"/g, "") ?? "ghost";
    const dbSize = dbEl?.attrs.find((a) => a.name === "size")?.value?.replace(/"/g, "") ?? "icon";
    const dayTokens = [...(bv ? this.cvaTokens(bv, { variant: dbVariant, size: dbSize }) : []), ...lits(dbEl?.attrs.find((a) => a.form === "class")?.class).map(vars)];
    const dayC = this.classConst("DAY", "A day's button (agentui's CalendarDayButton): its states its item's.", contentCls(dayTokens, /./).join(" "));
    const navCases = ["default", "outline", "secondary", "ghost", "destructive", "link"].map(variant => {
      const tokens = contentCls(tokensOf(map.button_previous, variant).filter(t => t !== "underline-offset-4"), /./)
        .map(t => t.includes("color-mix(") ? "group-hover:bg-secondary-hover" : t);
      if (variant === "outline") tokens.push("border");
      const name = this.classConst("NAV_" + variant.toUpperCase(), "Previous and Next: " + variant + ".", tokens.join(" "));
      return `ButtonVariant::${pascal(variant)} => ${name},`;
    }).join(" ");
    const captionC = this.classConst("CAPTION", "The month's caption (`caption_label`).", cls(key("caption_label").filter((t) => !/^select-/.test(t))));
    const toggleC = this.classConst("TOGGLE", "The caption follows its parent button's keyboard focus.", `rounded-(--radius-${cellRadius}) group-focus-visible:ring-3 group-focus-visible:ring-ring/50`);
    const weekdayC = this.classConst("WEEKDAY", "A weekday's name (`weekday`), centred as a table header is.", cls(["text-center", ...key("weekday").filter((t) => !/^select-/.test(t))]));
    // Each item: `day` and the modifiers react-day-picker adds to it, under nsh-base's attributes.
    const itemTokens: string[] = ["group"];
    const mod = (k: string, prefix: string) => {
      for (const t of key(k)) {
        if (/^(relative|isolate|z-|after:|aria-selected:|data-\[selected=true\]:)/.test(t)) {
          // The band past a range's end (`after:` its other half): no rounding on that side.
          if (t === "after:right-0") itemTokens.push(`${prefix}rounded-r-none`);
          if (t === "after:left-0") itemTokens.push(`${prefix}rounded-l-none`);
          continue;
        }
        itemTokens.push(`${prefix}${t}`);
      }
    };
    for (const t of key("day")) if (/^(rounded-|p-0$)/.test(t)) itemTokens.push(t);
    mod("range_start", "data-range-start:");
    mod("range_middle", "data-range-middle:");
    mod("range_end", "data-range-end:");
    mod("today", "data-today:");
    mod("outside", "data-outside:");
    mod("disabled", "disabled:");
    // The header: Previous at its start, Next at its end, the captions between (react-day-picker's
    // nav across the top, its captions centred).
    itemTokens.push("first:mr-auto", "last:ml-auto");
    const itemC = this.classConst("ITEM", "Each item: a day's cell and its modifiers (`day`, `range_*`, `today`, `outside`, `disabled`).", this.nshClasses(itemTokens.filter((t) => t !== "group")).concat("group").join(" "));
    const headerC = cls(["flex-row", ...[...key("nav"), ...key("month_caption")].filter((t) => /^(w-full|items-|gap-|h-)/.test(t))]);
    const monthC = cls(key("month").filter((t) => /^(w-full)$/.test(t)));
    const rowC = [cls(["flex-row", ...key("week").filter((t) => !/^flex$/.test(t))]), ...key("week").filter((t) => /^mt-/.test(t)).map(() => "first:mt-0")].join(" ");
    // `months`: a column, `sm:` a row (a phone keeps the column).
    const body = (desktop: boolean) => cls(key("months").flatMap((t) => (/^(relative|flex)$/.test(t) ? [] : t.startsWith("sm:") ? (desktop ? [t.slice(3)] : []) : [t])));
    const bodyD = this.classConst("BODY", "The months (`months`).", body(true));
    const bodyP = this.classConst("BODY_PHONE", "The months on a phone.", body(false));
    // The root: the picker's classes and `root`'s; its parts a column, `month`'s gap below the caption.
    const parts: StylePart[] = [];
    // shadcn's base layer: the body's text color, which the days and captions inherit.
    if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, parts);
    for (const t of [...rootLits, ...key("root"), "flex-col", ...key("month").filter((t) => /^gap-/.test(t))]) {
      if (/^(group\/|\[--|rtl:)/.test(t)) continue;
      this.token(t, undefined, parts);
    }
    // The icons react-day-picker's Chevron draws (`components.Chevron`), by orientation.
    const comps = picker?.attrs.find((a) => a.name === "components")?.value ?? "";
    const chev = (o: string) => {
      const m = comps.match(new RegExp(`orientation === "${o}"[\\s\\S]*?icon=\\{(\\w+)\\}`));
      return m ? this.t.iconName?.(m[1]) : undefined;
    };
    const [left, right] = [chev("left"), chev("right")];
    // Its Chevron's `strokeWidth` (agentui's 2).
    const stroke = comps.match(/strokeWidth=\{(\d+(?:\.\d+)?)\}/)?.[1];
    this.uses.add(stroke ? "super::icon::glyph_stroked" : "super::icon::glyph");
    const arrow = `move || if previous { ${left} } else { ${right} }`;
    const navIcon = stroke ? `glyph_stroked(${arrow}, None, ${JSON.stringify(stroke)})` : `glyph(${arrow}, None)`;
    this.uses.add("nsh_core::element::Idiom");
    const monthGap = key("months").find(t => /^gap-/.test(t)) ?? "gap-4";
    const weekGap = key("week").find(t => /^mt-/.test(t)) ?? "mt-2";
    const captionGap = key("month").find(t => /^gap-/.test(t)) ?? "gap-4";
    const stackedHeader = cls(["flex-row", "items-center", "w-full", `h-${cellSize}`, "gap-0"]);
    const stackedPadding = Number(cellSize) + Number(captionGap.slice(4));
    const multiHeader = cls(["flex-row", "items-center", "w-full", `h-${cellSize}`, monthGap]);
    this.prelude.push(
      `let picked = signal(props.default_value.get_untracked());`,
      `let titles = signal(Vec::<(i32, u32)>::new());`,
      `let weekday_height = signal(0.0f32);`,
      `let stacked = move || matches!(idiom(), Idiom::Phone) && props.number_of_months.get() > 1;`,
      `let cell_size = crate::theme::space(${Number(cellSize).toFixed(1)});`,
      `let month_gap = crate::theme::space(${Number(monthGap.slice(4)).toFixed(1)});`,
      `let month_width = move || cell_size * if props.show_week_number.get() { 8.0 } else { 7.0 };`,
    );
    return [
      "nsh_base::calendar()",
      `.value(props.${value.field})`,
      `.default_value(props.${dflt.field})`,
      `.range(props.${range.field})`,
      `.number_of_months(props.${months.field})`,
      `.first_day_of_week(props.${first.field})`,
      `.disabled_matcher(props.${matcher.field})`,
      `.previous_accessibility_label(move || Some(props.${prev.field}.get().unwrap_or_else(|| "Go to the Previous Month".into())))`,
      `.next_accessibility_label(move || Some(props.${next.field}.get().unwrap_or_else(|| "Go to the Next Month".into())))`,
      `.header_class(move || Some(SharedString::from(if stacked() { ${JSON.stringify(stackedHeader)} } else if props.number_of_months.get() > 1 { ${JSON.stringify(multiHeader)} } else { ${JSON.stringify(headerC)} })))`,
      `.body_class(Some(SharedString::from(if matches!(idiom(), Idiom::Phone) { ${bodyP} } else { ${bodyD} })))`,
      `.month_class(move || Some(SharedString::from(match (stacked(), props.show_week_number.get()) {
          (true, true) => "${monthC} flex-none pt-${stackedPadding} first:pt-0 pl-${cellSize}",
          (true, false) => "${monthC} flex-none pt-${stackedPadding} first:pt-0",
          (false, true) => "${monthC} pl-${cellSize}",
          (false, false) => "${monthC}",
      })))`,
      `.row_class(Some(SharedString::from(${JSON.stringify(rowC)})))`,
      `.item_class(move || Some(if props.show_outside_days.get() { SharedString::from(${itemC}) } else { format!("{} data-outside:invisible data-outside:pointer-events-none", ${itemC}).into() }))`,
      `.render_item(move |e: &nsh_base::CalendarEntry| -> AnyElement { match e.kind {`,
      `nsh_base::CalendarItemKind::Previous | nsh_base::CalendarItemKind::Next => {
          let previous = e.kind == nsh_base::CalendarItemKind::Previous;
          crate::ink::provide(move || match props.button_variant.get() {
              ButtonVariant::Default => IconTone::PrimaryForeground,
              ButtonVariant::Destructive => IconTone::Destructive,
              ButtonVariant::Link => IconTone::Primary,
              ButtonVariant::Secondary => IconTone::SecondaryForeground,
              _ => IconTone::Default,
          });
          view().test_id(if previous { "calendar:previous" } else { "calendar:next" })
            .app_class(move || Some(SharedString::from(match props.button_variant.get() { ${navCases} })))
            .child(CalendarPart::new(e, SharedString::default()).content(props.label_item, props.render_part, |_| ${navIcon}.size_4()
                .rotate(move || deg(if crate::ui::use_direction() == crate::ui::Direction::Rtl { 180.0 } else { 0.0 }))
                .into_element())).into_element()
      }`,
      `nsh_base::CalendarItemKind::Weekday => {
          let name = CalendarPart::new(e, crate::dates::weekday_name(e.value)).formatted(props.format_item)
              .content(props.label_item, props.render_part, |name| nsh_core::prelude::text(name).app_class(Some(SharedString::from(${weekdayC}))).into_element());
          if stacked() && e.value as u32 == props.first_day_of_week.get() % 7 {
              return view().on_layout(move |b: &Bounds<Points>| weekday_height.set(b.size.height.0)).child(name).into_element();
          }
          name.into_element()
      }`,
      `nsh_base::CalendarItemKind::MonthToggle if props.${months.field}.get() > 1 => {
          let (m, y) = (e.month, e.year);
          // The native title has no index. The displayed months are chronological,
          // even when a navigation step keeps a title mounted in another slot.
          titles.update(|shown| shown.push((y,m)));
          cleanup(move || {
              if let Some(mut shown) = titles.try_get()
                  && let Some(i) = shown.iter().position(|date| *date == (y,m)) {
                  shown.remove(i);
                  titles.try_set(shown);
              }
          });
          let caption = CalendarPart::new(e, crate::dates::caption(m, y)).formatted(props.format_item)
              .content(props.label_item, props.render_part, |name| nsh_core::prelude::text(name).app_class(Some(SharedString::from(${captionC}))).text_center().into_element());
          if stacked() {
              // Keep the visible caption in its own native Header. The headers
              // share the space between the arrows. Each label spans that space
              // and moves down by the preceding months' actual row counts.
              let span = move || month_width() - 2.0 * cell_size;
              let slot = move || span() / props.number_of_months.get().max(1) as f32;
              return view().h_${cellSize}().style_with(move |s| s.w(px(slot())))
                .pointer_events(PointerEvents::None)
                .child(view().absolute().h_${cellSize}().justify_center().style_with(move |s| {
                    let first = props.first_day_of_week.get();
                    let week = cell_size + crate::theme::space(${Number(weekGap.slice(3)).toFixed(1)});
                    let caption = cell_size + crate::theme::space(${Number(captionGap.slice(4)).toFixed(1)});
                    let mut top = 0.0;
                    let mut left = 0.0;
                    for (year, month) in titles.get() {
                        if (year, month) < (y, m) {
                            left -= slot();
                            top += caption + weekday_height.get() + week * crate::dates::month_rows(year, month, first) as f32 + month_gap;
                        }
                    }
                    s.w(px(span())).left(px(left)).top(px(top))
                }).items_center().child(caption))
                .into_element();
          }
          view().items_center().child(caption)
            .style_with(move |s| {
                let mut s = s.w(px(month_width()));
                let inset = px(-cell_size - month_gap);
                if titles.with(|dates| dates.iter().min() == Some(&(y,m))) { s = s.ml(inset); }
                if titles.with(|dates| dates.iter().max() == Some(&(y,m))) { s = s.mr(inset); }
                s
            }).into_element()
      }`,
      `nsh_base::CalendarItemKind::MonthToggle | nsh_base::CalendarItemKind::YearToggle => {
          let month = e.kind == nsh_base::CalendarItemKind::MonthToggle;
          let dropdown = match props.caption_layout.get().as_deref() {
              Some("dropdown") => true, Some("dropdown-months") => month, Some("dropdown-years") => !month, _ => false,
          };
          let mut part = CalendarPart::new(e, if !month { e.value.to_string().into() } else if dropdown { crate::dates::month_short(e.month) } else { crate::dates::month_name(e.month) });
          part.dropdown = dropdown;
          let part = part.formatted(props.format_item);
          let caption = view().flex_row().items_center().gap_1()
            .test_id(if month { "calendar:month-toggle" } else { "calendar:year-toggle" })
            .app_class(Some(SharedString::from(${toggleC})))
            .optional_label(props.label_item.get().and_then(|f| f(&part)))
            .when(dropdown, |v| v.style_with(|s| s.rounded(px(crate::theme::number::radius_${cellRadius}()))).h_${cellSize}());
          if let Some(content) = props.render_part.get().and_then(|f| f(&part)) {
              return caption.child(content).into_element();
          }
          caption.child(nsh_core::prelude::text(part.text).app_class(Some(SharedString::from(${captionC}))))
            .when(dropdown, |v| v.child(glyph_stroked(|| IconName::ArrowDown01, Some(IconTone::Muted), "2").size_3p5())).into_element()
      }`,
      `nsh_base::CalendarItemKind::Month | nsh_base::CalendarItemKind::Year => {
          let name = if e.kind == nsh_base::CalendarItemKind::Month { crate::dates::month_short(e.month) } else { e.value.to_string().into() };
          view().app_class(Some(SharedString::from(${dayC}))).child(CalendarPart::new(e, name).formatted(props.format_item)
              .content(props.label_item, props.render_part, |name| nsh_core::prelude::text(name).into_element())).into_element()
      }`,
      `_ => {
          let (label, week) = crate::dates::day_details(e, props.${first.field}.get());
          let visible = !e.outside || props.show_outside_days.get();
          let mut cell = view().relative().w_full().aspect_square();
          if props.show_week_number.get()
              && let Some((number, columns)) = crate::dates::week_cell(e, props.first_day_of_week.get(), props.show_outside_days.get(), week) {
              let mut gutter = CalendarPart::new(e, number.to_string().into());
              gutter.week_number = Some(number);
              cell = cell.child(view().absolute().style_with(move |s| s.left(px(-cell_size * columns as f32)).size(px(cell_size))).items_center().justify_center().pointer_events(PointerEvents::None)
                .child(gutter.formatted(props.format_item).content(props.label_item, props.render_part,
                    |name| nsh_core::prelude::text(name).app_class(Some(SharedString::from(${weekdayC}))).into_element())));
          }
          if visible {
              let date = e.date.as_deref().and_then(|iso| iso.parse().ok());
              let selected = computed(move || {
                  let selection = match props.value.get() {
                      nsh_base::CalendarValue::Controlled(value) => value,
                      nsh_base::CalendarValue::Uncontrolled => picked.get(),
                  };
                  date.is_some_and(|d| selection.is_active(&d) || selection.is_in_range(&d))
              });
              let mut part = CalendarPart::new(e, e.value.to_string().into());
              if props.format_item.get().is_some() || props.render_part.get().is_some() {
                  part.selected = selected.get();
                  part = part.formatted(props.format_item);
              }
              let content = props.render_part.get().and_then(|f| f(&part)).unwrap_or_else(|| match props.render_day.get() {
                  Some(render) => render.render(format!("{}-{}-{}", e.year, e.month, e.date.as_deref().unwrap_or_default()), e.clone()).into_element(),
                  None => nsh_core::prelude::text(part.text.clone()).into_element(),
              });
              cell = cell.child(view().label(move || {
                  let selected = selected.get();
                  if let Some(f) = props.label_item.get() {
                      let mut day = part.clone();
                      day.selected = selected;
                      if let Some(name) = f(&day) { return name; }
                  }
                  if selected { SharedString::from(format!("{label}, selected")) } else { label.clone() }
              }).app_class(Some(SharedString::from(${dayC}))).child(content));
          }
          cell.into_element()
      }`,
      "} })",
      `.on_change(move |v: &nsh_base::Date| { picked.set(*v); cx.emit(${this.c.name}Event::Change(*v)); })`,
      `.on_change_start(move |v: &nsh_base::Date| { picked.set(*v); cx.emit(${this.c.name}Event::ChangeStart(*v)); })`,
      `.style_with(move |s| {
          let months = props.number_of_months.get() as f32;
          if months > 1.0 {
              let columns = if stacked() { 1.0 } else { months };
              s.w(px(columns * month_width() + (columns - 1.0) * month_gap + crate::theme::space(4.0)))
          } else { s }
      })`,
      styleChain(parts, [], this.writer),
    ].filter(Boolean).join("\n");
  }

  /** agentui's Carousel parts (embla's) on nsh-base's carousel parts, part for part: the root keeps
   * which slide shows (nsh-base's controlled `index`, for embla's API) and gives its parts its
   * `orientation` (a context, read once: nsh-base reads its axis once); CarouselContent's viewport
   * (its clip with a pixel of room) around nsh-base's content, which takes the track's classes and
   * the caller's `class` and `testID`; a slide nsh-base's item; Previous and Next nsh-base's
   * controls with their Button's look (`variant="outline" size="icon-sm"`) as class strings, their
   * icon and their `sr-only` name. */
  nativeCarousel(kind: string): string {
    this.fields = this.fields.filter((f) => f.tsName === "children");
    this.needsChildren = kind !== "carousel-previous" && kind !== "carousel-next";
    const ctx = "CarouselAxis";
    const root = this.c.returns[0]?.jsx;
    const lits = (e: (JsxIR & { k: "el" }) | undefined) => e?.attrs.find((a) => a.form === "class")?.class;
    // A part's classes under an orientation: `orientation === "horizontal" ? a : b` resolved.
    const arm = (c: ClassIR | undefined, horizontal: boolean): string[] => {
      if (!c) return [];
      if (c.k === "lit") return c.v.split(/\s+/).filter(Boolean);
      if (c.k === "cn") return c.args.flatMap((a) => arm(a, horizontal));
      if (c.k === "cond" && /orientation === "horizontal"/.test(c.test)) return arm(horizontal ? c.then : c.else, horizontal);
      return [];
    };
    // Typed styles of tokens that differ by orientation: a `when` on the context's axis.
    const byAxis = (c: ClassIR | undefined, parts: StylePart[]) => {
      // `basis-full` is the slide's size along the axis (below).
      const h = arm(c, true).filter((t) => t !== "basis-full");
      const v = arm(c, false).filter((t) => t !== "basis-full");
      for (const t of h) this.token(t, undefined, parts, v.includes(t) ? undefined : "!vertical");
      for (const t of v) if (!h.includes(t)) this.token(t, undefined, parts, "vertical");
    };
    if (kind === "carousel") {
      const oProp = this.c.props.find((p) => p.name === "orientation");
      const oEnum = oProp ? this.enumFor(oProp) : undefined;
      if (!oEnum || !oProp) return this.todo("carousel orientation", this.c.name);
      this.fields.push({ tsName: "orientation", field: "orientation", rust: `Prop<${oEnum.name}>`, inner: oEnum.name, doc: "The direction the slides follow each other (default `\"horizontal\"`), read when it is made.", attrs: ["#[prop(default)]"], kind: "enum", enumName: oEnum.name });
      const index = this.addField({ tsName: "index", rust: "Option<u32>", doc: "The slide shown, from 0 (controlled: set it in `onChange`; embla's API's `selectedScrollSnap`)." });
      const dflt = this.addField({ tsName: "defaultIndex", rust: "u32", doc: "The slide shown at first, uncontrolled." });
      dflt.attrs = ["#[prop(default)]"];
      const looping = this.addField({ tsName: "looping", rust: "bool", doc: "The slides go around (embla's `opts.loop`), read when it is made." });
      looping.attrs = ["#[prop(default)]"];
      const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call the carousel (a region): what its slides are." });
      if (!this.events.some((e) => e.name === "Change")) this.events.push({ name: "Change", doc: "The user moved to another slide (embla's `select`): its index.", args: { name: "index", rust: "u32" } });
      const v = oEnum.variants.find((x) => x.literal === "vertical")!.name;
      this.moduleItems.set(ctx, `/// The orientation a [\`Carousel\`] gives its parts (agentui's CarouselContext's).\n#[derive(Clone, Copy)]\nstruct ${ctx}(bool);`);
      this.prelude.push(`let vertical = untracked(|| props.orientation.get()) == ${oEnum.name}::${v};`, `provide_context(${ctx}(vertical));`);
      const parts: StylePart[] = [];
      const div = this.findEl(root, (e) => e.tagKind === "host");
      for (const t of classLits(lits(div))) this.token(t, undefined, parts);
      return [
        "nsh_base::carousel()",
        `.index(props.${index.field})`,
        `.default_index(props.${dflt.field})`,
        ".axis(if vertical { nsh_core::geometry::Axis::Vertical } else { nsh_core::geometry::Axis::Horizontal })",
        `.looping(props.${looping.field})`,
        `.accessibility_label(props.${label.field})`,
        `.on_change(move |i: &u32| cx.emit(${this.c.name}Event::Change(*i)))`,
        styleChain(parts, [], this.writer),
        ".child(props.children)",
      ].join("");
    }
    this.prelude.push(`let vertical = use_context::<${ctx}>().is_some_and(|a| a.0);`);
    if (kind === "carousel-content") {
      // The clip (its pixel of room for a slide's ring) and the track: nsh-base's content.
      const outer = root && root.k === "el" ? root : undefined;
      const track = outer?.children.find((c): c is JsxIR & { k: "el" } => c.k === "el");
      const op: StylePart[] = [];
      for (const t of classLits(lits(outer))) this.token(t, undefined, op);
      const tp: StylePart[] = [];
      byAxis(lits(track), tp);
      const tp2 = tp.filter((p) => !/^(flex_col|flex_row)$/.test(p.lowered.call?.method ?? "") || true);
      const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on the track (agentui's props reach the inner element).", rename: "testID" });
      const cls = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for the track (agentui's `className`): its size, a gap." });
      this.uses.add("crate::style::PartTestId");
      return `view()${styleChain(op, [], this.writer)}.child(nsh_base::carousel_content()${styleChain(tp2, [], this.writer)}.part_test_id(props.${tid.field}).app_class(props.${cls.field}).child(props.children))`;
    }
    if (kind === "carousel-item") {
      const parts: StylePart[] = [];
      byAxis(lits(root && root.k === "el" ? root : undefined), parts);
      // `basis-full`: the whole viewport along the axis (nsh-base's slides size by width or
      // height: `w-full` one per view); a caller's `basis-*` still overrides it.
      this.token("w-full", undefined, parts, "!vertical");
      this.token("h-full", undefined, parts, "vertical");
      const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call the slide (a group): its place and what it shows." });
      return `nsh_base::carousel_item().accessibility_label(props.${label.field})${styleChain(parts, [], this.writer)}.child(props.children)`;
    }
    // Previous and Next: the Button's look at the part's defaults, under each orientation.
    const btn = this.findEl(root, (e) => e.tag === "Button");
    const bv = this.t.variants?.("@/components/ui/button", "buttonVariants");
    const def = (n: string) => this.c.props.find((p) => p.name === n)?.default?.replace(/"/g, "");
    const base = bv ? this.cvaTokens(bv, { variant: def("variant") ?? "default", size: def("size") ?? "default" }) : [];
    const strip = (t: string) => !/^(group\/|bg-clip-|whitespace-|transition-|outline-|select-|touch-|\[&|aria-|dark:aria-|active:not-|in-data-|has-|shrink-0$|inline-flex$)/.test(t);
    // `inset-y-0`: its top and bottom; `rotate-90`: the icon turned a quarter (below).
    const cls = (horizontal: boolean) => this.nshClasses(this.mergeClasses([...base, ...arm(lits(btn), horizontal)].filter(strip).flatMap((t) => (t === "inset-y-0" ? ["top-0", "bottom-0"] : t === "rotate-90" ? [] : [t])))).join(" ");
    // An arrow turned a quarter clockwise (`rotate-90` on a vertical carousel's control) is the
    // arrow pointing that way: the icon set has it.
    const turned = (n: string) => n.replace(/IconName::ArrowLeft(\w*)/, "IconName::ArrowUp$1").replace(/IconName::ArrowRight(\w*)/, "IconName::ArrowDown$1");
    const quarter = arm(lits(btn), false).includes("rotate-90");
    const forward = kind === "carousel-next";
    const h = this.classConst("CLASS", `${this.c.name}'s Button (\`${def("variant")}\`, \`${def("size")}\`) and its place, horizontal.`, cls(true));
    const vv = this.classConst("CLASS_VERTICAL", `${this.c.name}'s Button and its place, vertical.`, cls(false));
    const icon = this.findEl(btn, (e) => !!this.t.element(e.module, e.tag)?.iconAttr);
    const iconName = this.t.iconName?.(icon?.attrs.find((a) => a.name === "icon")?.value ?? "");
    const sr = btn?.children.find((c): c is JsxIR & { k: "el" } => c.k === "el" && classLits(lits(c)).includes("sr-only"));
    const srText = sr?.children.find((c) => c.k === "text");
    const labelText = srText && srText.k === "text" ? srText.v : forward ? "Next slide" : "Previous slide";
    const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: `What screen readers call it (agentui's \`sr-only\` "${labelText}").` });
    const stroke = icon?.attrs.find((a) => a.name === "strokeWidth")?.value?.replace(/"/g, "");
    this.uses.add(stroke ? "super::icon::glyph_stroked" : "super::icon::glyph");
    const svg = Number(base.map((t) => t.match(/^\[&_svg:not\(\[class\*='size-'\]\)\]:size-([\d.]+)$/)?.[1]).filter(Boolean).pop() ?? 4) * 4;
    return [
      `nsh_base::${forward ? "carousel_next" : "carousel_previous"}()`,
      `.accessibility_label(move || Some(props.${label.field}.get().unwrap_or_else(|| ${JSON.stringify(labelText)}.into())))`,
      `.app_class(Some(SharedString::from(if vertical { ${vv} } else { ${h} })))`,
      iconName ? `.child(${stroke ? "glyph_stroked" : "glyph"}(move || ${quarter && turned(iconName) !== iconName ? `if vertical { ${turned(iconName)} } else { ${iconName} }` : iconName}, None${stroke ? `, ${JSON.stringify(stroke)}` : ""}).size(px(${svg.toFixed(1)})))` : "",
    ].join("");
  }

  /** agentui's chart parts (recharts' ChartContainer, ChartTooltipContent, ChartLegendContent) for
   * nsh-base's plot, which the app composes inside the container as agentui's apps compose recharts:
   * the container is agentui's `div` with its classes, giving what it holds its `config`
   * (crate::chart: agentui's ChartContext and ChartStyle's `--color-<key>` variables); its classes
   * for recharts' internals (`[&_.recharts-x]:cls`) are class strings for nsh-base's parts
   * (`CHART_GRID_CLASS` for a Grid, `CHART_AXIS_CLASS` for a PlotAxis's labels, the cursors for the
   * plot's cross line, ...). The tooltip's and the legend's look are agentui's, drawn from data
   * (`payload`, the config's series): their function props have no form. */
  nativeChart(kind: string): string {
    this.fields = this.fields.filter((f) => f.tsName === "children");
    // Its element: the return that renders one (an early `return null` aside).
    const root = this.c.returns.map((r) => this.findEl(r.jsx, (e) => e.tagKind === "host")).find(Boolean);
    const lits = (e: (JsxIR & { k: "el" }) | undefined) => classLits(e?.attrs.find((a) => a.form === "class")?.class);
    const add = (tsName: string, rust: string, doc: string, attrs: string[] = []) => {
      const f = this.addField({ tsName, rust, doc });
      f.attrs = attrs;
      return f;
    };
    const textPart = (tokens: string[], content: string) => {
      const p: StylePart[] = [];
      let mono = false;
      for (const t of tokens) {
        if (t === "font-mono") mono = true;
        else this.token(t, undefined, p);
      }
      if (mono) this.uses.add("super::text::mono_family");
      return `nsh_core::prelude::text(${content})${styleChain(p, [], this.writer)}${mono ? ".font_family(mono_family())" : ""}`;
    };
    if (kind === "chart-container") {
      const config = add("config", "Vec<crate::chart::ChartSeries>", "The series (agentui's `ChartConfig`): each key's label and colour.", ["#[prop(default)]"]);
      this.needsChildren = true;
      // recharts' internals the container styles: class strings for nsh-base's parts.
      const parts: StylePart[] = [];
      // shadcn's base layer: the body's text colour, which the chart's texts inherit.
      if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, parts);
      const exported: { name: string; doc: string; cls: string[] }[] = [
        { name: "CHART_AXIS_CLASS", doc: "A PlotAxis's labels (`labelClass`): recharts' axis ticks' text.", cls: [] },
        { name: "CHART_GRID_CLASS", doc: "A Grid's lines (its `class`): recharts' cartesian grid's.", cls: [] },
        { name: "CHART_CURSOR_CLASS", doc: "The plot's cross line (`crossLineClass`) of a line or area chart: recharts' curve cursor.", cls: ["w-px", "h-full"] },
        { name: "CHART_BAND_CURSOR_CLASS", doc: "The plot's cross line of a bar chart, filling the row's band: recharts' rectangle cursor.", cls: ["w-full", "h-full"] },
        { name: "CHART_DOT_CLASS", doc: "The hover's dots (`dotClass`): recharts' active dot, four points round, no white ring.", cls: ["size-2", "rounded-full"] },
        { name: "CHART_POLAR_GRID_CLASS", doc: "A RadialGrid's lines: recharts' polar grid's.", cls: [] },
        { name: "CHART_REFERENCE_LINE_CLASS", doc: "A Rule (a reference line): recharts' reference line's.", cls: [] },
        { name: "CHART_RADIAL_BACKGROUND_CLASS", doc: "An Arc's track: recharts' radial bar background.", cls: [] },
      ];
      const into = (n: string, c: string) => exported.find((e) => e.name === n)!.cls.push(c);
      for (const t of lits(root)) {
        const m = t.match(/^\[&_\.recharts-(.+)\]:([\w/.-]+)$/);
        if (m) {
          const [sel, cls] = [m[1], m[2]];
          if (/^cartesian-axis-tick_text/.test(sel)) into("CHART_AXIS_CLASS", cls.replace(/^fill-/, "text-"));
          else if (/^cartesian-grid_line/.test(sel)) into("CHART_GRID_CLASS", cls);
          else if (/^curve\.recharts-tooltip-cursor/.test(sel)) into("CHART_CURSOR_CLASS", cls.replace(/^stroke-/, "bg-"));
          else if (/^rectangle\.recharts-tooltip-cursor/.test(sel)) into("CHART_BAND_CURSOR_CLASS", cls.replace(/^fill-/, "bg-"));
          else if (/^dot\[stroke/.test(sel)) into("CHART_DOT_CLASS", cls.replace(/^stroke-transparent$/, "border-0"));
          else if (/^polar-grid/.test(sel)) into("CHART_POLAR_GRID_CLASS", cls);
          else if (/^reference-line/.test(sel)) into("CHART_REFERENCE_LINE_CLASS", cls);
          else if (/^radial-bar-background-sector/.test(sel)) into("CHART_RADIAL_BACKGROUND_CLASS", cls);
          else this.gap("class", "a recharts part nsh-base's plot has no counterpart of (outlines, a sector's stroke)", t);
          continue;
        }
        const fv = t.match(/^has-\[\.recharts-surface:focus-visible\]:(.+)$/);
        this.token(fv ? `focus-within:${fv[1]}` : t, undefined, parts);
      }
      // SVG's paint utilities (`stroke-*`, `fill-*`) are what nsh-base's marks paint with: kept as written.
      const paint = (cls: string[]) => [...this.nshClasses(cls.filter((c) => !/^(stroke|fill)-/.test(c))), ...cls.filter((c) => /^(stroke|fill)-/.test(c))].join(" ");
      for (const e of exported) if (e.cls.length) this.moduleItems.set(e.name, `/// ${e.doc}\npub const ${e.name}: &str = ${JSON.stringify(paint(e.cls))};`);
      this.prelude.push(`crate::chart::provide(move || props.${config.field}.get());`);
      return `view()${styleChain(parts, [], this.writer)}.child(props.children)`;
    }
    if (kind === "chart-legend") {
      const hide = add("hideIcon", "bool", "No swatch before each label.", ["#[prop(default)]"]);
      const vaProp = this.c.props.find((p) => p.name === "verticalAlign");
      const vaEnum = vaProp ? this.enumFor(vaProp) : undefined;
      const top = vaEnum?.variants.find((v) => v.literal === "top")?.name;
      if (vaEnum && vaProp) this.fields.push({ tsName: "verticalAlign", field: "vertical_align", rust: `Prop<${vaEnum.name}>`, inner: vaEnum.name, doc: "Where the legend is, over or under the chart (its room on the other side).", attrs: ["#[prop(default)]"], kind: "enum", enumName: vaEnum.name });
      const parts: StylePart[] = [];
      if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, parts);
      const c = root?.attrs.find((a) => a.form === "class")?.class;
      for (const a of c?.k === "cn" ? c.args : []) {
        if (a.k === "lit") for (const t of a.v.split(/\s+/).filter(Boolean)) this.token(t, undefined, parts);
        if (a.k === "cond" && top) {
          for (const t of classLits(a.then)) this.token(t, undefined, parts, `props.vertical_align.get() == ${vaEnum!.name}::${top}`);
          for (const t of classLits(a.else)) this.token(t, undefined, parts, `props.vertical_align.get() != ${vaEnum!.name}::${top}`);
        }
      }
      const item = this.findEl(root, (e) => e !== root && e.tagKind === "host" && lits(e).includes("gap-1"));
      const ip: StylePart[] = [];
      for (const t of lits(item).filter((t) => !t.startsWith("[&"))) this.token(t, undefined, ip);
      const sw = this.findEl(item, (e) => e !== item && e.tagKind === "host");
      const sp: StylePart[] = [];
      for (const t of lits(sw)) this.token(t, undefined, sp);
      this.prelude.push("let series = crate::chart::config();");
      return `view()${styleChain(parts, [], this.writer)}.child(each(move || series.get(), |s| s.key.clone(), move |s, _| view()${styleChain(ip, [], this.writer)}.child(when(move || !props.${hide.field}.get(), move || view()${styleChain(sp, [], this.writer)}.style_with(move |st| st.bg(s.with(crate::chart::ChartSeries::adaptive))))).child(nsh_core::prelude::text(move || s.with(|s| s.label.clone().unwrap_or_default())))))`;
    }
    // The tooltip: its box, the label, a row per item of the payload.
    this.moduleItems.set("ChartTooltipItem", "/// A value the tooltip shows (an item of recharts' `payload`): its series' key, its value, its colour.\n#[derive(Debug, Clone, PartialEq, Default, JsObject)]\npub struct ChartTooltipItem {\n/// The series it is of (a key of the chart's config).\npub key: SharedString,\n/// Its value.\npub value: f64,\n/// What it is called, over its series' label.\n#[prop(skip_none)]\npub name: Option<SharedString>,\n/// Its colour, over its series'.\n#[prop(skip_none)]\npub color: Option<SharedString>,\n}");
    const active = add("active", "bool", "Shown (recharts' `active`; nsh-base's plot shows its tooltip only while a row is hovered).", ["#[prop(default = true)]"]);
    const payload = add("payload", "Vec<ChartTooltipItem>", "The values of the row the pointer is on.", ["#[prop(default)]"]);
    const label = add("label", "Option<SharedString>", "The row's label (a config key's label stands for its key).");
    const hideLabel = add("hideLabel", "bool", "No label.", ["#[prop(default)]"]);
    const hideInd = add("hideIndicator", "bool", "No swatch before each value.", ["#[prop(default)]"]);
    const color = add("color", "Option<SharedString>", "The swatches' colour, over each series' (a theme token or a CSS colour).");
    const indProp = this.c.props.find((p) => p.name === "indicator");
    const ind = indProp ? this.enumFor(indProp) : undefined;
    if (!ind || !indProp) return this.todo("tooltip indicator", this.c.name);
    this.fields.push({ tsName: "indicator", field: "indicator", rust: `Prop<${ind.name}>`, inner: ind.name, doc: "The swatch: a dot, a line or a dashed line (default `\"dot\"`).", attrs: ["#[prop(default)]"], kind: "enum", enumName: ind.name });
    const v = (lit: string) => `${ind.name}::${ind.variants.find((x) => x.literal === lit)!.name}`;
    this.prelude.push(
      `let nest = computed(move || props.${payload.field}.with(Vec::len) == 1 && props.indicator.get() != ${v("dot")});`,
      `let config = crate::chart::config();`,
      `let title = computed(move || { if props.${hideLabel.field}.get() { return None; } let l = props.${label.field}.get()?; Some(config.with(|c| c.iter().find(|s| s.key == l).and_then(|s| s.label.clone())).unwrap_or(l)) });`,
    );
    const p: StylePart[] = [];
    if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, p);
    // A one-column `grid`: a column whose children fill its width (grid items stretch across;
    // its `items-*` aligns them in their rows, nothing here).
    const oneColumn = lits(root).includes("grid");
    for (const t of lits(root)) if (!(oneColumn && /^items-/.test(t))) this.token(t === "grid" ? "flex-col" : t, undefined, p);
    // The label: `font-medium` (agentui's tooltipLabel), its own line unless nested by the value.
    const labelEl = (cond: string) => `when(move || ${cond} && title.with(Option::is_some), move || ${textPart(["font-medium"], "move || title.get().unwrap_or_default()")})`;
    const row = this.findEl(root, (e) => lits(e).some((t) => t === "flex-wrap"));
    const rp: StylePart[] = [];
    for (const t of lits(row).filter((t) => !t.startsWith("[&"))) this.token(t, undefined, rp);
    const rc = row?.attrs.find((a) => a.form === "class")?.class;
    const dotArm = rc?.k === "cn" ? rc.args.find((a) => a.k === "cond") : undefined;
    for (const t of dotArm && dotArm.k === "cond" ? classLits(dotArm.then) : []) this.token(t, undefined, rp, `props.indicator.get() == ${v("dot")}`);
    // The swatch: its classes, its indicator's (`{ "size-2.5": indicator === "dot", .. }`).
    const sw = this.findEl(row, (e) => lits(e).some((t) => t.startsWith("shrink-0")));
    const sp: StylePart[] = [];
    const swc = sw?.attrs.find((a) => a.form === "class")?.class;
    for (const a of swc?.k === "cn" ? swc.args : []) {
      if (a.k === "lit") for (const t of a.v.split(/\s+/).filter((t) => t && !/\(--color-/.test(t))) this.token(t, undefined, sp);
      // clsx's object (`{ "size-2.5": indicator === "dot", .. }`): each key's classes under its test.
      const conds = a.k === "cn" ? a.args : [];
      for (const c of conds) {
        if (c.k !== "cond") continue;
        const cond = c.test.replace(/indicator === "(\w+)"/g, (_, l) => `props.indicator.get() == ${v(l)}`).replace(/\bnestLabel\b/g, "nest.get()");
        // A border 1.5px wide: nsh's widths are whole points, its nearest the 2.
        for (const t of classLits(c.then)) this.token(t === "border-[1.5px]" ? "border-2" : t, undefined, sp, cond);
      }
    }
    const value = this.findEl(row, (e) => lits(e).includes("tabular-nums"));
    const name = this.findEl(row, (e) => lits(e).includes("text-muted-foreground") && e.tag === "span");
    const inner = this.findEl(row, (e) => lits(e).includes("justify-between"));
    const ipp: StylePart[] = [];
    const ic = inner?.attrs.find((a) => a.form === "class")?.class;
    for (const t of lits(inner)) this.token(t, undefined, ipp);
    const nestArm = ic?.k === "cn" ? ic.args.find((a) => a.k === "cond") : undefined;
    if (nestArm && nestArm.k === "cond") {
      for (const t of classLits(nestArm.then)) this.token(t, undefined, ipp, "nest.get()");
      for (const t of classLits(nestArm.else)) this.token(t, undefined, ipp, "!nest.get()");
    }
    const swColor = `move |st| st.bg(props.${color.field}.get().map(|c| crate::chart::paint(&c)).or_else(|| item.with(|i: &ChartTooltipItem| i.color.as_deref().map(crate::chart::paint))).unwrap_or_else(|| { let k = item.with(|i: &ChartTooltipItem| i.key.clone()); config.with(|c| c.iter().find(|s| s.key == k).map(crate::chart::ChartSeries::adaptive)).unwrap_or_else(color::foreground) }))`;
    const nameText = textPart(lits(name), `move || item.with(|i: &ChartTooltipItem| i.name.clone().or_else(|| config.with(|c| c.iter().find(|s| s.key == i.key).and_then(|s| s.label.clone()))).unwrap_or_else(|| i.key.clone()))`);
    const valueText = textPart(lits(value), "move || crate::chart::format_number(item.with(|i: &ChartTooltipItem| i.value))");
    const rowEl = `view()${styleChain(rp, [], this.writer)}.child(when(move || !props.${hideInd.field}.get(), move || view()${styleChain(sp, [], this.writer)}.style_with(${swColor}).style_with(move |st| st.border_color(props.${color.field}.get().map(|c| crate::chart::paint(&c)).or_else(|| item.with(|i: &ChartTooltipItem| i.color.as_deref().map(crate::chart::paint))).unwrap_or_else(|| crate::chart::color(&item.with(|i: &ChartTooltipItem| i.key.clone()))))))).child(view()${styleChain(ipp, [], this.writer)}.child(view().gap_1().child(${labelEl("nest.get()")}).child(${nameText})).child(${valueText}))`;
    return `view()${styleChain(p, [], this.writer)}.style_with(move |st| if props.${active.field}.get() && props.${payload.field}.with(|p| !p.is_empty()) { st } else { st.hidden() }).child(${labelEl("!nest.get()")}).child(view().gap_1().child(each(move || props.${payload.field}.get(), |i| i.key.clone(), move |item, _| ${rowEl})))`;
  }

  /** agentui's Select parts on nsh-base's select, the TSX library's single component (`items`,
   * `value`, `onChange`): the trigger SelectTrigger's look (its size, the placeholder's ink, the
   * chosen title, its icon), the popup SelectContent's (side, offset, never over the trigger), the
   * list's and each row SelectItem's classes, a group's header SelectLabel's, and the chosen row's
   * ItemIndicator. Named by a Label's `htmlFor` (`id`, crate::label), as agentui's trigger. */
  nativeSelect(): string {
    this.prelude.push("let joined = crate::joined::take();");
    const add = (tsName: string, rust: string, doc: string, attrs: string[] = []) => {
      const f = this.addField({ tsName, rust, doc });
      f.attrs = attrs;
      return f;
    };
    this.fields = [];
    const items = add("items", "Vec<nsh_base::SelectItem>", "Its items (value, title, disabled, group).", ["#[prop(default)]"]);
    add("renderItem", "Option<Renderer<SharedString>>", "Custom row content keyed by value, including icons. The title names the choice.");
    const value = add("value", "Option<SharedString>", "The chosen item's value (controlled; `defaultValue` without it).");
    const dflt = add("defaultValue", "Option<SharedString>", "The chosen item's value at first, uncontrolled.");
    const open = add("open", "Option<bool>", "Open (controlled; `defaultOpen` without it).");
    const dopen = add("defaultOpen", "bool", "Open at first, uncontrolled.", ["#[prop(default)]"]);
    const placeholder = add("placeholder", "Option<SharedString>", "What the trigger shows while nothing is chosen.");
    const disabled = add("disabled", "bool", "No presses, shown disabled.", ["#[prop(default)]"]);
    const invalid = add("invalid", "bool", "The app's checks reject it (agentui's `aria-invalid`).", ["#[prop(default)]"]);
    const label = add("accessibilityLabel", "Option<SharedString>", "What screen readers call it (else the text of the Label naming it).");
    const id = add("id", "Option<SharedString>", "Its id, which a Label's `htmlFor` names (HTML's `id`).");
    // The trigger's size: SelectTrigger's `size` (`data-size`).
    const trig = this.partEl("trigger");
    const sizeProp = this.part("trigger")?.props.find((p) => p.name === "size");
    const saved = this.c;
    this.c = { ...this.c, name: this.c.name };
    const sizeEnum = sizeProp ? this.enumFor(sizeProp) : undefined;
    this.c = saved;
    if (sizeEnum && sizeProp) this.fields.push({ tsName: "size", field: "size", rust: `Prop<${sizeEnum.name}>`, inner: sizeEnum.name, doc: `agentui's SelectTrigger's \`size\` (default \`${sizeProp.default}\`).`, attrs: ["#[prop(default)]"], kind: "enum", enumName: sizeEnum.name });
    for (const [n, doc, args] of [["Change", "Another item was chosen (`onChange`).", { name: "value", rust: "Option<SharedString>" }], ["OpenChange", "It opened or closed (`onOpenChange`).", { name: "open", rust: "bool" }]] as const) {
      if (!this.events.some((e) => e.name === n)) this.events.push({ name: n, doc, args });
    }
    this.prelude.push(
      "let open_own = crate::popup::control_open(props.open, props.default_open);",
      `let value_own = signal(untracked(|| props.${dflt.field}.get()));`,
      `let value = computed(move || props.${value.field}.get().or_else(|| value_own.get()));`,
      "let trigger = element_ref();",
      `let labelled = crate::label::control(move || props.${id.field}.get(), move || props.${disabled.field}.get(), move || trigger.focus());`,
      `let title = computed(move || { let v = value.get()?; props.${items.field}.with(|items| items.iter().find(|i| i.value == v).map(|i| i.title.clone())) });`,
    );
    // The trigger: its classes; the placeholder's ink while nothing is chosen; the value's classes on its text.
    const parts: StylePart[] = [];
    const variants: VariantCall[] = [];
    const tokens = classLits(trig?.attrs.find((a) => a.form === "class")?.class);
    this.dataAttrs = new Map(trig?.attrs.filter((a) => a.form === "data" && a.value && /^\w+$/.test(a.value)).map((a) => [a.name, a.value!]) ?? []);
    const valueCls: string[] = [];
    // shadcn's base layer: the body's text color, under the placeholder's.
    if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, parts);
    for (const t of tokens) {
      const v = t.match(/^\*:data-\[slot=[\w-]+-value\]:(.+)$/);
      if (v) valueCls.push(v[1]);
      else if (t.startsWith("data-placeholder:")) this.token(t.slice("data-placeholder:".length), undefined, parts, "title.get().is_none()");
      else this.token(t, undefined, parts);
    }
    this.dataAttrs = new Map();
    const vp: StylePart[] = [];
    for (const t of ["flex-1", "min-w-0", ...valueCls.filter((t) => !/^(flex|items-|gap-)/.test(t))]) this.token(t, undefined, vp);
    const icon = this.findEl(trig, (e) => !!this.t.element(e.module, e.tag)?.iconAttr);
    const iconEl = icon ? this.element(icon, false) : "";
    const ph = JSON.stringify("");
    const trigger = `view().element_ref(&trigger)${styleChain(parts, variants, this.writer)}
      .when_some(joined, |v, part| v.style_with(move |s| part.corners(s)))
      .child(nsh_core::prelude::text(move || title.get().or_else(|| props.${placeholder.field}.get()).unwrap_or_else(|| ${ph}.into()))${styleChain(vp, [], this.writer)}.when(joined.is_some(), |v| v.flex_auto()))${iconEl ? `.child(${iconEl})` : ""}`;
    // The popup, the list, the rows and a group's header: class strings for nsh-base's parts.
    const popup = this.findEl(this.part("content")?.returns[0]?.jsx, (e) => /\.Popup$/.test(e.tag));
    const list = this.findEl(this.part("content")?.returns[0]?.jsx, (e) => /\.List$/.test(e.tag));
    const popupCls = this.nshClasses(classLits(popup?.attrs.find((a) => a.form === "class")?.class).filter((t) => !/^(origin-|max-h-|w-\(|data-\[|data-(open|closed)|motion-|isolate|relative|z-)/.test(t))).join(" ");
    const listCls = this.nshClasses(classLits(list?.attrs.find((a) => a.form === "class")?.class).map((t) => t.replace(/^has-\[>\[data-slot=[\w-]+-item\]\]:/, "")).filter((t) => !/^(overflow-|overscroll-|min-h-0|flex-1)/.test(t))).join(" ");
    const item = this.partEl("item");
    const itemPhone: string[] = [];
    const itemBase = this.nshClasses([...classLits(item?.attrs.find((a) => a.form === "class")?.class)].map((t) => t.replace(/^data-disabled:/, "disabled:")).filter((t) => !/^(relative|w-full|cursor-|outline-|select-)/.test(t)), "", itemPhone);
    const groupCls = this.nshClasses(classLits(this.partEl("label")?.attrs.find((a) => a.form === "class")?.class)).join(" ");
    // A row: its title (ItemText's classes) and, while it is the chosen one, the indicator.
    const itemText = this.findEl(item, (e) => /\.ItemText$/.test(e.tag));
    const tp: StylePart[] = [];
    for (const t of classLits(itemText?.attrs.find((a) => a.form === "class")?.class).filter((t) => !/^(flex|gap-.*|wrap-.*)$/.test(t))) this.token(t, undefined, tp);
    const ind = this.findEl(item, (e) => /\.ItemIndicator$/.test(e.tag));
    const indSpan = ind?.attrs.find((a) => a.form === "render")?.jsx;
    const ip: StylePart[] = [];
    for (const t of classLits(indSpan?.k === "el" ? indSpan.attrs.find((a) => a.form === "class")?.class : undefined).filter((t) => !/^(pointer-events-|flex$)/.test(t))) this.token(t, undefined, ip);
    const tick = this.findEl(ind, (e) => !!this.t.element(e.module, e.tag)?.iconAttr);
    const tickEl = tick ? this.element(tick, false) : "";
    const itemContent = `match props.render_item.get() {
      Some(render) => render.render(format!("item:{}", e.value), e.value.clone()).min_w_0().flex_1().into_element(),
      None => nsh_core::prelude::text(e.title.clone())${styleChain(tp, [], this.writer)}.into_element(),
    }`;
    const row = `view().flex_row().items_center().gap_2().flex_1().min_w_0().child(${itemContent})${tickEl ? `.child(when(move || value.get().as_deref() == Some(v.as_str()), move || view()${styleChain(ip, [], this.writer)}.items_center().justify_center().child(${tickEl})))` : ""}`;
    // SelectContent's side and offset (its defaults), never over the trigger (`alignItemWithTrigger`).
    const content = this.part("content");
    const off = Number(content?.props.find((p) => p.name === "sideOffset")?.default ?? 0);
    return [
      "nsh_base::select()",
      ".when(joined.is_some(), |v| v.flex_shrink_0())",
      `.items(props.${items.field})`,
      `.value(move || nsh_base::SelectValue::Controlled(value.get()))`,
      `.open(props.${open.field})`,
      `.default_open(props.${dopen.field})`,
      `.placeholder(props.${placeholder.field})`,
      `.disabled(props.${disabled.field})`,
      `.accessibility_label(move || props.${label.field}.get().or_else(|| labelled.get()))`,
      `.cover(Some(${content?.props.find((p) => p.name === "alignItemWithTrigger")?.default ?? "false"}))`,
      `.offset(px(${off.toFixed(1)}))`,
      popupCls ? `.popup_class(Some(SharedString::from(${this.classConst("POPUP_CLASS", "The popup's classes (agentui's SelectContent's).", popupCls)})))` : "",
      listCls ? `.list_class(Some(SharedString::from(${JSON.stringify(listCls)})))` : "",
      itemBase.length ? `.item_class(Some(SharedString::from(${this.idiomClass("ITEM_CLASS", "Each row's classes (agentui's SelectItem's).", itemBase, itemPhone)})))` : "",
      groupCls ? `.group_class(Some(SharedString::from(${JSON.stringify(groupCls)})))` : "",
      `.trigger(${trigger})`,
      `.render_item(move |e: &nsh_base::SelectEntry| { crate::ink::provide_size(16.0); let v = e.value.clone(); ${row} })`,
      `.on_change(move |v: &Option<SharedString>| { value_own.set(v.clone()); cx.emit(${this.c.name}Event::Change(v.clone())) })`,
      `.on_open_change(move |e: &nsh_base::SelectEvent| { if let nsh_base::SelectEvent::OpenChange(open, _) = e { open_own.set(*open); cx.emit(${this.c.name}Event::OpenChange(*open)) } })`,
    ].filter(Boolean).join("\n");
  }

  /** agentui's ScrollArea on nsh's scroll view, the TSX library's single component (`horizontal`,
   * `onScroll`): the root's and the viewport's classes on the scroll view, its built-in bar drawn
   * with ScrollBar's classes per orientation (`data-vertical:`, `data-horizontal:`) and its thumb's
   * (nsh-base's ScrollbarTheme). Host props (`testID`, `role`, `focusable`) reach the scroll view. */
  nativeScroll(): string {
    this.fields = [];
    const horizontal = this.addField({ tsName: "horizontal", rust: "bool", doc: "It scrolls sideways (set when it is made)." });
    horizontal.attrs = ["#[prop(default)]"];
    this.needsChildren = true;
    if (!this.events.some((e) => e.name === "Scroll")) this.events.push({ name: "Scroll", doc: "It moved: its content's offset (`onScroll`).", args: { name: "offset", rust: "Point<Points>" } });
    const parts: StylePart[] = [];
    const root = this.c.returns[0]?.jsx;
    const viewport = this.findEl(root, (e) => /\.Viewport$/.test(e.tag));
    const rootEl = root?.k === "el" ? root : undefined;
    for (const el of [rootEl, viewport]) for (const t of classLits(el?.attrs.find((a) => a.form === "class")?.class)) if (!/\[inherit\]|^size-full$|^outline-/.test(t)) this.token(t, undefined, parts);
    const bar = this.partEl("scrollbar");
    const thumb = this.findEl(this.part("scrollbar")?.returns[0]?.jsx, (e) => /\.Thumb$/.test(e.tag));
    const barTokens = classLits(bar?.attrs.find((a) => a.form === "class")?.class);
    const side = (o: string) => this.nshClasses(barTokens.flatMap((t) => (t.startsWith(`data-${o}:`) ? [t.slice(o.length + 6)] : /^data-(horizontal|vertical):/.test(t) ? [] : [t])).filter((t) => !/^(flex|flex-col|touch-.*|select-.*|h-full)$/.test(t)).map((t) => t.replace(/^border-[tblrxy]-transparent$/, "border-transparent"))).join(" ");
    const thumbCls = this.nshClasses(classLits(thumb?.attrs.find((a) => a.form === "class")?.class).filter((t) => !/^(relative|flex-1)$/.test(t))).join(" ");
    // nsh-base's theme types are non-exhaustive: made from their defaults.
    this.prelude.push(
      `let look = |class: &'static str| { let mut l = nsh_base::ScrollbarLook::default(); l.class = Some(class.into()); l.thumb_class = Some(${JSON.stringify(thumbCls)}.into()); l };`,
      `let mut theme = nsh_base::ScrollbarTheme::default();`,
      `theme.vertical = Some(look(${JSON.stringify(side("vertical"))}));`,
      `theme.horizontal = Some(look(${JSON.stringify(side("horizontal"))}));`,
      "let view = scroll();",
      `let view = if untracked(|| props.${horizontal.field}.get()) { view.horizontal() } else { view };`,
    );
    return `view.scrollbar(theme).on_scroll(move |e: &ScrollEvent| cx.emit(${this.c.name}Event::Scroll(e.offset)))${styleChain(parts, [], this.writer)}.child(props.children)`;
  }

  /** agentui's Drawer (base-ui's Drawer) on nsh-base's sheet (crate::popup::drawer_modal), held
   * (api.json `held: "dialog"`) as Sheet is: the Root's props (`swipeDirection` the side,
   * `snapPoints` the detents, `showSwipeHandle` the grabber, `modal` the backdrop) are this
   * component's with DrawerContent's (`size`); the Popup's look per side, its width at the sides and
   * its height limits from its classes (CSS variables resolved here); DrawerOverlay's tint the
   * backdrop's; DrawerSwipeHandle's bar the grabber's; DrawerPrimitive.Content the view holding the
   * children. Its parts read the side through crate::popup::DrawerPlace (lowering.json
   * `groupReads`). */
  nativeDrawer(): string {
    const size = this.fields.find((f) => f.tsName === "size");
    this.fields = this.fields.filter((f) => f === size);
    this.holdPopup(false);
    const comp = (n: string) => this.file.decls.find((d) => d.kind === "component" && d.name === n) as ComponentIR | undefined;
    const rootProps = comp("Drawer")?.props ?? [];
    const dflt = (n: string, d: string) => {
      const v = rootProps.find((p) => p.name === n)?.default;
      return v === undefined ? d : v.replace(/^"|"$/g, "");
    };
    const dirs = ["down", "up", "left", "right"];
    const dirName = `${this.c.name}SwipeDirection`;
    if (!this.enums.some((e) => e.name === dirName))
      this.enums.push({ name: dirName, doc: "A Drawer's `swipeDirection` (base-ui's): the way a swipe closes it, from the edge it is at.", variants: dirs.map((d) => ({ name: pascal(d), literal: d, doc: `\`"${d}"\`.` })), default: dflt("swipeDirection", "down"), methods: [] });
    const dir = this.addField({ tsName: "swipeDirection", rust: dirName, doc: "The way a swipe closes it (base-ui's `swipeDirection`): at the bottom for `down`." });
    dir.kind = "enum";
    dir.enumName = dirName;
    dir.attrs = ["#[prop(default)]"];
    const snaps = this.addField({ tsName: "snapPoints", rust: "Vec<f32>", doc: "The heights a bottom drawer rests at (base-ui's `snapPoints`): up to 1 a share of the screen, else points." });
    snaps.attrs = ["#[prop(default)]"];
    const handle = this.addField({ tsName: "showSwipeHandle", rust: "bool", doc: "Shows agentui's swipe handle (the grabber) at the top of a bottom drawer." });
    handle.attrs = [dflt("showSwipeHandle", "false") === "true" ? "#[prop(default = true)]" : "#[prop(default)]"];
    const modal = this.addField({ tsName: "modal", rust: "bool", doc: "Over a backdrop that takes presses outside it (base-ui's `modal`; nsh-base's sheet is modal either way)." });
    modal.attrs = [dflt("modal", "true") === "false" ? "#[prop(default)]" : "#[prop(default = true)]"];
    const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on its panel's content.", rename: "testID" });
    const cls = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for its panel, after its own." });
    this.needsChildren = true;
    if (!this.events.some((e) => e.name === "Open")) this.events.push({ name: "Open", doc: "It is shown, its content made: focusing a ref in it here moves the keyboard focus in (base-ui's `initialFocus`)." });
    const lits = (e: (JsxIR & { k: "el" }) | undefined) => {
      const a = e?.attrs.find((x) => x.form === "class");
      return classLits(a?.class);
    };
    const popupEl = this.findEl(this.c.returns[0]?.jsx, (e) => /\.Popup$/.test(e.tag));
    const pop = lits(popupEl);
    // Its look at every side: fill and text (unconditional), corners and border (per direction).
    const base = pop.filter((t) => !t.includes(":") && /^(bg-|text-|shadow)/.test(t));
    const sideOf: Record<string, string> = { down: "Bottom", up: "Top", left: "Left", right: "Right" };
    const arms = dirs.map((d) => {
      const own = pop.flatMap((t) => {
        const m = t.match(new RegExp(`^data-\\[swipe-direction=${d}\\]:((?:rounded|border)(?:-[\\w.]+)*)$`));
        return m ? [m[1]] : [];
      });
      return `Placement::${sideOf[d]} => ${JSON.stringify(this.nshClasses([...base, ...own]).join(" "))},`;
    });
    // Its width at the sides: `[--drawer-content-width:75%]`, on a desktop or a pad `24rem`.
    const width = (sm: boolean) => {
      const m = pop.map((t) => t.match(new RegExp(`^data-\\[swipe-axis=x\\]:${sm ? "sm:" : ""}\\[--drawer-content-width:([\\w.%]+)\\]$`))).find(Boolean);
      return m ? `w-[${m[1]}]` : "";
    };
    const phoneW = width(false);
    const deskW = width(true) || phoneW;
    // How much shorter than the screen it may be (`calc(100dvh-6rem-..)`), and the room it leaves at
    // the top when tall or full (`max(1rem,env(safe-area-inset-top))`).
    const rem = (v: string | undefined, d: number) => (v === undefined ? d : Number(v) * 16);
    const short = rem(pop.join(" ").match(/--drawer-content-max-height:calc\(100dvh-([\d.]+)rem/)?.[1], 96);
    const top = rem(pop.join(" ").match(/max\(([\d.]+)rem,env\(safe-area-inset-top\)\)/)?.[1], 16);
    // The backdrop's tint (as a dialog's), the grabber's bar (the handle's `after:`, along the y axis).
    const overlay = lits(this.findEl(comp("DrawerOverlay")?.returns[0]?.jsx, () => true));
    const tint = overlay.find((t) => /^bg-black\/\d+$/.test(t));
    const backdrop = tint === "bg-black/10" ? "bg-overlay" : tint ?? "bg-overlay";
    const handleToks = lits(this.findEl(comp("DrawerSwipeHandle")?.returns[0]?.jsx, () => true));
    const bar = handleToks.flatMap((t) => {
      const m = t.match(/^(?:group-data-\[swipe-axis=y\]\/drawer-popup:)?after:(.+)$/);
      return m && !/^(block|shrink-0)$/.test(m[1]) ? [m[1]] : [];
    });
    // The handle's own height (`h-3`) with the bar at its foot (`items-end`): the room above the bar.
    const hh = Number(handleToks.map((t) => t.match(/^group-data-\[swipe-axis=y\]\/drawer-popup:h-([\d.]+)$/)?.[1]).find(Boolean) ?? 3) * 4;
    const bh = Number(bar.map((t) => t.match(/^h-([\d.]+)$/)?.[1]).find(Boolean) ?? 1.25) * 4;
    const grabber = this.nshClasses([`mt-[${hh - bh}px]`, "self-center", "shrink-0", ...bar]).join(" ");
    // At the left or right (the x axis): the handle a strip along the inner edge (`w-3 h-full
    // items-center`), its bar (`after:h-24 after:w-1`) at the strip's side next to the content.
    const xHandle = handleToks.flatMap((t) => {
      const m = t.match(/^group-data-\[swipe-axis=x\]\/drawer-popup:([^:]+)$/);
      return m ? [m[1]] : [];
    });
    const xBar = handleToks.flatMap((t) => {
      const m = t.match(/^(?:group-data-\[swipe-axis=x\]\/drawer-popup:)?after:(.+)$/);
      return m && !/^(block|shrink-0)$/.test(m[1]) && !/^(h|w)-/.test(m[1]) === !t.includes("swipe-axis=x") ? [m[1]] : [];
    });
    const sideHandle = this.nshClasses(["shrink-0", ...xHandle]).join(" ");
    const sideBar = this.nshClasses(["shrink-0", ...xBar]).join(" ");
    this.uses.add("crate::style::PartTestId");
    const look = `crate::popup::DrawerLook { panel: |at| match at { ${arms.join(" ")} }, width: (${JSON.stringify(phoneW)}, ${JSON.stringify(deskW)}), short_by: ${short.toFixed(1)}, top_room: ${top.toFixed(1)}, backdrop: if untracked(|| props.${modal.field}.get()) { Some(${JSON.stringify(backdrop)}) } else { None }, grabber: ${JSON.stringify(grabber)}, side_grabber: (${JSON.stringify(sideHandle)}, ${JSON.stringify(sideBar)}) }`;
    const sides = dirs.map((d) => `${dirName}::${pascal(d)} => Placement::${sideOf[d]},`).join(" ");
    const sizeE = size?.enumName ? this.enumNamed(size.enumName) : undefined;
    const heights: Record<string, string> = { default: "Content", tall: "Tall", full: "Full" };
    const height = size && sizeE ? `move || match props.${size.field}.get() { ${sizeE.variants.map((v) => `${sizeE.name}::${v.name} => crate::popup::DrawerHeight::${heights[v.literal] ?? "Content"},`).join(" ")} }` : "|| crate::popup::DrawerHeight::Content";
    const detents = `move || props.${snaps.field}.get().iter().map(|&p| if p <= 1.0 { nsh_core::SheetDetent::Fraction(nsh_core::geometry::Percentage(p)) } else { nsh_core::SheetDetent::Height(px(p)) }).collect()`;
    // DrawerPrimitive.Content: what holds the children, filling the panel under the grabber.
    const content = `move || view().popup_modal().part_test_id(props.${tid.field}).flex_1().min_h_0().flex_col().overflow_hidden().child(props.children).into_element()`;
    this.uses.add("crate::popup::PopupParts");
    this.prelude.push(
      `let look = ${look};`,
      `let side = move || match props.${dir.field}.get() { ${sides} };`,
      `let height = ${height};`,
      `let detents = ${detents};`,
      `let content = ${content};`,
    );
    return `view().child(crate::popup::held_trigger(popup, props.trigger, false)).child(crate::popup::drawer_modal(Some(popup), look, side, height, detents, move || props.${handle.field}.get(), props.${cls.field}, move || cx.emit(${this.c.name}Event::Open), content))`;
  }

  /** agentui's ResizablePanelGroup (react-resizable-panels' Group) on nsh-base's panel group, which
   * makes the handles between its panels itself: ResizableHandle is not a component, its classes are
   * the group's handle (its fill the indicator's, a hairline nsh-base draws along the boundary) and
   * its `withHandle` grip the handles' thumb (nsh-base turns it a quarter on a horizontal boundary,
   * as agentui's `rotate-90`); its `aria-label` is `handleAccessibilityLabel`. The group's own
   * classes are its layout, nsh-base's (it fills its parent along `orientation`). */
  nativeResizable(): string {
    this.fields = [];
    const comp = (n: string) => this.file.decls.find((d) => d.kind === "component" && d.name === n) as ComponentIR | undefined;
    const lits = (e: (JsxIR & { k: "el" }) | undefined) => classLits(e?.attrs.find((a) => a.form === "class")?.class);
    const handleEl = this.findEl(comp("ResizableHandle")?.returns[0]?.jsx, () => true);
    const handle = lits(handleEl);
    const grip = lits(this.findEl(handleEl?.children.find((c) => c.k === "expr") as JsxIR | undefined, () => true));
    const indicator = this.nshClasses(handle.filter((t) => /^bg-/.test(t)));
    const thumb = this.nshClasses(grip.filter((t) => !/^(z-\d+|flex|shrink-0)$/.test(t)));
    const oName = `${this.c.name}Orientation`;
    if (!this.enums.some((e) => e.name === oName))
      this.enums.push({ name: oName, doc: "A ResizablePanelGroup's `orientation`: the panels side by side, or one above the other.", variants: ["horizontal", "vertical"].map((d) => ({ name: pascal(d), literal: d, doc: `\`"${d}"\`.` })), default: "horizontal", methods: [] });
    const o = this.addField({ tsName: "orientation", rust: oName, doc: "How its panels are laid out and resized (react-resizable-panels' `orientation`)." });
    o.kind = "enum";
    o.enumName = oName;
    o.attrs = ["#[prop(default)]"];
    const withHandle = this.addField({ tsName: "withHandle", rust: "bool", doc: "Its handles show agentui's grip (ResizableHandle's `withHandle`)." });
    withHandle.attrs = ["#[prop(default)]"];
    const label = this.addField({ tsName: "handleAccessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call its handles (ResizableHandle's `aria-label`): what they resize." });
    const disabled = this.addField({ tsName: "disabled", rust: "bool", doc: "No drags (react-resizable-panels' `disabled`)." });
    disabled.attrs = ["#[prop(default)]"];
    // Its panels, made where nsh-base's group places them (they find it): lazy, as its children are.
    this.fields.push({ tsName: "children", field: "children", rust: "Prop<Children>", inner: "Children", doc: "Its ResizablePanels, made where it places them.", attrs: ["#[prop(lazy)]"], kind: "value" });
    if (!this.events.some((e) => e.name === "Resize")) this.events.push({ name: "Resize", doc: "A drag ended and moved a handle: every visible panel's size along the axis, in points.", args: { name: "sizes", rust: "Vec<Points>" } });
    const ind = this.classConst("HANDLE", "ResizableHandle's fill: nsh-base's indicator, a hairline along the boundary.", indicator.join(" "));
    const th = this.classConst("THUMB", "ResizableHandle's `withHandle` grip: nsh-base's thumb (turned a quarter on a horizontal boundary).", thumb.join(" "));
    return [
      "crate::shell::resize::group(&props, cx)",
      `.disabled(props.${disabled.field})`,
      `.handle_class(Some(SharedString::from(${ind})))`,
      `.handle_thumb_class(move || props.${withHandle.field}.get().then(|| SharedString::from(${th})))`,
      `.handle_accessibility_label(props.${label.field})`,
      `.on_resize(move |sizes: &Vec<Points>| cx.emit(${this.c.name}Event::Resize(sizes.clone())))`,
      ".child(props.children)",
    ].join("");
  }

  /** agentui's ResizablePanel (react-resizable-panels' Panel) on nsh-base's panel: its sizes in
   * points (the library's number form), `defaultSize` the size it starts at and `minSize` 0 unless
   * given, as the library's. */
  nativeResizablePanel(): string {
    this.fields = [];
    this.addField({ tsName: "defaultSize", rust: "Option<f32>", doc: "The size it starts at along its group's axis, in points (react-resizable-panels' number form); without one it shares what the others leave." });
    const min = this.addField({ tsName: "minSize", rust: "f32", doc: "The smallest it gets, in points." });
    min.attrs = ["#[prop(default)]"];
    this.addField({ tsName: "maxSize", rust: "Option<f32>", doc: "The largest it gets, in points." });
    for (const size of ["default", "min", "max"]) {
      this.addField({ tsName: `${size}SizePercent`, rust: "Option<f32>", doc: `The ${size} size as a percentage of the group, overriding points.` });
    }
    this.needsChildren = true;
    if (!this.events.some((e) => e.name === "Resize")) this.events.push({ name: "Resize", doc: "A drag of its group's handle ended and changed its size, in points.", args: { name: "size", rust: "Points" } });
    return "crate::shell::resize::panel(props, cx)";
  }

  /** agentui's InputOTP on nsh-base's OTP input, the TSX library's single component (`length`,
   * `groups`, `value`, `defaultValue`, `disabled`, `masked`, `invalid`, `Change`, `Complete`): nsh-base
   * makes the cells and their groups, so InputOTPGroup's, InputOTPSlot's and the slot's caret's
   * classes are its group, cell and caret class strings (`data-[active=true]:` its `focus:` cell,
   * `aria-invalid:` the `invalid` prop, a second constant); InputOTPSeparator's place between groups
   * is the gap its icon takes (nsh-base draws nothing between groups). */
  nativeOtp(): string {
    this.fields = [];
    const len = this.addField({ tsName: "length", rust: "u32", doc: "How many characters the code has (agentui's `maxLength`): one cell each." });
    len.attrs = ["#[prop(default = 6)]"];
    const groups = this.addField({ tsName: "groups", rust: "u32", doc: "How many groups the cells are split into (agentui's InputOTPGroups), as evenly as they go." });
    groups.attrs = ["#[prop(default = 1)]"];
    const value = this.addField({ tsName: "value", rust: "Option<SharedString>", doc: "The code (controlled); `defaultValue` without it." });
    const dflt = this.addField({ tsName: "defaultValue", rust: "Option<SharedString>", doc: "The code at first, uncontrolled." });
    const dis = this.addField({ tsName: "disabled", rust: "bool", doc: "No focus and no editing, shown disabled." });
    dis.attrs = ["#[prop(default)]"];
    const masked = this.addField({ tsName: "masked", rust: "bool", doc: "Filled cells show a bullet, a secure field (nsh-base's)." });
    masked.attrs = ["#[prop(default)]"];
    const invalid = this.addField({ tsName: "invalid", rust: "bool", doc: "agentui's `aria-invalid` on its slots: the destructive border and ring." });
    invalid.attrs = ["#[prop(default)]"];
    const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call it (else the Label naming it)." });
    const id = this.addField({ tsName: "id", rust: "Option<SharedString>", doc: "Its id, which a Label's `htmlFor` names." });
    if (!this.events.some((e) => e.name === "Change")) this.events.push({ name: "Change", doc: "The user changed the code (`onChange`).", args: { name: "value", rust: "SharedString" } });
    if (!this.events.some((e) => e.name === "Complete")) this.events.push({ name: "Complete", doc: "The user's change filled the last cell (`onComplete`): the code.", args: { name: "value", rust: "SharedString" } });
    const comp = (n: string) => this.file.decls.find((d) => d.kind === "component" && d.name === n) as ComponentIR | undefined;
    const rootEl = (n: string) => {
      const r = comp(n)?.returns[0]?.jsx;
      return r && r.k === "el" ? r : undefined;
    };
    const lits = (e: (JsxIR & { k: "el" }) | undefined) => classLits(e?.attrs.find((a) => a.form === "class")?.class);
    // The classes under `aria-invalid:` (`has-aria-invalid:`) when invalid, dropped otherwise.
    const resolve = (tokens: string[], inv: boolean) =>
      tokens.flatMap((t) => {
        const m = t.match(/^((?:dark:)?)(?:has-)?aria-invalid:(.*)$/) ?? t.match(/^((?:dark:)?(?:data-\[active=true\]:)?)aria-invalid:(.*)$/);
        if (m) return inv ? [`${m[1]}${m[2]}`] : [];
        return [t.replace(/(^|:)data-\[active=true\]:/, "$1focus:").replace(/^data-\[active=true\]:/, "focus:")];
      });
    // CSS's `flex` lays the group's slots out in a row; nsh's views are columns unless told (the
    // cells are the group's own children, no region between).
    const group = lits(rootEl("InputOTPGroup")).map((t) => (/^(inline-)?flex$/.test(t) ? "flex-row" : t));
    const slot = lits(rootEl("InputOTPSlot")).filter((t) => !/z-\d+$/.test(t));
    const caret = this.findEl(rootEl("InputOTPSlot"), (e) => lits(e).some((t) => /^w-px$|^h-\d/.test(t)) && lits(e).some((t) => /^bg-/.test(t)));
    const caretCls = this.nshClasses(lits(caret).filter((t) => !/^(animate-|duration-)/.test(t))).join(" ");
    const cls = (tokens: string[]) => this.nshClasses(tokens.map((t) => t.replace(/data-\[active=true\]:/g, "focus:"))).join(" ");
    const cellOk = this.classConst("CELL", "InputOTPSlot's classes: nsh-base's cell (its active state `focus:`).", cls(resolve(slot, false)));
    const cellBad = this.classConst("CELL_INVALID", "InputOTPSlot's classes while invalid.", cls(resolve(slot, true)));
    const groupOk = this.classConst("GROUP", "InputOTPGroup's classes: nsh-base's group.", cls(resolve(group, false)));
    const groupBad = this.classConst("GROUP_INVALID", "InputOTPGroup's classes while invalid.", cls(resolve(group, true)));
    const caretC = this.classConst("CARET", "The slot's fake caret: nsh-base's caret (it blinks).", caretCls);
    // The root: InputOTP's container classes, and the separator's icon (16pt) between groups.
    const parts: StylePart[] = [];
    const root = this.findEl(this.c.returns[0]?.jsx, () => true);
    const container = root?.attrs.find((a) => a.name === "containerClassName");
    const outer: StylePart[] = [];
    const sepsDrawn = !!rootEl("InputOTPSeparator");
    // With the separators drawn beside it, the input's disabled look is the view holding both's.
    // `containerClassName={cn("..", containerClassName)}`: a prop the front end keeps as an
    // expression; its literal classes.
    const containerLits = container?.class ? classLits(container.class) : [...(container?.value ?? "").matchAll(/"([^"]*)"/g)].flatMap((m) => m[1].split(/\s+/).filter(Boolean));
    for (const t of containerLits) {
      if (/^cn-/.test(t)) continue;
      if (sepsDrawn && /^has-disabled:/.test(t)) this.token(t.replace(/^has-disabled:/, ""), undefined, outer, `props.${dis.field}.get()`);
      else this.token(t.replace(/^has-disabled:/, "disabled:"), undefined, parts);
    }
    // InputOTPSeparator between groups: nsh-base leaves room for it (the root's gap, the icon's
    // size) and draws nothing there, so its icon is drawn over that room, at the place it would
    // take between groups of slots whose size the slot's classes give.
    const sep = rootEl("InputOTPSeparator");
    const sepIcon = this.findEl(sep, (e) => e.attrs.some((a) => a.name === "icon"));
    const sepName = this.t.iconName?.(sepIcon?.attrs.find((a) => a.name === "icon")?.value ?? "");
    const stroke = sepIcon?.attrs.find((a) => a.name === "strokeWidth")?.value;
    const sepStep = Number(lits(sep).map((t) => t.match(/:size-([\d.]+)$/)?.[1]).find(Boolean) ?? 4);
    const cellStep = Number(slot.map((t) => t.match(/^size-([\d.]+)$/)?.[1]).find(Boolean) ?? 8);
    this.token(`gap-${sepStep}`, undefined, parts);
    let seps = "";
    let tidCall = "";
    if (sepName) {
      // The view holding the input and its separators is not the input: the caller's test id goes
      // to the input, whose value and state tests read.
      const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on the input.", rename: "testID" });
      this.uses.add("crate::style::PartTestId");
      tidCall = `.part_test_id(props.${tid.field})`;
      const img = stroke ? `image(super::icon::stroked_uri(${sepName}, ${JSON.stringify(stroke)})).tint_color(color::foreground)` : `super::icon::glyph(|| ${sepName}, None)`;
      if (stroke) this.uses.add("crate::theme::color");
      const [cell, gap] = [cellStep * 4, sepStep * 4];
      seps = `.child(dynamic(move || { let len = props.${len.field}.get() as usize; let per = len.div_ceil((props.${groups.field}.get() as usize).clamp(1, len.max(1))).max(1); (1..len.div_ceil(per)).map(|g| view().absolute().top_0().bottom_0().w(px(${gap.toFixed(1)})).items_center().justify_center().left(px((g * per) as f32 * ${cell.toFixed(1)} + (g - 1) as f32 * ${gap.toFixed(1)})).child(${img}.size(px(${gap.toFixed(1)})).accessible(false))).collect::<Vec<_>>() }))`;
    }
    this.prelude.push(`let labelled = crate::label::control(move || props.${id.field}.get(), move || props.${dis.field}.get(), || {});`);
    return [
      seps ? `view().relative()${styleChain(outer, [], this.writer)}.child(nsh_base::otp_input()` : "nsh_base::otp_input()",
      `.length(props.${len.field}).groups(props.${groups.field}).value(props.${value.field}).default_value(props.${dflt.field}).disabled(props.${dis.field}).masked(props.${masked.field})`,
      `.accessibility_label(move || props.${label.field}.get().or_else(|| labelled.get()))`,
      `.cell_class(move || Some(SharedString::from(if props.${invalid.field}.get() { ${cellBad} } else { ${cellOk} })))`,
      `.group_class(move || Some(SharedString::from(if props.${invalid.field}.get() { ${groupBad} } else { ${groupOk} })))`,
      `.caret_class(Some(SharedString::from(${caretC})))`,
      `.on_change(move |v: &SharedString| cx.emit(${this.c.name}Event::Change(v.clone())))`,
      `.on_complete(move |e: &nsh_base::OtpInputCompleteEvent| cx.emit(${this.c.name}Event::Complete(e.value.clone())))`,
      styleChain(parts, [], this.writer),
      tidCall,
      seps ? `)${seps}` : "",
    ].join("");
  }

  /** agentui's NativeSelect (an HTML `<select>`, the platform's own list) on nsh-base's select, the
   * TSX library's Select shape (`items`, `value`, `defaultValue`, `placeholder`, `disabled`,
   * `invalid`, `size`, `Change`, `OpenChange`): a Rust component cannot read `<option>` children.
   * The trigger is the `<select>` element's classes (its wrapper's `has-[select:disabled]:` its
   * own `disabled:`, `w-fit` its width) with the chosen title and the wrapper's icon; the list is
   * nsh-base's own, the platform's pop-up list (agentui's options take the system's colors,
   * `bg-[Canvas] text-[CanvasText]`), over the trigger on macOS as the system's pop-up button. */
  nativeNativeSelect(): string {
    const add = (tsName: string, rust: string, doc: string, attrs: string[] = []) => {
      const f = this.addField({ tsName, rust, doc });
      f.attrs = attrs;
      return f;
    };
    this.fields = [];
    const items = add("items", "Vec<nsh_base::SelectItem>", "Its items (value, title, disabled, group): agentui's `<option>`s and `<optgroup>`s.", ["#[prop(default)]"]);
    const value = add("value", "Option<SharedString>", "The chosen item's value (controlled; `defaultValue` without it).");
    const dflt = add("defaultValue", "Option<SharedString>", "The chosen item's value at first, uncontrolled.");
    const placeholder = add("placeholder", "Option<SharedString>", "What the trigger shows while nothing is chosen.");
    const disabled = add("disabled", "bool", "No presses, shown disabled.", ["#[prop(default)]"]);
    const invalid = add("invalid", "bool", "The app's checks reject it (agentui's `aria-invalid`).", ["#[prop(default)]"]);
    const label = add("accessibilityLabel", "Option<SharedString>", "What screen readers call it (else the text of the Label naming it).");
    const id = add("id", "Option<SharedString>", "Its id, which a Label's `htmlFor` names (HTML's `id`).");
    const sizeProp = this.c.props.find((p) => p.name === "size");
    const sizeEnum = sizeProp ? this.enumFor(sizeProp) : undefined;
    if (sizeEnum && sizeProp) this.fields.push({ tsName: "size", field: "size", rust: `Prop<${sizeEnum.name}>`, inner: sizeEnum.name, doc: `agentui's \`size\` (default \`${sizeProp.default}\`).`, attrs: ["#[prop(default)]"], kind: "enum", enumName: sizeEnum.name });
    for (const [n, doc, args] of [["Change", "Another item was chosen (`onChange`).", { name: "value", rust: "Option<SharedString>" }], ["OpenChange", "It opened or closed.", { name: "open", rust: "bool" }]] as const) {
      if (!this.events.some((e) => e.name === n)) this.events.push({ name: n, doc, args });
    }
    this.prelude.push(
      `let value_own = signal(untracked(|| props.${dflt.field}.get()));`,
      `let value = computed(move || props.${value.field}.get().or_else(|| value_own.get()));`,
      "let trigger = element_ref();",
      `let labelled = crate::label::control(move || props.${id.field}.get(), move || props.${disabled.field}.get(), move || trigger.focus());`,
      `let title = computed(move || { let v = value.get()?; props.${items.field}.with(|items| items.iter().find(|i| i.value == v).map(|i| i.title.clone())) });`,
    );
    const root = this.c.returns[0]?.jsx;
    const wrap = root && root.k === "el" ? root : undefined;
    const sel = this.findEl(root, (e) => e.tagKind === "host" && e.tag === "select");
    const parts: StylePart[] = [];
    this.dataAttrs = new Map(sel?.attrs.filter((a) => a.form === "data" && a.value && /^\w+$/.test(a.value)).map((a) => [a.name, a.value!]) ?? []);
    if (this.t.baseTextColor) this.token(`text-${this.t.baseTextColor}`, undefined, parts);
    for (const t of classLits(wrap?.attrs.find((a) => a.form === "class")?.class)) {
      if (/^(group\/|relative$)/.test(t)) continue;
      this.token(t.replace(/^has-\[select:disabled\]:/, "disabled:"), undefined, parts);
    }
    for (const t of classLits(sel?.attrs.find((a) => a.form === "class")?.class)) {
      if (/^(w-full|appearance-none|select-none|transition-colors|\[&::selection\]:.*|placeholder:.*|disabled:(pointer-events-none|cursor-.*))$/.test(t)) continue;
      this.token(t, undefined, parts);
    }
    this.dataAttrs = new Map();
    // The placeholder's ink while nothing is chosen (agentui's `placeholder:` on the select).
    const ph: StylePart[] = [];
    for (const t of classLits(sel?.attrs.find((a) => a.form === "class")?.class)) if (t.startsWith("placeholder:")) this.token(t.slice("placeholder:".length), undefined, ph, "title.get().is_none()");
    const icon = this.findEl(root, (e) => !!this.t.element(e.module, e.tag)?.iconAttr);
    const iconEl = icon ? this.element(icon, false) : "";
    const trig = `view().element_ref(&trigger).flex_row().items_center()${styleChain(parts, [], this.writer)}.child(nsh_core::prelude::text(move || title.get().or_else(|| props.${placeholder.field}.get()).unwrap_or_default()).flex_1().min_w_0().number_of_lines(1)${styleChain(ph, [], this.writer)})${iconEl ? `.child(${iconEl})` : ""}`;
    return [
      "nsh_base::select()",
      `.items(props.${items.field})`,
      `.value(move || nsh_base::SelectValue::Controlled(value.get()))`,
      `.placeholder(props.${placeholder.field})`,
      `.disabled(props.${disabled.field})`,
      `.accessibility_label(move || props.${label.field}.get().or_else(|| labelled.get()))`,
      `.trigger(${trig})`,
      `.on_change(move |v: &Option<SharedString>| { value_own.set(v.clone()); cx.emit(${this.c.name}Event::Change(v.clone())) })`,
      `.on_open_change(move |e: &nsh_base::SelectEvent| { if let nsh_base::SelectEvent::OpenChange(open, _) = e { cx.emit(${this.c.name}Event::OpenChange(*open)) } })`,
    ].join("\n");
  }

  /** agentui's Slider on nsh-base's slider: base-ui's values as a list (one number per thumb; two
   * is a range, nsh-base's two thumbs), controlled or its own, `ValueChange` and `ValueCommitted`
   * (base-ui's onValueChange, onValueCommitted); the Control's, Track's, Indicator's and Thumb's
   * classes are nsh-base's track's, indicator's (its rail), range's and thumb's, per orientation
   * (`data-horizontal:`/`data-vertical:` resolved, `data-disabled:` its `disabled:`). */
  nativeSlider(): string {
    this.fields = [];
    const value = this.addField({ tsName: "value", rust: "Option<Vec<f64>>", doc: "The values (controlled), one per thumb: two make a range; `defaultValue` without it." });
    const dflt = this.addField({ tsName: "defaultValue", rust: "Vec<f64>", doc: "The values at first, uncontrolled (default: one thumb at `min`)." });
    dflt.attrs = ["#[prop(default)]"];
    const min = this.addField({ tsName: "min", rust: "f64", doc: "The smallest value (default 0)." });
    min.attrs = ["#[prop(default = 0.0)]"];
    const max = this.addField({ tsName: "max", rust: "f64", doc: "The largest value (default 100)." });
    max.attrs = ["#[prop(default = 100.0)]"];
    const step = this.addField({ tsName: "step", rust: "f64", doc: "The step values snap to (default 1)." });
    step.attrs = ["#[prop(default = 1.0)]"];
    const dis = this.addField({ tsName: "disabled", rust: "bool", doc: "No changes, shown disabled." });
    dis.attrs = ["#[prop(default)]"];
    const ori = this.addField({ tsName: "orientation", rust: `${this.c.name}Orientation`, doc: "Its direction (default `\"horizontal\"`), read when it is made." });
    ori.attrs = ["#[prop(default)]"];
    ori.enumName = `${this.c.name}Orientation`;
    if (!this.enums.some((e) => e.name === ori.enumName)) this.enums.push({ name: ori.enumName, doc: `A ${this.c.name}'s \`orientation\` (base-ui's).`, variants: [{ name: "Horizontal", literal: "horizontal", doc: "`\"horizontal\"`." }, { name: "Vertical", literal: "vertical", doc: "`\"vertical\"`." }], default: "Horizontal", methods: [] });
    const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call the thumb (a range's end), agentui's `aria-label`." });
    // Named by a Label's `htmlFor` (its `id`) or the Field around it (crate::label).
    const id = this.addField({ tsName: "id", rust: "Option<SharedString>", doc: "Its id, which a Label's `htmlFor` names." });
    const start = this.addField({ tsName: "startAccessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call a range's start thumb (nsh-base's; default `accessibilityLabel`)." });
    for (const [name, doc] of [["ValueChange", "The values changed (`onValueChange`), as often as they do during a drag."], ["ValueCommitted", "A change ended (`onValueCommitted`): the values it ended at."]]) {
      if (!this.events.some((e) => e.name === name)) this.events.push({ name, doc, args: { name: "value", rust: "Vec<f64>" } });
    }
    const root = this.c.returns[0]?.jsx;
    const el = (tag: RegExp) => this.findEl(root, (e) => tag.test(e.tag));
    const tokens = (e: (JsxIR & { k: "el" }) | undefined) => classLits(e?.attrs.find((a) => a.form === "class")?.class);
    // A part's classes for one orientation, as nsh-base's part class string.
    const part = (e: (JsxIR & { k: "el" }) | undefined, o: "horizontal" | "vertical", drop: RegExp) =>
      this.nshClasses(
        tokens(e)
          .flatMap((t) => {
            const m = t.match(/^data-(horizontal|vertical):(.+)$/);
            if (m) return m[1] === o && !(o === "vertical" && m[2] === "h-full" && e === control) ? [m[2]] : [];
            return [t.replace(/^data-disabled:/, "disabled:")];
          })
          .filter((t) => !drop.test(t) && !/^(after|before):/.test(t)),
      ).join(" ");
    const control = el(/\.Control$/);
    const track = el(/\.Track$/);
    const ind = el(/\.Indicator$/);
    const thumb = el(/\.Thumb$/);
    const layout = /^(relative|absolute|block|touch-none|select-none|overflow-hidden|grow|transition-.*|focus-visible:outline-hidden)$/;
    const consts: string[] = [];
    for (const o of ["horizontal", "vertical"] as const) {
      const O = o === "horizontal" ? "H" : "V";
      consts.push(
        this.classConst(`TRACK_${O}`, `The Control's classes, ${o}: nsh-base's track.`, part(control, o, layout)),
        this.classConst(`RAIL_${O}`, `The Track's classes, ${o}: nsh-base's indicator (the rail).`, part(track, o, layout)),
        this.classConst(`RANGE_${O}`, `The Indicator's classes, ${o}: nsh-base's range.`, part(ind, o, layout)),
      );
    }
    const thumbCls = this.classConst("THUMB", "The Thumb's classes: nsh-base's thumb.", part(thumb, "horizontal", layout));
    this.prelude.push(
      `let own = signal(untracked(|| props.${dflt.field}.get()));`,
      `let vertical = untracked(|| props.${ori.field}.get()) == ${ori.enumName}::Vertical;`,
      `let labelled = crate::label::control(move || props.${id.field}.get(), move || props.${dis.field}.get(), || {});`,
      `let to_list = |v: &nsh_base::SliderValue| match *v { nsh_base::SliderValue::Single(a) => vec![a], nsh_base::SliderValue::Range(a, b) => vec![a, b] };`,
    );
    const pick = (n: string) => `if vertical { Some(SharedString::from(${consts.find((c) => c.includes(`${n}_V`))})) } else { Some(SharedString::from(${consts.find((c) => c.includes(`${n}_H`))})) }`;
    return [
      "nsh_base::slider()",
      `.value(move || { let v = props.${value.field}.get().unwrap_or_else(|| own.get()); Some(match v.as_slice() { [a, b, ..] => nsh_base::SliderValue::Range(*a, *b), [a] => nsh_base::SliderValue::Single(*a), [] => nsh_base::SliderValue::Single(props.${min.field}.get()) }) })`,
      `.min(props.${min.field}).max(props.${max.field}).step(props.${step.field}).disabled(props.${dis.field})`,
      `.axis(if vertical { nsh_core::geometry::Axis::Vertical } else { nsh_core::geometry::Axis::Horizontal })`,
      `.accessibility_label(move || props.${label.field}.get().or_else(|| labelled.get())).start_accessibility_label(props.${start.field})`,
      `.track_class(${pick("TRACK")}).indicator_class(${pick("RAIL")}).range_class(${pick("RANGE")}).thumb_class(Some(SharedString::from(${thumbCls})))`,
      `.on_change(move |v: &nsh_base::SliderValue| { let v = to_list(v); own.set(v.clone()); cx.emit(${this.c.name}Event::ValueChange(v)) })`,
      `.on_change_end(move |v: &nsh_base::SliderValue| cx.emit(${this.c.name}Event::ValueCommitted(to_list(v))))`,
      // `data-vertical:h-full`: CSS resolves a percentage height against a parent of auto height to
      // auto (the track's `min-h-40`); nsh's column parents are definite, where it would take the
      // whole height, so a vertical slider is its track's height.
      `.style_with(move |s| if vertical { s } else { s.w_full() })`,
    ].join("");
  }

  /** The context a Progress gives its label and value parts (one per module). */
  progressState(): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}State`;
    this.moduleItems.set(name, `/// What a progress bar gives its label and value: its value (none while unknown) and the text of the label naming it.\n#[derive(Clone, Copy)]\nstruct ${name} {\nvalue: Memo<Option<f64>>,\nlabel: Signal<Option<SharedString>>,\n}`);
    return name;
  }

  /** agentui's Progress on nsh-base's progress, the TSX library's shape (`value`, none while the
   * extent is unknown): the root's classes on a view holding the children (a ProgressLabel, a
   * ProgressValue) and then the bar, whose track and indicator take ProgressTrack's and
   * ProgressIndicator's classes; named by its label unless it has its own name. */
  nativeProgress(): string {
    this.fields = [];
    const value = this.addField({ tsName: "value", rust: "Option<f64>", doc: "How far it is, from 0 to 100; none while the extent is unknown." });
    const label = this.addField({ tsName: "accessibilityLabel", rust: "Option<SharedString>", doc: "What screen readers call the bar (else its ProgressLabel's text)." });
    this.needsChildren = true;
    const st = this.progressState();
    this.prelude.push(
      "let label = signal(None::<SharedString>);",
      `let value = computed(move || props.${value.field}.get().map(|v| v.clamp(0.0, 100.0)));`,
      `provide_context(${st} { value, label });`,
    );
    const parts: StylePart[] = [];
    const root = this.c.returns[0]?.jsx;
    for (const t of classLits(root?.k === "el" ? root.attrs.find((a) => a.form === "class")?.class : undefined)) this.token(t, undefined, parts);
    if (!parts.some((p) => /^flex_(row|col)$/.test(p.lowered.call?.method ?? ""))) this.token("flex-row", undefined, parts);
    const cls = (role: string, drop: RegExp) => this.nshClasses(classLits(this.partEl(role)?.attrs.find((a) => a.form === "class")?.class).filter((t) => !drop.test(t))).join(" ");
    const track = cls("track", /^(relative|flex|items-center|overflow-x-hidden|transition-.*)$/);
    const ind = cls("indicator", /^transition-.*$/);
    return [
      `view()${styleChain(parts, [], this.writer)}`,
      ".child(props.children)",
      `.child(nsh_base::progress().value(move || value.get().unwrap_or(0.0) as f32).indeterminate(move || value.get().is_none()).accessibility_label(move || props.${label.field}.get().or_else(|| label.get()))${track ? `.track_class(Some(SharedString::from(${JSON.stringify(track)})))` : ""}${ind ? `.indicator_class(Some(SharedString::from(${JSON.stringify(ind)})))` : ""}${/\bw-full\b/.test(track) ? ".w_full()" : ""})`,
    ].join("\n");
  }

  /** ProgressLabel (its `text`, which names its bar while shown) and ProgressValue (its bar's value
   * as a percentage, nothing while unknown): texts taking their part's classes. */
  nativeProgressText(isLabel: boolean): string {
    this.fields = [];
    const st = this.progressState();
    const parts: StylePart[] = [];
    const root = this.c.returns[0]?.jsx;
    for (const t of classLits(root?.k === "el" ? root.attrs.find((a) => a.form === "class")?.class : undefined)) if (!/^tabular-nums$/.test(t)) this.token(t, undefined, parts);
    this.prelude.push(`let state = use_context::<${st}>();`);
    if (isLabel) {
      const tx = this.addField({ tsName: "text", rust: "Option<SharedString>", doc: "Its text, which names its progress bar (TSX: string children, through the face)." });
      this.prelude.push(`if let Some(s) = state { effect(move || s.label.set(props.${tx.field}.get())); cleanup(move || { s.label.try_set(None); }); }`);
      return `nsh_core::prelude::text(move || props.${tx.field}.get().unwrap_or_default())${styleChain(parts, [], this.writer)}`;
    }
    return `nsh_core::prelude::text(move || state.and_then(|s| s.value.get()).map(|v| format!("{v}%")).unwrap_or_default())${styleChain(parts, [], this.writer)}`;
  }

  /** The open state a Collapsible gives its trigger and panel (one context per Collapsible). */
  openState(): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}Open`;
    this.moduleItems.set(name, `/// Whether a collapsible is open, and how its trigger toggles it.\n#[derive(Clone, Copy)]\nstruct ${name} {\nopen: Memo<bool>,\ntoggle: Stored<std::rc::Rc<dyn Fn()>>,\n}`);
    return name;
  }

  /** agentui's Collapsible on nsh-base's collapsible: the Root keeps the open state (`open`,
   * `defaultOpen`, `onOpenChange`), its trigger is base-ui's Trigger (a button holding its
   * children, expanded while open, toggling it), its panel nsh-base's collapsible revealed in
   * height while open (agentui's CollapsibleContent opens in height and fades, in motion-size). */
  nativeCollapsible(kind: string): string {
    this.fields = [];
    const st = this.openState();
    this.needsChildren = true;
    if (kind === "collapsible") {
      const open = this.addField({ tsName: "open", rust: "Option<bool>", doc: "Open (controlled; `defaultOpen` without it)." });
      const dflt = this.addField({ tsName: "defaultOpen", rust: "bool", doc: "Open at first, uncontrolled." });
      dflt.attrs = ["#[prop(default)]"];
      if (!this.events.some((e) => e.name === "OpenChange")) this.events.push({ name: "OpenChange", doc: "It opened or closed (`onOpenChange`).", args: { name: "open", rust: "bool" }, react: "onOpenChange" });
      this.prelude.push(
        `let own = signal(untracked(|| props.${dflt.field}.get()));`,
        `let open = computed(move || props.${open.field}.get().unwrap_or_else(|| own.get()));`,
        `provide_context(${st} { open, toggle: stored(std::rc::Rc::new(move || { let next = !open.get_untracked(); own.set(next); cx.emit(${this.c.name}Event::OpenChange(next)) })) });`,
      );
      return "view().child(props.children)";
    }
    this.prelude.push(`let state = use_context::<${st}>();`);
    if (kind === "collapsible-trigger") {
      const dis = this.addField({ tsName: "disabled", rust: "bool", doc: "No presses, shown disabled." });
      dis.attrs = ["#[prop(default)]"];
      return `nsh_base::button().disabled(props.${dis.field}).expanded(move || state.map(|s| s.open.get())).on_press(move || { if let Some(s) = state { let f = s.toggle.with(|f| f.clone()); f() } }).children_each(props.children, move |child, _| -> AnyElement { if child.is_text() { ${this.t.textRun}.child(child).into_element() } else { child.into_element() } })`;
    }
    return `nsh_base::collapsible().open(move || state.is_some_and(|s| s.open.get())).reveal(true).content(view().child(props.children))`;
  }

  /** The element rule of the inline `<svg>` being built. */
  svgRule?: ElementRule;

  /** An inline `<svg>` (a QR code's plate, an icon drawn in place): nsh's `svg` of the same markup,
   * as an `<svg>` in a page draws (its `currentColor` the element's text color). The markup is
   * written from the element and its shape children, an attribute that is an expression formatted
   * in (`viewBox={`0 0 ${side} ${side}`}`, `d={path}`), the whole a binding where any is. Its
   * `width`/`height` are its size; its classes, role and name stay the element's. */
  inlineSvg(j: JsxIR & { k: "el" }): { ctor: string; kept: AttrIR[] } | undefined {
    const svgOnly = (n: string) => !/^(className|class|role|style|key|ref|testID|tabIndex|id)$/.test(n) && !n.startsWith("aria-") && !n.startsWith("data-") && n !== "...";
    // React's camel-case SVG attributes; those SVG itself writes in camel case stay.
    const camel = new Set(["viewBox", "preserveAspectRatio", "gradientUnits", "gradientTransform", "patternUnits", "patternContentUnits", "patternTransform", "clipPathUnits", "maskUnits", "maskContentUnits", "markerWidth", "markerHeight", "refX", "refY", "pathLength", "stdDeviation", "textLength", "lengthAdjust"]);
    const attrName = (n: string) => (camel.has(n) ? n : n.replace(/[A-Z]/g, (c) => `-${c.toLowerCase()}`));
    const esc = (t: string) => t.replace(/&/g, "&amp;").replace(/"/g, "&quot;").replace(/</g, "&lt;").replace(/\{/g, "{{").replace(/\}/g, "}}");
    const args: string[] = [];
    let size: { w?: string; h?: string } = {};
    const tx = new Tx(this.txScope());
    const write = (el: JsxIR, top: boolean): string | undefined => {
      if (el.k === "text") return el.v.trim() ? undefined : "";
      if (el.k !== "el" || el.tagKind !== "host") return undefined;
      let out = `<${el.tag}${top ? ' xmlns=\\"http://www.w3.org/2000/svg\\"' : ""}`;
      for (const a of el.attrs) {
        if (!svgOnly(a.name) || a.form === "spread") {
          if (!top) return undefined;
          continue;
        }
        let v: string;
        if (a.value === undefined) return undefined;
        if (a.str || a.form === "literal") v = esc(a.value);
        else {
          try {
            const x = tx.expr(parse(a.value));
            args.push(x.type === "SharedString" ? x.code : tx.display(x));
            v = "{}";
          } catch (e) {
            if (!(e instanceof Todo)) throw e;
            return undefined;
          }
        }
        if (top && (a.name === "width" || a.name === "height")) {
          const n = Number(a.value);
          const len = a.str || a.form === "literal" ? (Number.isFinite(n) ? `px(${n.toFixed(1)})` : undefined) : (() => {
            try {
              const x = tx.expr(parse(a.value!));
              return `move || px(${x.type === "f32" ? x.code : `(${tx.num(parse(a.value!))}) as f32`})`;
            } catch (e) {
              if (!(e instanceof Todo)) throw e;
              return undefined;
            }
          })();
          if (!len) return undefined;
          size = { ...size, [a.name === "width" ? "w" : "h"]: len };
        }
        out += ` ${attrName(a.name)}=\\"${v}\\"`;
      }
      const kids = el.children.map((c) => write(c, false));
      if (kids.some((k) => k === undefined)) return undefined;
      return kids.join("") ? `${out}>${kids.join("")}</${el.tag}>` : `${out}/>`;
    };
    const markup = write(j, true);
    if (markup === undefined) return undefined;
    this.uses.add("nsh_core::element::ImageSrc");
    const src = args.length ? `move || ImageSrc::svg_markup(&format!("${markup}", ${args.join(", ")}))` : `ImageSrc::svg_markup("${markup.replace(/\{\{/g, "{").replace(/\}\}/g, "}")}")`;
    const ctor = `svg(${src})${size.w ? `.w(${size.w})` : ""}${size.h ? `.h(${size.h})` : ""}`;
    return { ctor, kept: j.attrs.filter((a) => !svgOnly(a.name) || a.form === "spread") };
  }

  /** An element prop's default as an element: a text (`labels.unsupported`), or a self-closing
   * element of attributes that are literals or names (`<HugeiconsIcon icon={XIcon} strokeWidth={2}/>`),
   * lowered as the same tag elsewhere in the file is. */
  slotDefault(src: string): string | undefined {
    let e: ts.Node;
    try {
      e = parse(src);
    } catch {
      return undefined;
    }
    while (ts.isParenthesizedExpression(e)) e = e.expression;
    if (ts.isJsxSelfClosingElement(e)) {
      const tag = e.tagName.getText();
      let like: (JsxIR & { k: "el" }) | undefined;
      const find = (j: unknown): void => {
        if (like || !j || typeof j !== "object") return;
        if (Array.isArray(j)) return j.forEach(find);
        const el = j as JsxIR;
        if (el.k === "el" && el.tag === tag) like = el;
        for (const v of Object.values(j as object)) if (v && typeof v === "object") find(v);
      };
      for (const d of this.file.decls) if (d.kind === "component") find(d.returns);
      if (!like) return undefined;
      const attrs: AttrIR[] = [];
      for (const a of e.attributes.properties) {
        if (!ts.isJsxAttribute(a)) return undefined;
        const name = a.name.getText();
        const init = a.initializer;
        if (init && ts.isStringLiteral(init)) {
          attrs.push(name === "className" ? { name, form: "class", value: init.text, class: { k: "lit", v: init.text }, str: true } : { name, form: "literal", value: init.text, str: true });
          continue;
        }
        const x = init && ts.isJsxExpression(init) ? init.expression : undefined;
        if (!x) return undefined;
        if (ts.isNumericLiteral(x)) attrs.push({ name, form: "literal", value: x.text });
        else if (ts.isIdentifier(x)) attrs.push({ name, form: "static", value: x.text });
        else return undefined;
      }
      const out = this.element({ ...like, attrs, children: [] }, false);
      return out.includes("todo!(") ? undefined : out;
    }
    try {
      const v = new Tx(this.txScope()).exprAs(e as ts.Expression, "SharedString");
      return `nsh_core::prelude::text(${v.code})`;
    } catch (err) {
      if (!(err instanceof Todo)) throw err;
      return undefined;
    }
  }

  /** A caller's composition of a held popup's parts (api.json `held`): the Root (dropped, its name
   * the held component's), its Trigger and its Content. `<Tooltip><TooltipTrigger render={<X/>}>
   * kids</TooltipTrigger><TooltipContent>c</TooltipContent></Tooltip>` is `X` with `kids` holding
   * `.tooltip(tooltip().child(c))`; a menu, popup or dialog is the held component with the Root's
   * and the Content's props, the Content's children, and `.trigger(X)`. A dropped Trigger is its
   * `render` element (base-ui's composition), else a button holding its children. */
  heldComposition(j: JsxIR & { k: "el" }, root: boolean): string | undefined {
    if (j.tagKind !== "component" || !j.module) return undefined;
    const fileOf = (m: string) => `${m.replace(/^@\//, "src/")}.tsx`;
    const api = this.t.api?.(fileOf(j.module));
    const comp = api?.components?.[j.tag];
    if (!comp?.held || !api?.drop?.includes(j.tag)) return undefined;
    const isEl = (c: JsxIR): c is JsxIR & { k: "el" } => c.k === "el";
    const content = j.children.find((c) => isEl(c) && c.module === j.module && c.tag === comp.from) as (JsxIR & { k: "el" }) | undefined;
    const info = this.t.component?.(j.module, j.tag);
    if (!content || !info) return undefined;
    const others = j.children.filter((c) => c !== content && !(c.k === "text" && !c.v.trim()));
    const call = this.componentCall({ ...content, tag: j.tag, attrs: [...j.attrs, ...content.attrs] }, info, root && comp.held !== "hint");
    const trigger = others.length === 1 && isEl(others[0]) ? this.unwrapTrigger(others[0]) : undefined;
    if (comp.held === "hint") {
      if (!trigger) return undefined;
      return `${this.element(trigger, root)}.tooltip(${call})`;
    }
    if (!others.length) return call;
    // Its Trigger and host elements beside it (agentui's sr-only `<output>` saying the value): the
    // held component and those, in a row of their own (an absolute one takes no room or gap, as in
    // the Root's parent).
    const named = others.filter((c) => isEl(c) && c.module === j.module && /Trigger$/.test(c.tag));
    const beside = others.filter((c) => !named.includes(c));
    if (!trigger && named.length === 1 && beside.every((c) => isEl(c) && c.tagKind === "host")) {
      const t = this.unwrapTrigger(named[0] as JsxIR & { k: "el" });
      if (t) {
        // When the trigger already names the value, keep the output's live
        // semantics on the row without drawing or naming a second copy.
        const label = t.attrs.find((a) => a.name === "aria-label")?.value;
        const siblings = beside.filter((b) => !(label && isEl(b) && b.tag === "output"
          && classLits(b.attrs.find((a) => a.form === "class")?.class).includes("sr-only")
          && b.attrs.some((a) => a.name === "aria-label" && a.value === label)));
        const live = siblings.length < beside.length ? ".accessibility_live_region(|| nsh_core::LiveRegion::Polite)" : "";
        return `view().flex_row().items_center()${live}.child(${call}.trigger(${this.element(t, false)}))${siblings.map((b) => `.child(${this.element(b, false)})`).join("")}`;
      }
    }
    if (!trigger) return this.todo(`a ${j.tag}'s trigger of more than one element`, `<${j.tag} …>`);
    return `${call}.trigger(${this.element(trigger, false)})`;
  }

  /** A held popup's dropped Trigger part (`TooltipTrigger`, `DropdownMenuTrigger`) as the element
   * it renders: its `render` element holding its children, else a button holding them. */
  unwrapTrigger(j: JsxIR & { k: "el" }): JsxIR & { k: "el" } {
    if (j.tagKind !== "component" || !j.module || !j.tag.endsWith("Trigger")) return j;
    const api = this.t.api?.(`${j.module.replace(/^@\//, "src/")}.tsx`);
    if (!api?.drop?.includes(j.tag) || !Object.values(api.components ?? {}).some((c) => c.held)) return j;
    const r = j.attrs.find((a) => a.form === "render" || a.name === "render")?.jsx;
    // A hint the trigger holds (Tooltip parts around it, made held before: area-shell.ts) stays the element's.
    const hints = j.attrs.filter((a) => a.form === "hint");
    if (r && r.k === "el") return this.unwrapTrigger({ ...(r.children.length ? r : { ...r, children: j.children }), attrs: [...r.attrs, ...hints] });
    // A context menu's Trigger (base-ui's ContextMenu.Trigger) is a region, not a button: a div.
    const tag = Object.values(api.components ?? {}).some((c) => c.held && c.context) ? "div" : "button";
    return { k: "el", tag, tagKind: "host", attrs: j.attrs.filter((a) => a.name !== "render"), children: j.children, loc: j.loc };
  }

  /** `<Separator className=".." orientation={orientation} {...props} />` of another generated module:
   * its constructor with the props given (a literal as the prop's type, one of this component's
   * props passed on as it is, typed as the other's), the classes as typed styles on its root (nsh
   * styles a component's root as CSS's `className` does, after its own), and a `{...props}` spread
   * as this component's declaring the other's props and events and passing them on. */
  componentCall(j: JsxIR & { k: "el" }, info: ComponentInfo, root: boolean): string {
    // Its classes' class string (`appCls`) is its own, not the element's around it.
    const outerAppCls = this.appCls;
    this.appCls = [];
    const outerHitSlop = this.hitSlop;
    this.hitSlop = undefined;
    try {
      return this.componentCallOf(j, info, root);
    } finally {
      this.appCls = outerAppCls;
      this.hitSlop = outerHitSlop;
    }
  }

  componentCallOf(j: JsxIR & { k: "el" }, info: ComponentInfo, root: boolean): string {
    for (const e of info.enums) if (!this.foreignEnums.some((x) => x.name === e.name)) this.foreignEnums.push(e);
    for (const [n, fields] of Object.entries(info.structs ?? {})) if (!this.foreignStructs.has(n)) this.foreignStructs.set(n, { path: `${info.path}::${n}`, fields });
    // Its labels struct (another module's): known by its fields, so a struct holding them gives it.
    const otherFile = j.module ? this.t.file?.(j.module) : undefined;
    for (const f of otherFile ? info.fields : []) {
      const l = this.foreignStructs.has(f.inner) ? undefined : labelsOf(otherFile!, f.inner);
      if (l) this.foreignStructs.set(l.name, { path: `${info.path}::${l.name}`, fields: Object.fromEntries(l.fields.map((x) => [x.ts, x.read])) });
    }
    if (root) {
      // A part whose root carries `data-k={prop}` (or local enum `data-k={state}`) an owner
      // somewhere tests (`has-data-[k=v]` / `peer-data-[k=v]`): it counts itself in while `v` holds.
      for (const a of j.attrs) {
        const k = a.name.match(/^data-([\w-]+)$/)?.[1];
        if (!k || !a.value || !/^\w+$/.test(a.value)) continue;
        const f = this.fields.find((x) => x.tsName === a.value);
        const loc = !f ? this.lowered.get(a.value) : undefined;
        const e = f?.enumName ? this.enumNamed(f.enumName) : loc ? this.enumNamed(loc.type) : undefined;
        const read = f ? `props.${f.field}.get()` : loc?.read;
        for (const test of this.t.hasData ?? []) {
          const [tk, tv] = test.split("=");
          const v = e?.variants.find((x) => x.literal === tv);
          if (tk !== k || !read || !v) continue;
          const line = `crate::has::count(${JSON.stringify(test)}, move || ${read} == ${e!.name}::${v.name});`;
          if (!this.prelude.includes(line)) this.prelude.push(line);
        }
      }
      const vars = this.provideVars(j);
      // A variable under a count of the group's (`has-data-[slot=x]:[--v:..]`) follows the count.
      if (vars.some((l) => /\bhas_/.test(l))) {
        this.provideGroup(j);
        this.prelude.push(...vars);
      } else {
        this.prelude.push(...vars);
        this.provideGroup(j);
      }
    }
    const calls: string[] = [];
    const slotPasses: { method: string; field: string }[] = [];
    // JSX given to its slots as nodes (crate::node::Nodes): the slot's name, its condition, its elements.
    const nodes: { name: string; when: string; made: string }[] = [];
    const parts: StylePart[] = [];
    const variants: VariantCall[] = [];
    const given = new Set<string>();
    let spread = false;
    let inert: string | undefined;
    const rule: ElementRule = { rust: "", data: info.rootData };
    const saved = this.dataAttrs;
    const savedExprs = this.dataExprs;
    // Its data attributes of a prop (`data-size={size}`): its own `data-[size=sm]:` classes read it.
    this.dataAttrs = new Map(j.attrs.filter((a) => a.form === "data" && a.value && !a.str && /^\w+$/.test(a.value)).map((a) => [a.name, a.value!]));
    this.dataExprs = dataExprsOf(j);
    const aria: Record<string, string> = { "aria-label": "accessibilityLabel", "aria-pressed": "pressed", "aria-current": "current", "aria-expanded": "expanded" };
    const field = (tsName: string) => info.fields.find((f) => f.tsName === tsName || aria[tsName] === f.tsName);
    // The caller's `{...props}` after an attribute overrides it (`<Button variant="secondary" {...props}>`).
    const spreadAt = j.attrs.findIndex((x) => x.form === "spread" && x.value && /^\w+$/.test(x.value));
    const enumUse = (f: FieldDef) => {
      if (f.enumName && !this.enums.some((e) => e.name === f.enumName)) this.uses.add(`${info.enums.find((e) => e.name === f.enumName)?.path ?? info.path}::${f.enumName}`);
    };
    // This component's prop passed on as it is: declared with the other's type.
    const own = (f: FieldDef, tsName: string) => {
      let mine = this.fields.find((x) => x.tsName === tsName);
      if (!mine) {
        mine = { ...f, tsName, field: rustIdent(snake(tsName)), attrs: [...f.attrs] };
        this.fields.push(mine);
      } else if (mine.kind === "option" && f.kind !== "option" && f.kind !== "bool" && !mine.attrs.some((a) => a.startsWith("#[prop(default")) && !this.c.props.find((p) => p.name === tsName)?.default && this.testsPresence(tsName)) {
        // An optional prop with no default of its own (`media?: "icon" | "image"`, read as present
        // or not) passed to the other's prop that has one: an Option of the other's type, its
        // absence the other's default where it is passed.
        if (mine.inner !== f.inner || mine.enumName !== f.enumName) Object.assign(mine, { rust: `Prop<Option<${f.inner}>>`, inner: f.inner, enumName: f.enumName });
      } else if (mine.enumName !== f.enumName || mine.inner !== f.inner || mine.kind !== f.kind) {
        const dflt = mine.attrs.find((a) => a.startsWith("#[prop(default"));
        const lit = this.enumNamed(mine.enumName)?.default;
        // What the body made before reads its own enum's variants: they become the other's, by literal.
        const was = this.enumNamed(mine.enumName);
        const to = f.enumName ? this.enumNamed(f.enumName) : undefined;
        if (was && to && was.name !== to.name) for (const v of was.variants) {
          const w = to.variants.find((x) => x.literal === v.literal);
          if (w) this.retyped.set(`${was.name}::${v.name}`, `${to.name}::${w.name}`);
        }
        Object.assign(mine, { rust: f.rust, inner: f.inner, kind: f.kind, enumName: f.enumName });
        // Its own default (`orientation = "vertical"`) as the other enum's variant.
        const v = lit && f.enumName ? this.enumNamed(f.enumName)?.variants.find((x) => x.literal === lit) : undefined;
        // Else the other's default: the prop it passes on is optional as it is there.
        mine.attrs = v ? [`#[prop(default = ${f.enumName}::${v.name})]`] : dflt ? [dflt] : [...f.attrs];
      }
      enumUse(f);
      return mine;
    };
    for (const a of j.attrs) {
      // A literal test id an area's rewrite gives a part (port-only automation ids).
      if (a.name === "testID" && a.str && a.value && !field("testID")) {
        calls.push(`.test_id(${JSON.stringify(a.value)})`);
        continue;
      }
      // A ref the body's measuring gave listeners (dom.ts, an area's effect): the component's root takes them.
      if ((a.form === "ref" || a.name === "ref") && a.value) for (const at of this.attach.filter((x) => x.ref === a.value)) calls.push(`.${at.method}(${at.code})`);
      if (a.form === "key" || a.form === "ref" || a.name === "ref") continue;
      // An id relation (idRefs) on another module's component: its root's (a host prop).
      if (a.name === "aria-controls" && !a.str && a.value && this.idRefs.has(a.value) && !field(a.name)) {
        calls.push(`.accessibility_controls(Some(${this.idRef(a.value)}))`);
        continue;
      }
      // A held hint (agentui's Tooltip parts around this component, area-shell.ts): its tooltip.
      if (a.form === "hint" && a.jsx) {
        calls.push(`.tooltip(${this.element(a.jsx, false)})`);
        continue;
      }
      if (a.form === "data") {
        // CollapsibleTrigger renders a button. Its nested TraceLine reads the button hover slot.
        if (a.name === "data-slot" && a.value === "trace-collapsible-trigger") this.prelude.push('crate::slot::provide("button");');
        if (a.name === "data-slot" && a.value && this.t.insideSlots?.has(a.value) && !this.prelude.includes(`crate::slot::provide("${a.value}");`)) this.prelude.push(`crate::slot::provide("${a.value}");`);
        // `data-variant={variant}` on a component whose own `variant` sets it (a spread of the caller's
        // props over its root's data attributes): that prop, passed on.
        const dk = a.name.match(/^data-([\w-]+)$/)?.[1];
        const df = dk && a.value && /^\w+$/.test(a.value) && !a.str && dk !== "slot" ? field(dk) : undefined;
        // (Not a prop its own variants read: `inputGroupButtonVariants({ size })` keeps its own enum.)
        const ownVariants = df && new RegExp(`"k":"variants","fn":"\\w+","args":"[^"]*\\b${a.value}\\b`).test(JSON.stringify(this.c.returns));
        // (Nor one whose values the other's enum does not have: ViewerFilter's `"default" | "sm"`
        // on InputGroup's `"default" | "lg"` is its own, its `data-[size=sm]:` classes reading it.)
        const theirs = this.enumNamed(df ? df.enumName : undefined)?.variants.map((v) => v.literal);
        const mineLits = this.enumNamed(this.fields.find((x) => x.tsName === a.value)?.enumName)?.variants.map((v) => v.literal);
        const fits = !theirs || !mineLits || mineLits.every((l) => theirs.includes(l));
        if (df && !ownVariants && fits && !given.has(df.tsName) && this.c.props.some((p) => p.name === a.value) && df.enumName) {
          given.add(df.tsName);
          const mine = own(df, a.value!);
          if (mine.enumName === df.enumName) calls.push(`.${rustIdent(snake(df.tsName))}(props.${mine.field})`);
        }
        continue;
      }
      if (a.form === "class" && info.classProp && field("class")) {
        const v = this.classString(a.class);
        if (v) {
          given.add("class");
          calls.push(`.class(${v})`);
          continue;
        }
      }
      if (a.form === "class") {
        this.classes(a.class, rule, parts, variants);
        continue;
      }
      if (a.form === "spread") {
        if (a.value && /^\w+$/.test(a.value)) spread = true;
        else {
          // `{...(hidden ? { inert: true, "aria-hidden": true } : {})}`: HTML's inert takes no
          // presses, focus or activation while it holds, which is nsh's disabled (its look is its
          // classes'); a component root's accessibilityElementsHidden has no Rust builder method in
          // nsh 0.8 (reported).
          const im = a.value?.trim().match(/^\(?\s*(.+?)\s*\?\s*\{\s*inert:\s*true(,\s*"aria-hidden":\s*true)?\s*\}\s*:\s*\{\s*\}\s*\)?$/);
          let done = false;
          if (im && field("disabled")) {
            try {
              inert = new Tx(this.txScope()).cond(parse(im[1]));
              if (im[2]) this.gap("class", "aria-hidden on another module's component: no Rust builder method for a component root's accessibilityElementsHidden (nsh 0.8)", a.value ?? "");
              done = true;
            } catch (e) {
              if (!(e instanceof Todo)) throw e;
            }
          }
          if (!done) this.gap("class", "conditional attributes on another module's component", a.value ?? "");
        }
        continue;
      }
      // HTML's `onChange={(event) => f(event.target.value)}` on a field component whose change
      // event carries its text (`onValueChange`): that event, its value the text.
      const vc = a.name === "onChange" && a.form === "handler" && a.value ? info.events.find((e) => e.react === "onValueChange" && e.args?.rust === "SharedString") : undefined;
      const vm = vc ? a.value!.trim().match(/^\(?\s*(\w+)\s*\)?\s*=>\s*([^]*)$/) : null;
      if (vc && vm && !info.events.some((e) => e.react === "onChange")) {
        const body = vm[2].replace(new RegExp(`\\b${vm[1]}\\.(?:currentTarget|target)\\.value\\b`, "g"), "__value");
        if (!new RegExp(`\\b${vm[1]}\\b`).test(body)) {
          const hc = this.eventHandler(vc, `(__value) => ${body}`);
          if (hc) {
            given.add("onValueChange");
            calls.push(hc);
            continue;
          }
        }
      }
      // Its React name, or the one its doc names (`(\`onValueChange\`)`) where the module has none.
      const ev = info.events.find((e) => (e.react ?? e.doc?.match(/\(`(on\w+)`\)/)?.[1]) === a.name);
      if (ev) {
        const h = this.c.props.find((p) => p.name === a.value) ?? (a.value === a.name ? { name: a.name } : undefined);
        // `onClick={onBack}`: this component's own callback prop, its event (`Back`), not the other's.
        const ownEvent = h && "role" in h && h.role === "callback" && h.name !== ev.react && !ev.args ? this.callEvent(h.name, []) : undefined;
        if (ownEvent) {
          given.add(a.name);
          calls.push(`.on_${snake(ev.name)}(move || ${ownEvent})`);
          continue;
        }
        if (h) {
          given.add(a.name);
          calls.push(this.passEvent(ev));
          // The other's flag of whether it is given (`has_previous`): this component's, passed on.
          const flag = info.fields.find((f) => f.quiet && f.tsName === a.name);
          if (flag && "role" in h && h.role === "callback") {
            const mine = own(flag, h.name);
            calls.push(`.${flag.field}(props.${mine.field})`);
          }
          continue;
        }
        const hc = a.value ? this.eventHandler(ev, a.value) : undefined;
        if (hc) {
          given.add(a.name);
          calls.push(hc);
          continue;
        }
        this.todoStmt(`handler ${a.name} on another module's component`, `${a.name}={${a.value}}`);
        continue;
      }
      const f = field(a.name);
      // `aria-label` on a component that declares none: its root's name (a host prop).
      if (!f && a.name === "aria-label" && a.value !== undefined) {
        try {
          const v = a.str ? JSON.stringify(a.value) : new Tx(this.txScope()).exprAs(parse(a.value), "SharedString").code;
          calls.push(a.str ? `.accessibility_label(${v})` : `.accessibility_label(move || ${v})`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
        }
      }
      // `onPointerEnter`/`onMouseLeave` on a component that declares none: its root's (a host
      // event, ComponentBuilder's `on_mouse_enter`/`on_mouse_leave`).
      if (!f && a.form === "handler" && a.value !== undefined && /^on(Pointer|Mouse)(Enter|Leave)$/.test(a.name)) {
        const h = this.handler(a.name.replace("Pointer", "Mouse"), a.value, { rust: "" } as ElementRule);
        if (h?.includes("(move || ")) {
          // The event's value (a MouseEvent) is not read.
          calls.push(h.replace("(move || ", "(move |_: &nsh_core::MouseEvent| "));
          continue;
        }
      }
      if (!f) {
        this.gap("class", `attribute ${a.name} another module's component does not take`, `${a.name}={${a.value}}`);
        continue;
      }
      given.add(f.tsName);
      const method = rustIdent(snake(f.tsName));
      // JSX given to a slot (`tools={onNew && <ViewerTool/>}`, `start={<>..</>}`;, "JSX
      // given to a slot"): a node the other places, while its condition holds; to a component that
      // takes no nodes, an unconditional element fills the slot.
      if (f.inner === "Slot" && a.jsx) {
        // Its condition reads the body's names as the body has them (a local `active` over a prop of that name).
        let p: string;
        try {
          p = a.jsx.k === "expr" && a.jsx.form === "and" ? new Tx(this.txScope()).cond(parse(a.jsx.text)) : this.presence([a.jsx]);
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          p = this.presence([a.jsx]);
        }
        if (p === "false") continue;
        const and = a.jsx.k === "expr" && a.jsx.form === "and" && a.jsx.then ? a.jsx : undefined;
        const inner = and ? and.then! : a.jsx;
        // Under its condition, the names it tests are their values (`active && <X a={active.id}/>`).
        const made = (and ? this.narrowedWhile(and.text, () => this.element(inner, false)) : this.element(inner, false)) || "view().hidden()";
        if (info.fields.some((x) => x.field === "slot_nodes")) nodes.push({ name: f.tsName, when: p, made });
        else if (p === "true") calls.push(`.${method}(${made})`);
        else this.todoStmt(`attribute ${a.name}: JSX given while a condition holds to a component that takes no nodes`, `${a.name}={${a.value}}`);
        continue;
      }
      // One of this component's props, passed on.
      if (a.value && /^\w+$/.test(a.value) && !a.str && !this.c.locals.some((l) => l.name === a.value) && (this.c.props.some((p) => p.name === a.value) || this.fields.some((x) => x.tsName === a.value))) {
        // A required value given to an optional prop (`aria-label={label}`, label a string): Some.
        const had = this.fields.find((x) => x.tsName === a.value);
        if (had && had.kind !== "option" && f.kind === "option" && had.inner === f.inner && !f.enumName) {
          calls.push(`.${method}(move || Some(props.${had.field}.get()))`);
          continue;
        }
        const mine = own(f, a.value);
        // An optional prop kept an Option (above): the other's default while it is absent.
        if (mine.kind === "option" && f.kind !== "option" && f.kind !== "bool" && mine.inner === f.inner) {
          calls.push(`.${method}(move || props.${mine.field}.get().unwrap_or_default())`);
          continue;
        }
        if (mine.enumName && mine.enumName !== f.enumName) {
          this.todoStmt(`prop ${a.value}: its type differs from ${j.tag}'s`, `${a.name}={${a.value}}`);
          continue;
        }
        // A slot passed on: its element given only while the app gives one (a slot given empty is
        // still given), so the call is made in two forms on whether it is.
        if (mine.inner === "Slot" && f.inner === "Slot") {
          slotPasses.push({ method, field: mine.field });
          continue;
        }
        calls.push(`.${method}(props.${mine.field})`);
        if (f.tsName !== a.value) this.dataAttrs.set(`data-${f.tsName}`, a.value);
        continue;
      }
      // `variant={variant ?? "ghost"}`: this component's prop of the other's type, with that default.
      const dm = a.value?.match(/^(\w+) \?\? "([\w-]+)"$/);
      const de = dm && f.enumName ? this.enumNamed(f.enumName)?.variants.find((x) => x.literal === dm[2]) : undefined;
      if (dm && de && this.c.props.some((p) => p.name === dm[1])) {
        const mine = own(f, dm[1]);
        Object.assign(mine, { rust: `Prop<${f.enumName}>`, inner: f.enumName, kind: "enum" });
        mine.attrs = [`#[prop(default = ${f.enumName}::${de.name})]`];
        calls.push(`.${method}(props.${mine.field})`);
        continue;
      }
      // HTML's button `type` on a component that is a button: nsh's buttons submit nothing.
      if (a.name === "type") continue;
      const lit = a.value === undefined ? { rust: "true", kind: "bool" as const } : a.str ? { rust: JSON.stringify(a.value), kind: "string" as const } : literal(a.value);
      // A literal the caller's props override (an attribute before `{...props}` that this component
      // takes as the other's): this component's prop of the other's type, the literal its default.
      const ov = lit?.kind === "string" && f.enumName && spreadAt > j.attrs.indexOf(a) && this.c.props.some((p) => p.name === a.name) ? this.enumNamed(f.enumName)?.variants.find((x) => x.literal === JSON.parse(lit.rust)) : undefined;
      if (ov) {
        const mine = own(f, a.name);
        Object.assign(mine, { rust: `Prop<${f.enumName}>`, inner: f.enumName, kind: "enum" });
        mine.attrs = [`#[prop(default = ${f.enumName}::${ov.name})]`];
        calls.push(`.${method}(props.${mine.field})`);
        continue;
      }
      if (lit && f.enumName && lit.kind === "string") {
        enumUse(f);
        const e = this.enumNamed(f.enumName);
        const v = e?.variants.find((x) => x.literal === JSON.parse(lit.rust));
        if (v) {
          calls.push(`.${method}(${f.enumName}::${v.name})`);
          continue;
        }
      } else if (lit && !f.enumName) {
        calls.push(`.${method}(${lit.rust})`);
        continue;
      }
      // Any other value: translated (stmt.ts), bound as a closure the prop reads.
      if (a.value !== undefined && !a.str) {
        try {
          const want = f.kind === "option" ? `Option<${f.inner}>` : f.inner;
          const v = new Tx(this.txScope()).exprAs(parse(a.value), want);
          enumUse(f);
          // A closure of the body read whole (`labels={all}`): the closure itself.
          calls.push(/^[a-z_]\w*\(\)$/.test(v.code) && !v.code.startsWith("props") ? `.${method}(${v.code.slice(0, -2)})` : `.${method}(move || ${v.code})`);
          continue;
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          this.todoStmt(`attribute ${a.name}: ${e.message}`, `${a.name}={${a.value}}`);
          continue;
        }
      }
      this.todoStmt(`attribute ${a.name} on another module's component`, `${a.name}={${a.value}}`);
    }
    // `{...props}`: this component takes the other's props and events and passes them on.
    if (spread) {
      // React's rest excludes what the component destructured (InputGroupButton's own `size`).
      // A prop typed by the other component (`React.ComponentProps<typeof Button>`) it does not
      // destructure with a default of its own is the other's, passed on.
      const named = new Set(this.c.props.filter((p) => !p.inherited && (p.default !== undefined || p.local !== undefined || !info.fields.some((f) => f.tsName === p.name))).map((p) => p.name));
      for (const f of info.fields) {
        if (given.has(f.tsName) || named.has(f.tsName)) continue;
        // The API's props it does not take (api.json `dropProps`), though React's spread passes them.
        if (f.tsName === "children" || this.api?.dropProps?.includes(f.tsName)) continue;
        const mine = own(f, f.tsName);
        // A slot passed on: given only while the app gives one (as an attribute's is, above).
        if (mine.inner === "Slot" && f.inner === "Slot") {
          slotPasses.push({ method: rustIdent(snake(f.tsName)), field: mine.field });
          continue;
        }
        calls.push(`.${rustIdent(snake(f.tsName))}(props.${mine.field})`);
      }
      for (const ev of info.events) if (!given.has(ev.react ?? ev.name) && !this.api?.dropProps?.includes(ev.react ?? ev.name)) calls.push(this.passEvent(ev));
      if (info.methods === "TextInputMethods" && !this.methods) {
        this.uses.add("crate::text_input::TextInputMethods");
        this.methods = "TextInputMethods";
        this.prelude.push(
          "let text_input_slot = crate::text_input::provide_slot();",
          "cx.methods(TextInputMethods::from_slot(text_input_slot));",
        );
      }
    }
    if (this.hitSlop && field("hitSlop")) {
      if (this.hitSlop.coarse) this.uses.add("nsh_core::element::Idiom");
      const conds = [this.hitSlop.coarse ? "!matches!(idiom(), Idiom::Desktop)" : undefined, this.hitSlop.when].filter(Boolean);
      const v = conds.length ? `if ${conds.join(" && ")} { ${this.hitSlop.slop.toFixed(1)} } else { 0.0 }` : this.hitSlop.slop.toFixed(1);
      const hi = calls.findIndex((c) => c.startsWith(".hit_slop("));
      if (hi >= 0) {
        const prev = calls[hi].slice(".hit_slop(".length, -1);
        calls[hi] = `.hit_slop(move || ${/^props\.\w+$/.test(prev) ? `${prev}.get()` : prev}.max(${v}))`;
      } else {
        calls.push(this.hitSlop.when ? `.hit_slop(move || ${v})` : `.hit_slop(${v})`);
      }
    }
    // The nodes, each made once: one while its condition holds, the other always.
    if (nodes.length) {
      const id = (n: string) => `slot_${rustIdent(snake(n))}`;
      // `(a && b)` as a closure's whole body: its parentheses go.
      const bare = (c: string) => {
        if (!c.startsWith("(")) return c;
        let d = 0;
        for (let i = 0; i < c.length; i++) {
          if (c[i] === "(") d++;
          if (c[i] === ")" && --d === 0) return i === c.length - 1 ? c.slice(1, -1) : c;
        }
        return c;
      };
      for (const x of nodes) x.when = bare(x.when);
      const lets = nodes.map((x) => (x.when === "true" ? `let ${id(x.name)} = crate::node::Node::new(move || ${x.made});` : `let ${id(x.name)} = crate::node::shown(move || ${x.when}, move || ${x.made});`));
      const entries = nodes.map((x) => `(${JSON.stringify(x.name)}, ${x.when === "true" ? `Some(${id(x.name)}.clone())` : `${id(x.name)}.get()`})`);
      calls.push(`.slot_nodes({ ${lets.join(" ")} move || crate::node::Nodes::of([${entries.join(", ")}]) })`);
    }
    // Inert while its condition holds: disabled then too.
    if (inert) {
      const i = calls.findIndex((c) => c.startsWith(".disabled("));
      const given = i >= 0 ? calls[i].slice(".disabled(".length, -1) : undefined;
      const was = given === undefined ? undefined : /^props\.\w+$/.test(given) ? `${given}.get()` : /^move \|\| /.test(given) ? `(${given.slice(8)})` : given;
      const call = `.disabled(move || ${was ? `${was} || ` : ""}${inert})`;
      if (i >= 0) calls[i] = call;
      else calls.push(call);
      // Inert is not dimmed: the element's own conditional opacity holds over the disabled look.
      const ops = parts.filter((p) => p.when && !p.lowered.refine.length && p.lowered.call?.method === "opacity");
      if (ops.length) calls.push(`.disabled_style(|s| s.style_with(move |s| ${ops.map((p) => `if ${p.when} { s${writeCall(p.lowered.call!, true, this.writer)} } else `).join("")}{ s }))`);
    }
    this.dataAttrs = saved;
    this.dataExprs = savedExprs;
    // A screen reader's text among its children (`<span className="sr-only">{closeLabel}</span>`):
    // the component's name, not a text it shows.
    const srOnly = (c: JsxIR) => c.k === "el" && c.tagKind === "host" && classLits(c.attrs.find((a) => a.form === "class")?.class).includes("sr-only");
    const sr = j.children.find(srOnly);
    const al = field("aria-label");
    if (sr && sr.k === "el" && al && !given.has(al.tsName)) {
      const t = sr.children[0];
      const tp = t?.k === "expr" && /^\w+$/.test(t.text) ? this.fields.find((f) => f.tsName === t.text && f.inner === "SharedString") : undefined;
      const v = t?.k === "text" ? `Some(SharedString::from(${JSON.stringify(t.v.trim())}))` : tp ? `move || Some(props.${tp.field}.get())` : undefined;
      if (v) calls.push(`.${rustIdent(snake(al.tsName))}(${v})`);
      else this.gap("class", "a screen reader's text that is not a string", "sr-only");
    }
    // base-ui's `render={<button/>}` on another component with a button form (a BreadcrumbLink): the
    // front end merged the children into the render element; they are this call's, the form pressable.
    const rendered = j.attrs.find((a) => a.form === "render" && a.jsx?.k === "el")?.jsx as (JsxIR & { k: "el" }) | undefined;
    const ownKids = !j.children.length && rendered ? rendered.children : j.children;
    if (rendered?.tagKind === "host" && rendered.tag === "button" && info.fields.some((f) => f.tsName === "pressable") && !given.has("pressable")) calls.push(".pressable(true)");
    let kids = ownKids.filter((c) => !(sr && al && c === sr)).map((c) => this.element(c, false)).filter((k) => k !== "");
    // A component whose `text` names its popup (SheetTitle, DialogTitle) given one string child
    // (`<SheetTitle>{sheetTitle}</SheetTitle>`): the string is its `text`, which names the dialog;
    // as a child it would only be shown.
    const textField = info.fields.find((f) => f.tsName === "text" && f.inner === "SharedString");
    const shown = ownKids.filter((c) => !(c.k === "text" && !c.v.trim()));
    if (textField && !given.has("text") && shown.length === 1) {
      const only = shown[0];
      const tp = only.k === "expr" && /^\w+$/.test(only.text) ? this.fields.find((f) => f.tsName === only.text && f.inner === "SharedString") : undefined;
      const v = only.k === "text" ? `Some(SharedString::from(${JSON.stringify(only.v.trim())}))` : tp ? (tp.kind === "option" ? `move || props.${tp.field}.get()` : `move || Some(props.${tp.field}.get())`) : undefined;
      if (v) {
        calls.push(`.text(${v})`);
        kids = [];
      }
    }
    // An app's slot placed beside other children given to another component (`{menu}` in a
    // ViewerMenu, after its facts): placed straight into that component's children, nsh 0.8.1
    // drops it ("the component has no slot"). The children go in one view laid out as the
    // component's root lays its children out; regions alone are placed as they are.
    if (j.tagKind === "component" && kids.length > 1 && kids.some((k) => /^(crate::node::place\(|props\.\w+\.place\(\|e\| e\)$)/.test(k))) {
      const d = j.module ? this.t.decl?.(j.module, j.tag) : (this.file.decls.find((x) => x.kind === "component" && x.name === j.tag) as ComponentIR | undefined);
      const r = d?.returns[0]?.jsx;
      const tokens = r?.k === "el" ? classLits(r.attrs.find((a) => a.form === "class")?.class) : [];
      const layout = tokens.filter((t) => /^(flex|flex-row|flex-col|flex-wrap|flex-nowrap|inline-flex|items-[\w-]+|justify-[\w-]+|gap(-[xy])?-[\d.]+|min-w-0)$/.test(t));
      const holder: JsxIR = { k: "el", tag: "div", tagKind: "host", attrs: [{ name: "className", form: "class", class: { k: "lit", v: [...layout, "min-w-0"].join(" ") } }], children: ownKids.filter((c) => !(sr && al && c === sr)), loc: j.loc };
      kids = [this.element(holder, false)];
    }
    if (!kids.length && spread && info.fields.some((f) => f.tsName === "children")) {
      this.needsChildren = true;
      kids.push("props.children");
    }
    if (this.appCls.length && !parts.some((p) => p.lowered.call?.method === "app_class")) parts.push({ lowered: { token: "(class string)", status: "typed", refine: [], conds: [], call: { method: "app_class", args: [{ k: "const", rust: `Some(SharedString::from(${JSON.stringify(this.appCls.join(" "))}))` }] } } });
    else if (this.appCls.length) this.gap("class", "a class string beside the component's own run-time classes", this.appCls.join(" "));
    if (variants.length || parts.some((p) => p.lowered.element)) this.uses.add("nsh_core::element::ComponentBuilder");
    // A field group's padding for its input beside an add-on (`has-[>[data-align=v]]:[&>input]:pl-2`).
    if (root) {
      for (const g of this.groups) {
        for (const st of g.slotStyles ?? []) {
          if (!st.align || st.part !== this.c.name) continue;
          if (!this.prelude.some((l) => l.startsWith("let in_group "))) this.prelude.push("let in_group = crate::text_input::group();");
          this.token(st.cls, rule, parts, `in_group.is_some_and(|g| g.holds("align=${st.align}"))`);
        }
      }
    }
    // A kid marked as calls of its own (`{children ?? <Default/>}`): placed as they are.
    // A component hidden while it holds nothing (`empty:hidden` on its root; `not-has-[>:not(:empty)]:hidden`,
    // none of its children holding anything): nsh sees no emptiness, but this call knows what it
    // gives it, so it hides it while none of that is there.
    const present = this.emptyRule(j) ? this.presence(j.children) : undefined;
    if (present && present !== "true") calls.push(`.style_when(move || ${negate(present)}, |s| s.hidden())`);
    const made = (more: string) => `${info.path}::${info.ctor}()${calls.join("")}${more}${styleChain(parts, variants, this.writer)}${kids.map((k) => (k.startsWith("\u0000") ? k.slice(1) : `.child(${k})`)).join("")}`;
    if (slotPasses.length === 1) {
      const sp = slotPasses[0];
      return `when(move || props.${sp.field}.get().is_some(), move || ${made(`.${sp.method}(props.${sp.field}.place(|e| e))`)}).otherwise(move || ${made("")})`;
    }
    if (slotPasses.length > 1) this.gap("class", "several slots passed on to another component: given as placed", slotPasses.map((x) => x.field).join(", "));
    return made(slotPasses.map((sp) => `.${sp.method}(props.${sp.field}.place(|e| e))`).join(""));
  }

  /** A DOM event handler on an element (`onClick={() => setOpen(true)}`) as nsh's (`.on_press`):
   * its body translated (stmt.ts); the event object's propagation calls dropped. */
  /** `<form onSubmit={..} id=..>`: a view of its classes and children, providing a
   * `crate::form` whose submit is the handler (its `preventDefault` nsh's default). At the root, or
   * named by an `id` a button's `form=` may name, the component provides it (`form_<id>`); else it
   * is seen by its subtree alone (`crate::node::scope`). */
  form(j: JsxIR & { k: "el" }, root: boolean): string {
    const on = j.attrs.find((a) => a.name === "onSubmit" && a.value !== undefined);
    let submit = "move || {}";
    if (on) {
      const h = this.handler("onSubmit", on.value!, { rust: "", props: { onSubmit: "__submit" } } as unknown as ElementRule);
      if (!h) return this.todo("a form's onSubmit", on.value!);
      submit = h.slice(".__submit(".length, -1);
    }
    const id = j.attrs.find((a) => a.name === "id" && a.str)?.value;
    // HTML's attributes of a form nsh has no use for (nothing navigates).
    const dropped = new Set(["onSubmit", "id", "action", "method", "noValidate", "autoComplete", "encType", "target"]);
    this.inForm++;
    const body = this.element({ ...j, tag: "div", attrs: j.attrs.filter((a) => !dropped.has(a.name)) }, root);
    this.inForm--;
    if (root || id) {
      const name = id ? `form_${snake(id.replace(/[^\w]+/g, "_"))}` : "form";
      this.prelude.push(`let ${name} = crate::form::provide(${submit});`);
      return body;
    }
    return `crate::node::scope(move || { crate::form::provide(${submit}); ${body} })`;
  }

  /** A submit button: `type="submit"` (the form around it) or `form="id"` (that form, by its id
   * in this component), with the attributes saying so. */
  submitOf(j: JsxIR & { k: "el" }): { form?: string; attrs: AttrIR[] } | undefined {
    const type = j.attrs.find((a) => a.name === "type" && a.str);
    const named = j.attrs.find((a) => a.name === "form" && a.str);
    if (type?.value !== "submit" && !named) return undefined;
    return { form: named ? `form_${snake(named.value!.replace(/[^\w]+/g, "_"))}` : undefined, attrs: [type, named].filter((a): a is AttrIR => !!a) };
  }

  /** `el` pressed submits its form, after the element's own press handler. */
  withSubmit(el: string, form: string | undefined, j: JsxIR & { k: "el" }): string {
    const target = form ? `Some(${form})` : "form";
    const bind = form ? "" : "let form = crate::form::current(); ";
    // The element's chain at its top level: its own `.on_press(..)`, if any.
    const at = topLevelCall(el, "on_press");
    if (/^[{]/.test(el.trim()) || /^when\(/.test(el.trim())) {
      this.gap("class", "a submit button the translator does not see the chain of", `<${j.tag} type="submit">`);
      return el;
    }
    const handler = (body: string) => (bind ? `{ ${bind}move || ${body} }` : `move || ${body}`);
    if (at < 0) return `${el}.on_press(${handler(`crate::form::submit(${target})`)})`;
    // Its own handler's end: the parenthesis closing `.on_press(`.
    let end = at + ".on_press(".length;
    for (let d = 1; end < el.length && d > 0; end++) {
      if (el[end] === "(" || el[end] === "{" || el[end] === "[") d++;
      else if (el[end] === ")" || el[end] === "}" || el[end] === "]") d--;
    }
    const arg = el.slice(at + ".on_press(".length, end - 1).trim();
    const own = arg.startsWith("move || ") ? arg.slice("move || ".length) : `(${arg})()`;
    return `${el.slice(0, at)}.on_press(${handler(`{ ${own}; crate::form::submit(${target}) }`)})${el.slice(end)}`;
  }

  /** `onKeyDown={(event) => { if (event.key === "Enter") .. }}` on a view holding a field: the keys it
   * tests are nsh's key bindings (`on_key_with`, firing in text inputs too), bound while the focus is
   * inside the view (`on_focus_in`/`on_focus_out`): a native field owns its key events on the
   * desktops, so a view's `on_key_down` would not hear them. Each key the handler compares
   * `event.key` with is one binding per combination of the modifiers it reads, the body run with
   * that key and those modifiers. `preventDefault`, `stopPropagation` and a `defaultPrevented` guard
   * are dropped (a binding consumes its key; nothing stops a key's bubbling in nsh, reported). */
  keyHandler(value: string): string | undefined {
    const m = value.trim().match(/^\(?\s*(\w+)(?:\s*:\s*[\w.<>]+)?\s*\)?\s*=>\s*([^]*)$/);
    if (!m) return undefined;
    const ev = m[1];
    let body = m[2];
    if (new RegExp(`\\b${ev}\\.stopPropagation\\(\\)`).test(body)) this.gap("class", "a key's stopPropagation: a key binding consumes it, but nsh does not stop its bubbling", `${ev}.stopPropagation()`);
    body = body
      .replace(new RegExp(`\\bif\\s*\\(\\s*${ev}\\.defaultPrevented\\s*\\)\\s*return;?`, "g"), "")
      .replace(new RegExp(`\\b${ev}\\.(preventDefault|stopPropagation)\\(\\);?`, "g"), "")
      .replace(new RegExp(`\\b${ev}\\.key\\b`, "g"), "__key")
      .replace(new RegExp(`\\b${ev}\\.(shiftKey|altKey|ctrlKey|metaKey)\\b`, "g"), (_, k: string) => `__${k}`);
    if (new RegExp(`\\b${ev}\\b`).test(body)) return undefined;
    const keys = [...new Set([...body.matchAll(/__key\s*===?\s*["']([^"']+)["']/g)].map((x) => x[1]))];
    if (!keys.length || /__key(?!\s*===?\s*["'])/.test(body)) return undefined;
    const stroke = (k: string) => (k.length === 1 ? k.toLowerCase() : k.replace(/^Arrow/, "").toLowerCase());
    const MOD: Record<string, string> = { shiftKey: "shift", altKey: "alt", ctrlKey: "ctrl", metaKey: "cmd" };
    const mods = Object.keys(MOD).filter((k) => body.includes(`__${k}`));
    const combos: string[][] = mods.reduce<string[][]>((acc, md) => acc.flatMap((c) => [c, [...c, md]]), [[]]);
    const base = this.txScope();
    const names: Record<string, Name> = { __key: { read: "key", type: "SharedString", kind: "value" } };
    for (const md of Object.keys(MOD)) names[`__${md}`] = { read: md === "shiftKey" ? "shift" : md === "altKey" ? "alt" : md === "ctrlKey" ? "ctrl" : "cmd", type: "bool", kind: "value" };
    let run: string;
    try {
      const tx = new Tx({ ...base, name: (n) => names[n] ?? base.name(n) });
      const f = parse(`() => ${body}`);
      if (!ts.isArrowFunction(f)) return undefined;
      run = tx.fnBody(f, {});
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
    this.uses.add("nsh_core::keymap::When");
    const n = this.prelude.filter((l) => l.startsWith("let keys_within")).length;
    const within = `keys_within${n || ""}`;
    const binds = keys.flatMap((k) =>
      combos.map((c) => {
        const lets = [`let key = SharedString::from(${JSON.stringify(k)});`, ...mods.map((md) => `let ${names[`__${md}`].read} = ${c.includes(md)};`)];
        return `on_key_with(${JSON.stringify([...c.map((md) => MOD[md]), stroke(k)].join("+"))}, KeyOptions { when: When::Always, ..Default::default() }, move |_| { ${lets.join(" ")} ${run} });`;
      }),
    );
    const el = `${within}_el`;
    this.prelude.push(`let ${within} = signal(false);`, `let ${el} = element_ref();`, `${el}.on_focus_in(move || ${within}.set(true));`, `${el}.on_focus_out(move || ${within}.set(false));`);
    this.prelude.push(`effect(move || { if !${within}.get() { return; } untracked(|| { ${binds.join(" ")} }); });`);
    return `.element_ref(&${el})`;
  }

  handler(name: string, value: string, rule: ElementRule): string | undefined {
    if (name === "onKeyDown" && !rule.props?.[name]) return this.keyHandler(value);
    const methods: Record<string, string> = { onClick: "on_press", onMouseEnter: "on_mouse_enter", onMouseLeave: "on_mouse_leave", onFocus: "on_focus", onBlur: "on_blur" };
    const method = rule.props?.[name] ?? methods[name];
    if (!method) return undefined;
    const tx = new Tx(this.txScope());
    try {
      const e = parse(value);
      // `onClick={onClose}`: the callback prop, emitted.
      if (ts.isIdentifier(e)) {
        const s = this.callEvent(e.text, []);
        if (s) return `.${method}(move || ${s})`;
        const f = tx.lookup(e.text);
        if (f?.kind === "fn") return /^\w+$/.test(f.read) ? `.${method}(${f.read})` : `.${method}(move || ${f.read}())`;
        // A function value of no arguments (a context's `toggleSidebar`, `onInterrupt`): called.
        if (f && fnOf(f.type)?.args.length === 0) return `.${method}(move || { ${tx.exprStmt(parse(`${e.text}()`))} })`;
        // An optional one: called while there is one.
        if (f && fnOf(optOf(f.type) ?? "")?.args.length === 0) return `.${method}(move || { if let Some(f) = ${f.read.replace(/^\((.*)\)$/s, "$1")} { f() } })`;
        return undefined;
      }
      if (!(ts.isArrowFunction(e) || ts.isFunctionExpression(e))) return undefined;
      // The DOM event (`(e) => ..`): only its propagation calls, which nsh's events do not need.
      const ev = e.parameters[0] && ts.isIdentifier(e.parameters[0].name) ? e.parameters[0].name.text : undefined;
      let body = e.body;
      if (ev && ts.isBlock(body)) {
        const kept = body.statements.filter((st) => !(ts.isExpressionStatement(st) && /^\w+\.(stopPropagation|preventDefault)\(\)$/.test(st.expression.getText()) && st.expression.getText().startsWith(`${ev}.`)));
        if (kept.some((st) => new RegExp(`\\b${ev}\\b`).test(st.getText()))) return undefined;
        body = ts.factory.updateBlock(body, kept);
        return `.${method}(move || ${tx.block(kept)})`;
      }
      if (ev && new RegExp(`\\b${ev}\\b`).test(body.getText())) return undefined;
      return `.${method}(move || ${tx.fnBody(e, {})})`;
    } catch (err) {
      if (!(err instanceof Todo)) throw err;
      this.gaps.push({ component: this.c.name, kind: "todo", what: `handler ${name}: ${err.message}`, ts: value });
      return `.${method}(move || { ${todoPlaceholder(`handler ${name}`)} })`;
    }
  }

  /** `list.map((item, i) => <Row key={..} />)`: `each` keyed by the key (by index without one), or
   * a virtualized `virtual_list` with its keys where the pack names the list unbounded. */
  list(j: JsxIR & { k: "expr" }): string | undefined {
    const tx = new Tx(this.txScope());
    let src: ReturnType<Tx["expr"]>;
    try {
      src = tx.expr(parse(j.text));
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return this.todo(`list: ${e.message}`, j.text);
    }
    const item = src.type.match(/^Vec<(.*)>$/)?.[1];
    if (!item) return this.todo(`a list of a ${src.type}`, j.text);
    const [pItem, pIndex] = j.params ?? [];
    const iv = pItem && /^\w+$/.test(pItem) ? pItem : "_item";
    const ix = pIndex && /^\w+$/.test(pIndex) ? pIndex : undefined;
    const virt = this.t.virtualList?.(this.file.file, this.c.name, j.text) ?? false;
    const list = src.code;
    // Rows of text alone (`facts.map((f, i) => <>{i > 0 && " · "}{f}</>)`): one text of them
    // joined, as the browser lays inline runs out on one line.
    if (!virt) {
      const joined = this.textRows(j.body!, iv, ix, item);
      if (joined) return `nsh_core::prelude::text(move || SharedString::from(${list}.iter().enumerate().map(|(${ix ? "index" : "_"}, it)| ${joined}).collect::<String>()))`;
    }
    // Keyed by its index: as with no key.
    if (j.key && ix && j.key.trim() === ix) j = { ...j, key: undefined };
    // A prop's list, or a memo's or signal's a hook made (`lines.get()`): read in place.
    const listSig = /^(props\.\w+|[a-z_]\w*)\.get\(\)$/.test(list) ? list.replace(/\.get\(\)$/, "") : undefined;
    // The key, read from an item (`item.id`).
    let key = "";
    // `key={index}`: by index, as without one.
    if (j.key && j.key !== pIndex) {
      const base = this.txScope();
      const kv = new Tx({ ...base, name: (n) => (n === pItem ? { read: "it", type: item, kind: "value" } : base.name(n)) });
      try {
        const k = kv.expr(parse(j.key));
        // A number key (`key={step}`): its bits, as f64 is no hash key.
        key = /^f(32|64)$/.test(k.type) ? `${k.code}.to_bits()` : isCopy(k.type) ? k.code : `${k.code}.clone()`;
      } catch (e) {
        if (!(e instanceof Todo)) throw e;
        return this.todo(`list key: ${e.message}`, j.key);
      }
    }
    const saved = new Map(this.rowNames);
    const id = rustIdent(snake(iv));
    if (virt) {
      if (!listSig) return this.todo("a virtualized list of a computed value", j.text);
      this.rowNames.set(iv, { read: `${listSig}.with(|l| l[at.index()].clone())`, type: item, kind: "row", target: `${listSig}.with(|l| l.get(at.index()).map(|v| $).unwrap_or_default())` });
      if (ix) this.rowNames.set(ix, { read: "(at.index() as f64)", type: "f64", kind: "value" });
    } else if (!key) {
      // By index: the row is `(index, item)`, read in place.
      this.rowNames.set(iv, { read: `row.with(|r| r.1.clone())`, type: item, kind: "row", target: `row.with(|r| { let v = &r.1; $ })` });
      if (ix) this.rowNames.set(ix, { read: `(row.with(|r| r.0) as f64)`, type: "f64", kind: "value" });
    } else {
      this.rowNames.set(iv, { read: `${id}.get()`, type: item, kind: "row", target: `${id}.with(|v| $)` });
      if (ix) this.rowNames.set(ix, { read: `(${rustIdent(snake(ix))}.get() as f64)`, type: "f64", kind: "value" });
    }
    const row = this.element(j.body!, false);
    this.rowNames = saved;
    if (virt) {
      const keys = key ? `.keys(move || ${listSig}.with(|l| l.iter().map(|it| ${key}).collect::<Vec<_>>()))` : "";
      // The list scrolls inside its holder: it fills it (a CSS list of rows grew with them), with the
      // holder's gap between its rows and, as its only child, the holder's padding around them.
      const space = (n: string) => `px(${(Number(n) * 4).toFixed(1)})`;
      const layout: string[] = [];
      for (const t of this.holder?.tokens ?? []) {
        const g = t.match(/^gap(?:-y)?-(\d+(?:\.\d+)?)$/);
        if (g) layout.push(`.row_gap(${space(g[1])})`);
        const p = this.holder?.only ? t.match(/^(p|px|py|pt|pb)-(\d+(?:\.\d+)?)$/) : null;
        if (p) {
          layout.push(`.content_padding${{ p: "", px: "_x", py: "_y", pt: "_top", pb: "_bottom" }[p[1]]}(${space(p[2])})`);
          this.holder!.took = true;
        }
      }
      const carry = this.listCarry?.join("") ?? "";
      this.listCarry = undefined;
      return `virtual_list(move || ${listSig}.with(|l| l.len()), move |at| ${row})${keys}${layout.join("")}${carry}.flex_1().min_h_0()`;
    }
    const keyFn = key ? `|it: &${item}| ${key}` : "";
    if (!keyFn) {
      // No key: by index, as React's.
      return `each(move || ${list}.into_iter().enumerate().collect::<Vec<_>>(), |it: &(usize, ${item})| it.0, move |row, _| ${row})`;
    }
    return `each(${thunk(list)}, ${keyFn}, move |${id}, ${ix ? rustIdent(snake(ix)) : "_"}| ${row})`;
  }

  /** Whether this file's component `name` is a plain wrapper other components inline (one element
   * spreading its props, no state, no children of its own). */
  inlinable(name: string): boolean {
    const local = this.file.decls.find((d) => d.kind === "component" && d.name === name) as ComponentIR | undefined;
    const el = local?.returns.length === 1 && !local.hooks.length && !local.locals.length ? local.returns[0].jsx : undefined;
    return !!el && el.k === "el" && !el.children.length && el.attrs.some((a) => a.form === "spread" && a.value && /^\w+$/.test(a.value));
  }

  /** Whether this file's plain wrapper `name` is inlined by another of its components (Viewer in
   * ViewerFrame): its group is not provided there. */
  inlinedElsewhere(name: string): boolean {
    if (!this.inlinable(name)) return false;
    return this.file.decls.some((d) => d.kind === "component" && d.name !== name && JSON.stringify(d.returns).includes(`"tag":"${name}","tagKind":"component"`));
  }

  /** Whether the component `j` calls hides while empty (its root's `empty:hidden`, or
   * `not-has-[>:not(:empty)]:hidden`). */
  emptyRule(j: JsxIR & { k: "el" }): boolean {
    if (j.tagKind !== "component") return false;
    const d = j.module ? this.t.decl?.(j.module, j.tag) : (this.file.decls.find((x) => x.kind === "component" && x.name === j.tag) as ComponentIR | undefined);
    const r = d?.returns[0]?.jsx;
    const lits = r?.k === "el" ? classLits(r.attrs.find((a) => a.form === "class")?.class) : [];
    return lits.includes("empty:hidden") || lits.includes("not-has-[>:not(:empty)]:hidden");
  }

  /** A Rust condition that something among `kids` is shown: a slot given, a `cond &&` holding, a
   * node a context gives; an element always is, but a component hidden while empty is while its
   * own children are. "true" where it cannot tell. */
  presence(kids: JsxIR[]): string {
    const parts: string[] = [];
    for (const c of kids) {
      if (c.k === "text") {
        if (c.v.trim()) return "true";
        continue;
      }
      if (c.k === "expr") {
        if (/^(null|undefined|false)$/.test(c.text.trim())) continue;
        if (c.form === "and") {
          try {
            const cd = cond(c.text, this.scope());
            parts.push(/ (\|\||&&) /.test(cd) ? `(${cd})` : cd);
            continue;
          } catch (e) {
            if (!(e instanceof Todo)) throw e;
            return "true";
          }
        }
        if ((c.form === "value" || c.form === "reactive") && /^\w+$/.test(c.text.trim())) {
          const f = this.fields.find((x) => x.tsName === c.text.trim() && x.inner === "Slot");
          if (f) {
            parts.push(`props.${f.field}.get().is_some()`);
            continue;
          }
          try {
            const v = new Tx(this.txScope()).expr(parse(c.text));
            if (v.type === "crate::node::Node") {
              parts.push(`${v.code}.is_some()`);
              continue;
            }
          } catch (e) {
            if (!(e instanceof Todo)) throw e;
          }
        }
        return "true";
      }
      const ctx = c.tagKind === "component" && !c.module && this.contextInfo(this.file, c.tag);
      if (c.tagKind === "fragment" || c.tagKind === "provider" || ctx || this.emptyRule(c)) {
        const p = this.presence(c.children);
        if (p === "true") return "true";
        if (p !== "false") parts.push(/ \|\| /.test(p) ? `(${p})` : p);
        continue;
      }
      return "true";
    }
    return parts.length ? parts.join(" || ") : "false";
  }

  /** Whether every element among `kids` (through `cond && <X/>`) is placed absolutely by its classes. */
  absoluteParts(kids: JsxIR[]): boolean {
    const tokens = (c: ClassIR | undefined): string[] => {
      if (!c) return [];
      if (c.k === "lit") return c.v.split(/\s+/);
      if (c.k === "ref") return tokens(this.constClass(c.name, new Set()));
      if (c.k === "cn" || c.k === "tpl") return (c.k === "cn" ? c.args : c.parts).flatMap(tokens);
      if (c.k === "cond") return [];
      return [];
    };
    const els: (JsxIR & { k: "el" })[] = [];
    const walk = (x: JsxIR | undefined): boolean => {
      if (!x) return true;
      if (x.k === "text") return !x.v.trim();
      if (x.k === "expr") return x.form === "and" ? walk(x.then) : false;
      els.push(x);
      return true;
    };
    if (!kids.every(walk) || !els.length) return false;
    return els.every((e) => tokens(e.attrs.find((a) => a.form === "class")?.class).includes("absolute"));
  }

  /** A list row of text alone (text, values, `cond && "text"`): a Rust `format!` of the row, its
   * item `it` (a reference) and its index `index`; undefined for any other row. */
  textRows(body: JsxIR, item: string, index: string | undefined, itemType: string): string | undefined {
    const kids = body.k === "el" && body.tagKind === "fragment" ? body.children : [body];
    const base = this.txScope();
    const tx = new Tx({ ...base, name: (n) => (n === item ? { read: "it.clone()", type: itemType, kind: "value" } : index && n === index ? { read: "(index as f64)", type: "f64", kind: "value" } : base.name(n)) });
    const args: string[] = [];
    try {
      for (const k of kids) {
        if (k.k === "text") args.push(JSON.stringify(k.v));
        else if (k.k === "expr" && k.form === "and" && k.then && (k.then.k === "text" || (k.then.k === "expr" && /^(["']).*\1$/.test(k.then.text.trim())))) {
          const t = k.then.k === "text" ? k.then.v : (parse(k.then.text) as import("typescript").StringLiteral).text;
          args.push(`if ${tx.cond(parse(k.text))} { ${JSON.stringify(t)} } else { "" }`);
        }
        else if (k.k === "expr" && (k.form === "value" || k.form === "reactive")) {
          const v = tx.expr(parse(k.text));
          args.push(v.type === "SharedString" ? v.code : `${tx.display(v)}`);
        } else return undefined;
      }
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
      return undefined;
    }
    if (!args.length) return undefined;
    return `format!("${args.map(() => "{}").join("")}", ${args.join(", ")})`;
  }

  /** An event of a rendered component passed on as this component's own. */
  /** A handler given to another component's event (`onClick={() => setShown(..)}`): its listener,
   * the function's body translated (its one parameter the event's value). */
  eventHandler(ev: ComponentInfo["events"][number], value: string, own?: Map<string, string>): string | undefined {
    const on = `on_${snake(ev.name)}`;
    const base = this.txScope();
    // This component's events its handler emits as it goes on (`onClick?.(event)` of the rest
    // props it passes on): each a function of no arguments here.
    const tx = new Tx(own?.size ? { ...base, name: (n) => (own.has(n) ? { read: `(move || ${own.get(n)})`, type: "Fn", kind: "fn", ret: "()" } : base.name(n)) } : base);
    try {
      const e = parse(value);
      if (ts.isIdentifier(e)) {
        const f = tx.lookup(e.text);
        if (f?.kind === "fn" && !ev.args) return /^\w+$/.test(f.read) ? `.${on}(${f.read})` : `.${on}(move || ${f.read}())`;
        // A function value (a setter, a context's function): called with the event's value.
        if (f && (f.kind === "setter" || fnOf(f.type))) return this.eventHandler(ev, ev.args ? `(value) => ${e.text}(value)` : `() => ${e.text}()`);
        return undefined;
      }
      if (!(ts.isArrowFunction(e) || ts.isFunctionExpression(e))) return undefined;
      const p = e.parameters[0];
      if (!ev.args) {
        // The DOM's event object, passed on to this component's own callback props
        // (`onClick?.(event)`): their events carry nothing either.
        if (p && ts.isIdentifier(p.name)) {
          const n = p.name.text;
          const props = new Set(this.c.props.filter((x) => x.role === "callback").flatMap((x) => [x.name, x.local].filter((y): y is string => !!y)));
          // Not a declared prop: the rest props' handler of the same name, which the spread passes
          // on as this event (`{...props}` on the Button): emitted here, before the rest.
          const rest = new Map<string, string>();
          const body = e.body.getText().replace(new RegExp(`\\b(\\w+)(\\?\\.)?\\(\\s*${n}\\s*\\)`, "g"), (all, f: string, q: string | undefined) => {
            if (props.has(f)) return `${f}${q ?? ""}()`;
            if (f === ev.react && !this.c.props.some((x) => x.name === f) && this.c.rest) {
              if (!this.events.some((x) => x.name === ev.name)) this.events.push({ ...ev });
              rest.set(`__${f}`, `cx.emit(${this.c.name}Event::${ev.name})`);
              return `__${f}()`;
            }
            return all;
          });
          if (new RegExp(`\\b${n}\\b`).test(body)) return undefined;
          return this.eventHandler(ev, `() => ${body}`, rest)?.replace(/\(move \|\| (cx\.emit\([\w:]+\))\)\(\)/g, "$1");
        }
        return `.${on}(move || ${tx.fnBody(e, {})})`;
      }
      const t = ev.args.rust;
      const copy = isCopy(t);
      const names: Record<string, Name> = p && ts.isIdentifier(p.name) ? { [p.name.text]: { read: copy ? "*v" : "v.clone()", type: t, kind: "value" } } : {};
      return `.${on}(move |v: &${t}| ${tx.fnBody(e, names)})`;
    } catch (err) {
      if (!(err instanceof Todo)) throw err;
      return undefined;
    }
  }

  passEvent(ev: ComponentInfo["events"][number]): string {
    if (!this.events.some((e) => e.name === ev.name)) this.events.push({ ...ev });
    const on = `on_${snake(ev.name)}`;
    if (!ev.args) return `.${on}(move || cx.emit(${this.c.name}Event::${ev.name}))`;
    const copy = /^(bool|f32|f64|usize|u32|i32|u64|i64)$/.test(ev.args.rust);
    return `.${on}(move |v: &${ev.args.rust}| cx.emit(${this.c.name}Event::${ev.name}(${copy ? "*v" : "v.clone()"})))`;
  }

  body(): string {
    const ret = this.c.returns;
    const early = ret.length > 1 && ret.slice(0, -1).every((r) => r.when) && !ret[ret.length - 1].when;
    if (!early && (ret.length !== 1 || ret[0].when || !ret[0].jsx)) {
      return this.todo("returns", this.c.returns.map((r) => `${r.when ? `if (${r.when}) ` : ""}return …`).join("\n"));
    }
    const jsx = ret[ret.length - 1].jsx ?? { k: "el", tag: "div", tagKind: "host", attrs: [], children: [], loc: ret[ret.length - 1].loc } as JsxIR;
    // Hooks the target evaluates at compile time, and callbacks only a `ref` reads (dropped with it).
    const refs = new Set<string>();
    // `id={x}` (the element's ref, if any) and `aria-controls={x}`: an id relation (idRefs).
    const ids = new Map<string, string | undefined>();
    const controls = new Set<string>();
    const walk = (j: JsxIR) => {
      if (j.k !== "el") return;
      for (const a of j.attrs) if ((a.form === "ref" || a.name === "ref") && a.value) refs.add(a.value);
      const id = j.attrs.find((a) => a.name === "id" && !a.str && a.value && /^\w+$/.test(a.value));
      if (id) ids.set(id.value!, j.attrs.find((a) => (a.form === "ref" || a.name === "ref") && a.value && /^\w+$/.test(a.value))?.value);
      for (const a of j.attrs) if (a.name === "aria-controls" && !a.str && a.value && /^\w+$/.test(a.value)) controls.add(a.value);
      for (const c of j.children) walk(c.k === "expr" && (c as { then?: JsxIR }).then ? (c as { then: JsxIR }).then : c);
    };
    for (const r of ret) if (r.jsx) walk(r.jsx);
    const rest: HookUseIR[] = [];
    // Units the area has not lowered yet (api.json `defer`: component → its hooks, `useX#n` for the
    // n-th of a kind): left out, reported as a dropped look, never a `todo!()` at run time.
    const deferred = this.t.api?.(this.file.file)?.defer?.[this.c.name] ?? [];
    const seen = new Map<string, number>();
    for (const h of this.c.hooks) {
      const n = (seen.get(h.hook) ?? 0) + 1;
      seen.set(h.hook, n);
      if (deferred.includes(h.hook) || deferred.includes(`${h.hook}#${n}`)) {
        this.gap("class", `deferred unit ${h.hook}#${n} (api.json defer)`, `${h.hook}(${(h.args ?? []).join(", ").slice(0, 80)})`);
        continue;
      }
      const binds = this.t.hookBinds?.(h.hook);
      if (binds && !("$value" in binds) && h.binds.every((b) => b in binds)) {
        for (const b of h.binds) this.constants.set(b, binds[b]);
        continue;
      }
      // An id (useId) only relations read: nsh relates elements by props, not ids; dropped with them,
      // except one element's `aria-controls` naming another's: an element ref (idRefs).
      if (h.hook === "useId") {
        for (const b of h.binds) {
          if (ids.has(b) && controls.has(b)) this.idRefs.set(b, { ref: ids.get(b) });
          else this.constants.set(b, null);
        }
        continue;
      }
      if (h.hook === "useCallback" && h.binds.every((b) => refs.has(b))) {
        for (const b of h.binds) this.constants.set(b, null);
        continue;
      }
      rest.push(h);
    }
    for (const u of this.c.unknown) this.gaps.push({ component: this.c.name, kind: "todo", what: u.what, ts: u.text });
    const restLocals: LocalIR[] = [];
    for (const l of this.c.locals) {
      // A derived condition (`described = description !== undefined && …`): a closure read where used.
      const m = l.form === "derived" ? l.text.match(/^(\w+) = ([\s\S]+)$/) : null;
      if (m) {
        try {
          const c = cond(m[2], { ...this.scope(), fallback: undefined });
          this.prelude.push(`let ${rustIdent(snake(l.name))} = move || ${c};`);
          this.constants.set(l.name, `${rustIdent(snake(l.name))}()`);
          continue;
        } catch {
          // not a condition: reported below
        }
      }
      // A local made from a hook value nothing may read natively (the visual viewport's insets, which
      // nsh's dialog layer keeps clear of the keyboard itself): dropped with it.
      if ([...this.constants].some(([k, v]) => v === null && new RegExp(`\\b${k}\\b`).test(l.text))) {
        this.constants.set(l.name, null);
        continue;
      }
      restLocals.push(l);
    }
    // React state and derived values (stmt.ts, hooks.ts): signals, memos, effects and closures.
    if (rest.length || restLocals.length) {
      const low = lowerBody({ ...this.c, hooks: rest, locals: restLocals }, this.txScope(), () => false);
      this.lowered = low.names;
      this.attach = low.attach;
      this.prelude.push(...low.prelude);
      for (const g of low.gaps) this.gaps.push({ component: this.c.name, kind: "todo", what: g.what, ts: g.ts });
      for (const g of low.gaps) this.prelude.push(`${g.ts.split("\n").map((l) => `// ${l}`).join("\n")}\n${todoPlaceholder(g.what.replace(/\n/g, " "))}`);
      // A hook it could not type, its names unknown to the JSX: reported once, above.
      void low;
    }
    // Lists of elements the render builds by statements (build.ts): a memo of their rows' data.
    if (this.c.build) {
      const b = new Build(this.c.build, {
        component: this.c.name,
        scope: () => this.txScope(),
        item: (name, code) => this.moduleItems.set(name, code),
        row: (names, j) => {
          const saved = new Map(this.rowNames);
          for (const [k, v] of names) this.rowNames.set(k, v);
          try {
            return this.element(j, false);
          } finally {
            this.rowNames = saved;
          }
        },
      });
      try {
        b.lower(ret[ret.length - 1].jsx);
        this.build = b;
        this.prelude.push(...b.prelude);
        for (const [k, v] of b.names) this.lowered.set(k, v);
      } catch (e) {
        if (!(e instanceof Todo)) throw e;
        this.todoStmt(`the statements building ${this.c.build.lists.join(", ")}: ${e.message}`, this.c.build.source);
      }
    }
    // base-ui's render composition (`render={<a href>}`): the link form when `href` is given, the
    // default element otherwise. A root region does not take host props, so `testID` and `class`
    // are declared and given to each branch (porting-rust.md, "The root").
    const link = this.t.linkForm;
    if (jsx.k === "el" && link && jsx.attrs.some((a) => a.form === "render") && this.t.element(jsx.module, jsx.tag)?.popup !== "close") {
      const href = this.addField({ tsName: "href", rust: "Option<SharedString>", doc: "Where it goes: rendered as a link (agentui: `render={<a href>}`)." });
      const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on whichever element it renders as.", rename: "testID" });
      const cls = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for whichever element it renders as.", })
      for (const u of link.uses) this.uses.add(u);
      const host = `.app_class(props.${cls.field}).part_test_id(props.${tid.field})`;
      const defaultButton = jsx.tagKind === "host" && jsx.tag === link.button;
      const pressable = this.addField({
        tsName: "pressable",
        rust: "bool",
        doc: defaultButton
          ? "Rendered as a button (default `true`; pass `false` inside another trigger such as a DropdownMenu)."
          : "Rendered as a button (agentui: `render={<button onClick>}`; the TSX face sets it when `onPress` is given).",
      });
      pressable.attrs = [defaultButton ? "#[prop(default = true)]" : "#[prop(default)]"];
      // The plain form of a default button is a view: HTML's button `type` (a form's submit or
      // not) is no attribute of it, and nsh's buttons submit nothing either.
      const plainJsx = defaultButton ? { ...jsx, tag: "div", tagKind: "host" as const, attrs: jsx.attrs.filter((a) => a.name !== "type") } : jsx;
      const plain = this.element(plainJsx, true).replace(/^([\w:]+\(\))/, `$1${host}`);
      this.branch = "button";
      const buttonEl = this.element({ ...jsx, tag: link.button, tagKind: "host" }, true).replace(/^([\w:]+\(\))/, `$1${host}`);
      this.branch = "link";
      const linkEl = this.element({ ...jsx, tag: link.tag, tagKind: "host" }, true).replace(/^([\w:]+\(\))/, `$1.href(move || props.${href.field}.get())${host}`);
      this.branch = undefined;
      return `when(move || props.${href.field}.get().is_some(), move || ${linkEl}).otherwise(move || when(props.${pressable.field}, move || ${buttonEl}).otherwise(move || ${plain}))`;
    }
    if (early) return this.earlyReturns(ret);
    // A root of two forms (`interrupts ? <button ..> : <div ..>`): a region, which host props do not
    // reach, so `testID` is declared and given to each form (porting-rust.md, "The root").
    const jt = jsx.k === "expr" ? (jsx as { then?: JsxIR }).then : undefined;
    const je = jsx.k === "expr" ? (jsx as { else?: JsxIR }).else : undefined;
    if (jsx.k === "expr" && jsx.form === "cond" && jt?.k === "el" && je?.k === "el") {
      let c: string | undefined;
      try {
        c = cond(jsx.text, this.scope());
      } catch {
        c = undefined;
      }
      if (c !== undefined && constant(c) === undefined) {
        const tid = this.addField({ tsName: "testID", rust: "Option<SharedString>", doc: "Its test id, on whichever element it renders as.", rename: "testID" });
        this.uses.add("crate::style::PartTestId");
        const host = `.part_test_id(props.${tid.field})`;
        const a = this.element(jt, false).replace(/^([\w:]+\(\))/, `$1${host}`);
        const b = this.element(je, false).replace(/^([\w:]+\(\))/, `$1${host}`);
        const test = /^\w+\(\)$/.test(c) ? c.slice(0, -2) : `move || ${c}`;
        return this.built(`when(${test}, move || ${a}).otherwise(move || ${b})`);
      }
    }
    return this.built(this.element(jsx, true));
  }

  /** Lists of elements the render builds by statements (build.ts), once lowered. */
  build?: Build;

  /** The last return's element, with the returns among the build's statements before it. */
  built(el: string): string {
    if (!this.build) return el;
    return this.build.wrap(el || "view().hidden()", (j) => this.element(j, true));
  }

  /** Early returns (`if (!x) return null; if (y) return <A/>; return <B/>`): a `when` per guard, in
   * order, each branch the JSX it returns (`null` a hidden view); below a guard, the names it tests
   * are narrowed. */
  earlyReturns(ret: import("../ir.ts").ReturnIR[]): string {
    const branches: { test?: string; el: string }[] = [];
    this.narrowedNames = new Set();
    for (const r of ret) {
      let test: string | undefined;
      if (r.when) {
        try {
          test = new Tx(this.txScope()).cond(parse(r.when));
        } catch (e) {
          if (!(e instanceof Todo)) throw e;
          return this.todo(`returns: the guard ${e.message}`, r.when);
        }
      }
      const el = r.jsx ? this.element(r.jsx, true) : "view().hidden()";
      branches.push({ test, el: el || "view().hidden()" });
      if (r.when) for (const n of guardNarrows(r.when)) this.narrowedNames.add(n);
    }
    this.narrowedNames = undefined;
    let out = this.built(branches[branches.length - 1].el);
    // A guard that is a derived value's closure (`is_mobile()`): the closure itself.
    const guard = (t: string) => (/^[a-z_]\w*\(\)$/.test(t) ? t.slice(0, -2) : `move || ${t}`);
    for (let i = branches.length - 2; i >= 0; i--) out = `when(${guard(branches[i].test)}, move || ${branches[i].el}).otherwise(move || ${out})`;
    return out;
  }

  /** The classes of the element whose children are being built, for a virtualized list among
   * them (its gap and padding), and whether the list took its padding. */
  holder?: { tokens: string[]; only: boolean; took: boolean };
  /** A ref and its listeners its scroller hands to the virtualized list it holds. */
  listCarry?: string[];

  /** Names an early return above the JSX being built has narrowed. */
  narrowedNames?: Set<string>;
  /** Whether the body tests whether a prop is given (`media && ..`, `media ? ..`, `media === undefined`). */
  testsPresence(name: string): boolean {
    const text = JSON.stringify([this.c.returns, this.c.locals]);
    return new RegExp(`"text":"!?${name}"|(?<![\\w.])!?${name} (&&|\\?|[!=]== undefined)`).test(text);
  }

  /** A prop's own enum's variants retyped as another component's (`own` in componentCall). */
  retyped = new Map<string, string>();

  /** `f` with the names `cond` holds present narrowed (`{back && <a>{back.label}</a>}`). */
  narrowedWhile<R>(cond: string, f: () => R): R {
    let names: string[] = [];
    try {
      names = truthNarrows(cond);
    } catch (e) {
      if (!(e instanceof Todo)) throw e;
    }
    if (!names.length) return f();
    const saved = this.narrowedNames;
    this.narrowedNames = new Set([...(saved ?? []), ...names]);
    try {
      return f();
    } finally {
      this.narrowedNames = saved;
    }
  }

  /** base-ui's Menu Positioner and Popup on nsh-base's menu (crate::popup::menu_content): the
   * Positioner's placement and the Popup's classes, as the menu's class string, are given with the
   * Content's children to the Trigger's menu. Classes nsh's parser cannot apply to the menu's popup
   * (motion, base-ui's variables, side and open states) are dropped and reported: the menu holds
   * itself to the room on its side and animates natively. */
  menuContent(j: JsxIR & { k: "el" }, rule: ElementRule): string {
    this.needsChildren = true;
    const calls: string[] = [];
    for (const a of j.attrs) {
      const method = rule.props?.[a.name];
      if (!method || a.value === undefined) continue;
      const p = this.fields.find((f) => f.tsName === a.value);
      const map = rule.maps?.[a.name];
      const e = p?.enumName ? this.enumNamed(p.enumName) : undefined;
      if (p && map && e) {
        const arms = e.variants.filter((v) => map[v.literal]).map((v) => `${e.name}::${v.name} => ${map[v.literal]},`);
        calls.push(`.${method}(move || match props.${p.field}.get() { ${arms.join(" ")}${arms.length < e.variants.length ? " _ => " + Object.values(map)[0] + "," : ""} })`);
        continue;
      }
      const conv = rule.convert?.[a.name];
      if (p && conv) calls.push(`.${method}(move || ${conv.replace("$", `props.${p.field}.get()`)})`);
    }
    const popupEl = j.children.find((c) => c.k === "el" && this.t.element(c.tagKind === "host" ? "#host" : c.module, c.tag)?.menuPopup);
    if (popupEl && popupEl.k === "el") {
      const method = this.t.element(popupEl.module, popupEl.tag)!.menuPopup!;
      const tokens = classLits(popupEl.attrs.find((a) => a.form === "class")?.class).filter((tok) => {
        const l = this.t.lowerToken(tok);
        const ok = l.status === "typed" && !l.conds.length;
        if (!ok && l.status !== "ignored") this.gap("class", "a menu popup class nsh's menu cannot apply", tok);
        return ok;
      });
      const cls = this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for its popup (the menu's)." });
      const pc = this.partClasses(method, tokens, true).replace(/Some\(SharedString::from\(c\)\)\n\}\)$/, `if let Some(x) = props.${cls.field}.get() {\nc.push(' ');\nc.push_str(&x);\n}\nSome(SharedString::from(c))\n})`);
      calls.push(pc);
    }
    // Each setting a closure the Trigger's menu binds (crate::popup::MenuLook).
    const look = new Map<string, string>();
    for (const c of calls) {
      const m = c.match(/^\.(\w+)\(([\s\S]*)\)$/);
      if (m) look.set(m[1], m[2]);
    }
    const field = (name: string, dflt: string) => `${name}: Box::new(${look.get(name) ?? dflt}),`;
    if (this.api?.held === "menu") {
      // nsh-base's menu holding the app's trigger: its open state, and agentui's sheetTitle as a text.
      const trigger = this.addField({ tsName: "trigger", rust: "Option<Slot>", doc: "The element that opens it (a Button)." });
      const open = this.addField({ tsName: "open", rust: "Option<bool>", doc: "Open (controlled; `defaultOpen` without it)." });
      const dflt = this.addField({ tsName: "defaultOpen", rust: "bool", doc: "Open at first, uncontrolled." });
      dflt.attrs = ["#[prop(default)]"];
      this.fields = this.fields.filter((f) => f.tsName !== "sheetTitle" && f.tsName !== "sheet");
      const title = this.addField({ tsName: "title", rust: "Option<SharedString>", doc: "Its heading as a sheet on a phone, what it acts on (agentui's `sheetTitle`)." });
      if (!this.events.some((e) => e.name === "OpenChange")) this.events.push({ name: "OpenChange", doc: "It opened or closed (`onOpenChange`).", args: { name: "open", rust: "bool" }, react: "onOpenChange" });
      this.lazyChildren = true;
      if (this.api.context) return `crate::popup::held_context_menu(crate::popup::HeldMenu { trigger: props.${trigger.field}, open: props.${open.field}, default_open: props.${dflt.field}, title: props.${title.field}, children: props.children, change: Box::new(move |open| cx.emit(${this.c.name}Event::OpenChange(open))) }, crate::popup::MenuLook { placement: Box::new(|| Placement::Bottom), align: Box::new(|| Align::Start), offset: Box::new(|| px(0.0)), ${field("popup_class", "|| None")} })`;
      return `crate::popup::held_menu(crate::popup::HeldMenu { trigger: props.${trigger.field}, open: props.${open.field}, default_open: props.${dflt.field}, title: props.${title.field}, children: props.children, change: Box::new(move |open| cx.emit(${this.c.name}Event::OpenChange(open))) }, crate::popup::MenuLook { ${field("placement", "|| Placement::Bottom")} ${field("align", "|| Align::Start")} ${field("offset", "|| px(0.0)")} ${field("popup_class", "|| None")} })`;
    }
    return `crate::popup::menu_content(crate::popup::Popup::current(), props.children, crate::popup::MenuLook { ${field("placement", "|| Placement::Bottom")} ${field("align", "|| Align::Start")} ${field("offset", "|| px(0.0)")} ${field("popup_class", "|| None")} })`;
  }

  /** A group's value it provides its members, a member's read of it, and a labelled control's
   * registration (crate::label), for an element a `{...props}` spread is on. */
  groupParts(rule: ElementRule, extra: string[], tag = "") {
    const ev = (v: string) => `${this.c.name}Event::${v}`;
    if (rule.group) {
      const g = rule.group;
      const value = this.addField({ tsName: g.value, rust: `Option<${g.rust}>`, doc: `${g.doc} (controlled; \`${g.default}\` without it).` });
      const dflt = this.addField({ tsName: g.default, rust: g.rust, doc: `${g.doc} at first, uncontrolled.` });
      dflt.attrs = ["#[prop(default)]"];
      const dis = this.fields.find((f) => f.tsName === "disabled");
      const own = `${value.field}_own`;
      if (!this.events.some((e) => e.name === g.variant)) this.events.push({ name: g.variant, doc: `${g.doc} changed (\`${g.event}\`).`, args: { name: g.arg, rust: g.rust } });
      const ctx = rule.groupContext ?? this.groupType(g.rust);
      this.prelude.push(
        `let ${own} = signal(untracked(|| props.${dflt.field}.get()));`,
        `provide_context(${ctx} { value: computed(move || props.${value.field}.get().unwrap_or_else(|| ${own}.get())), disabled: ${dis ? `Some(props.${dis.field})` : "None"}, select: stored(std::rc::Rc::new(move |v: ${g.rust}| { ${own}.set(v.clone()); cx.emit(${ev(g.variant)}(v)) })) });`,
      );
    }
    let disabled = this.fields.find((f) => f.tsName === "disabled");
    let disabledRead = disabled ? `props.${disabled.field}.get()` : "false";
    if (rule.member) {
      const m = rule.member;
      const f = this.addField({ tsName: m.value, rust: "SharedString", doc: m.doc });
      const ctx = rule.groupContext ?? this.groupType("SharedString");
      this.prelude.push(
        `let group = use_context::<${ctx}>();`,
        `let checked = computed(move || group.is_some_and(|g| g.value.get() == props.${f.field}.get()));`,
        // A disabled member selects nothing (a keyboard's Return on a disabled tab included).
        `let select = move || { if ${disabled ? `props.${disabled.field}.get_untracked() || ` : ""}group.is_some_and(|g| g.disabled.is_some_and(|d| d.get_untracked())) { return; } if let Some(g) = group { let f = g.select.with(|f| f.clone()); f(props.${f.field}.get_untracked()) } };`,
      );
      // A member that only reads the value (a panel) selects nothing: no closure for it.
      if (!(m.method ?? "checked")) this.prelude.pop();
      this.controlledReads.set("checked", "checked.get()");
      const show = m.show ? m.show.replace("$", "checked.get()") : "checked.get()";
      // Its state (a radio's `checked`, a tab's `selected`) and what selects it; a panel only reads it.
      const method = m.method ?? "checked";
      if (method) extra.push(`.${method}(move || ${show})`, m.handler ? `.${m.handler}(select)` : ".on_change(move |_: &bool| select())");
      // Disabled with its group, as base-ui's Radio.
      disabledRead = `${disabledRead} || group.is_some_and(|g| g.disabled.is_some_and(|d| d.get()))`;
      if (disabled) {
        const i = extra.indexOf(`.disabled(props.${disabled.field})`);
        if (i >= 0 && rule.rust === "nsh_base::menu_item()") {
          // Registration and the native radio item must observe the same group state.
          this.prelude.push(`let item_disabled = Prop::bind(move || ${disabledRead});`);
          extra[i] = ".disabled(item_disabled)";
        } else if (i >= 0) extra[i] = `.disabled(move || ${disabledRead})`;
      }
    }
    if (rule.methods) {
      // React's forwarded ref: the component's methods, over the element's ref.
      const c = rule.controlled?.[0];
      const value = c && this.fields.find((f) => f.tsName === c.value);
      this.prelude.push("let control = element_ref();", "let focused = signal(false);");
      extra.unshift(".element_ref(&control)");
      if (!Object.values(rule.forward ?? {}).some((f) => f.method === "on_focus")) extra.push(".on_focus(move || focused.set(true))", ".on_blur(move || focused.set(false))");
      this.prelude.push(`cx.methods(${rule.methods.replace(/^.*::/, "")}::new(control, focused, move || { ${value ? `${value.field}_own.set(Default::default());` : ""} }));`);
      // In a field group (InputGroup): its add-ons focus this field; the group reads its state.
      const dis = this.fields.find((f) => f.tsName === "disabled");
      const inv = this.fields.find((f) => f.tsName === "invalid");
      this.prelude.push(`crate::text_input::join_group(control, ${tag === "textarea"}, move || ${dis ? `props.${dis.field}.get()` : "false"}, move || ${inv ? `props.${inv.field}.get()` : "false"});`);
      this.uses.add(rule.methods);
      this.methods = rule.methods.replace(/^.*::/, "");
    }
    const l = rule.labelled;
    if (!l) return;
    const id = this.addField({ tsName: "id", rust: "Option<SharedString>", doc: "Its id: a Label whose `htmlFor` is it names and activates it (HTML's)." });
    let act = "";
    if (l.next) {
      const c = rule.controlled?.[0];
      const read = c && this.controlledReads.get(c.value);
      if (!c || !read) return;
      const value = this.fields.find((f) => f.tsName === c.value)!;
      act = `let v = ${l.next.replace("$", `(${read})`)}; ${value.field}_own.set(v); cx.emit(${ev(c.variant)}(v));`;
    } else if (l.select) {
      act = "select();";
    } else if (l.focus) {
      if (!this.prelude.includes("let control = element_ref();")) {
        this.prelude.push("let control = element_ref();");
        extra.unshift(".element_ref(&control)");
      }
      act = "control.focus();";
    }
    this.prelude.push(`let labelled = crate::label::control(move || props.${id.field}.get(), move || ${disabledRead}, move || { ${act} });`);
    // A checked control counts itself in an element around it testing one (`has-data-checked:`).
    const checkedRead = this.controlledReads.get("checked");
    if (checkedRead) this.prelude.push(`crate::label::report_checked(move || ${checkedRead});`);
    // Named by its Label unless it has a name of its own.
    for (const fw of Object.values(rule.forward ?? {})) {
      if (fw.name !== "accessibilityLabel") continue;
      const f = this.fields.find((x) => x.tsName === fw.name)!;
      const i = extra.indexOf(`.${fw.method}(props.${f.field})`);
      if (i >= 0) extra[i] = `.${fw.method}(move || props.${f.field}.get().or_else(|| labelled.get()))`;
    }
  }

  /** A root that defines its module's CSS variables provides them: each a memo of its value under
   * the root's conditions (`data-[size=sm]:[--x:..]`). */
  provideVars(j: JsxIR & { k: "el" }): string[] {
    const styled = this.provideStyleVars();
    const mine = [...this.vars].filter(([, v]) => v.owner === this.c.name);
    if (!mine.length) return styled;
    const fields: string[] = [];
    const out: string[] = [];
    for (const [name, v] of mine) {
      // A prop of the variable's name (an optional number) sets it, as a caller's
      // `style={{ "--x": .. }}` over the root's own does.
      const own = this.fields.find((f) => f.field === v.field && f.kind === "option" && /^f(32|64)$/.test(f.inner));
      const base = (v.base ?? 0).toFixed(1);
      let expr = own ? `props.${own.field}.get()${own.inner === "f32" ? "" : ".map(|x| x as f32)"}.unwrap_or(${base})` : base;
      for (const c of v.conds) {
        const r = this.resolveConds({ token: name, status: "typed", refine: [], conds: [c.cond] }, undefined);
        if (r.ok && r.when.length) expr = `if ${r.when.join(" && ")} { ${c.value.toFixed(1)} } else { ${expr} }`;
        else this.gap("class", `variant ${c.cond} of ${name}`, `${c.cond}:[${name}:..]`);
      }
      out.push(`let ${v.field} = computed(move || -> f32 { ${expr} });`);
      fields.push(v.field);
    }
    out.push(`provide_context(${this.varsType()} { ${fields.join(", ")} });`);
    void j;
    return out;
  }

  /** A root that is its module's group owner provides its data attributes; one its classes test for
   * parts of provides their counts; a part of such a slot counts itself in; a root whose slot other
   * components test with `in-data-[slot=x]:` marks its subtree. */
  provideGroup(j: JsxIR & { k: "el" }) {
    const g = this.groups.find((x) => x.owner === this.c.name);
    // Its props with their enums (another module's, a prop passed on to it: the parts in other
    // components of this module read them by value).
    if (g) this.groupFields.set(this.c.name, new Map(this.fields.map((f) => [f.tsName, { ...f, enumDef: this.enumNamed(f.enumName) }])));
    const h = this.has.find((x) => x.owner === this.c.name);
    // An owner that is a part of its own kind (a ButtonGroup in a ButtonGroup): it counts itself in
    // the one around it before giving its own parts a counter.
    const own = j.attrs.find((a) => a.name === "data-slot" && a.value)?.value;
    if (h && own && h.slots.has(own)) {
      this.prelude.push(`if let Some(h) = use_context::<${this.hasType(h)}>() { h.${snake(own)}.update(|n| *n += 1); cleanup(move || { if let Some(n) = h.${snake(own)}.try_get() { h.${snake(own)}.try_set(n.saturating_sub(1)); } }); }`);
    }
    if (h) {
      const entries = [...[...h.slots].map((sl) => snake(sl)), ...[...(h.data ?? [])].map((d) => snake(d.replace("=", "_")))];
      for (const f of entries) this.prelude.push(`let has_${f} = signal(0u32);`);
      this.prelude.push(`provide_context(${this.hasType(h)} { ${entries.map((f) => `${f}: has_${f}`).join(", ")} });`);
    }
    // Named peers whose enclosing group owner is this component: provide the peer signal struct.
    for (const peer of this.peers.filter((p) => p.owner === this.c.name)) {
      const init: string[] = [];
      if (peer.hover) init.push("hover: signal(false)");
      for (const k of peer.bools.keys()) init.push(`${snake(k)}: signal(false)`);
      for (const [k, info] of peer.enums) init.push(`${snake(k)}: signal(${info.enumName}::${info.defaultVariant})`);
      const line = `provide_context(${peer.type} { ${init.join(", ")} });`;
      if (!this.prelude.includes(line)) this.prelude.push(line);
    }
    // Named peer itself: read the peer context and sync its bool/enum props into it.
    for (const peer of this.peers.filter((p) => p.peer === this.c.name)) {
      const local = `peer_${snake(peer.name)}`;
      if (!this.prelude.some((l) => l.startsWith(`let ${local} `))) {
        this.prelude.push(`let ${local} = use_context::<${peer.type}>();`);
      }
      for (const [k, prop] of peer.bools) {
        const f = this.fields.find((x) => x.tsName === prop);
        if (!f) continue;
        const val = f.kind === "option" ? `props.${f.field}.get().unwrap_or(false)` : `props.${f.field}.get()`;
        const line = `effect(move || { if let Some(p) = ${local} { p.${snake(k)}.set(${val}); } });`;
        if (!this.prelude.includes(line)) this.prelude.push(line);
      }
      for (const [k, info] of peer.enums) {
        const f = this.fields.find((x) => x.tsName === info.prop);
        if (!f) continue;
        const line = `effect(move || { if let Some(p) = ${local} { p.${snake(k)}.set(props.${f.field}.get()); } });`;
        if (!this.prelude.includes(line)) this.prelude.push(line);
      }
    }
    if (g && !(g.exprs && this.prelude.some((l) => l.startsWith(`provide_context(${this.ownerGroupType(g)} {`)))) {
      const fields = [...g.data].map(([k, prop]) => {
        const f = this.fields.find((x) => x.tsName === prop);
        return f ? `${snake(k)}: props.${f.field}` : undefined;
      });
      // A data attribute of an expression: each value parts test, a memo, while its return is shown.
      for (const e of g.exprs ?? []) {
        for (const v of e.values) {
          const id = `grp_${snake(e.k)}_${snake(v)}`;
          if (this.prelude.some((l) => l.startsWith(`let ${id} `))) {
            fields.push(`${snake(e.k)}_${snake(v)}: ${id}`);
            continue;
          }
          try {
            const test = `${g.shown ?? "true"} && (${valueIs(e.expr, v)})`;
            this.prelude.push(`let ${id} = computed(move || ${new Tx(this.txScope()).cond(parse(test))});`);
            fields.push(`${snake(e.k)}_${snake(v)}: ${id}`);
          } catch (err) {
            if (!(err instanceof Todo)) throw err;
            fields.push(undefined);
          }
        }
      }
      // An icon among its children: the first child is not text and there are more children than
      // parts (each part counts itself in), as agentui's alerts put the icon first.
      if (g.svg) {
        const counts = h ? [...h.slots].map((sl) => `has_${snake(sl)}.get()`).join(" + ") : "0";
        this.prelude.push("let lead_svg = signal(false);", "let kids = signal(0u32);", `let svg = computed(move || lead_svg.get() && kids.get() > ${counts});`);
        fields.push("svg");
      }
      // A container query: whether the owner's width passes it, set as it is laid out.
      for (const q of g.queries ?? []) {
        this.prelude.push(`let q_${snake(q)} = signal(false);`);
        fields.push(`q_${snake(q)}`);
      }
      // The owner's props its `*:data-[slot=x]:` classes read, under a variant of its own.
      for (const prop of new Set((g.slotStyles ?? []).map((x) => x.prop).filter((x): x is string => !!x))) {
        const f = this.fields.find((x) => x.tsName === prop);
        fields.push(f ? `${snake(prop)}: props.${f.field}` : undefined);
      }
      // One field per name (a data attribute and a variant's classes may read the same prop).
      const uniq = [...new Map(fields.map((f) => [f?.split(":")[0], f])).values()];
      if (uniq.every(Boolean) && uniq.length) this.prelude.push(`provide_context(${this.ownerGroupType(g)} { ${uniq.join(", ")} });`);
      // Its parts' styles that hold only inside it: its context, with nothing in it.
      else if (!uniq.length && g.slotStyles?.some((x) => !x.prop)) this.prelude.push(`provide_context(${this.ownerGroupType(g)} {});`);
    }
    const slot = j.attrs.find((a) => a.name === "data-slot" && a.value)?.value;
    this.rootSlot = slot;
    // It counts itself in every owner around it that counts its slot or static `data-k="v"`.
    for (const counted of slot ? this.has.filter((x) => x.owner !== this.c.name && x.slots.has(slot)) : []) {
      const ty = this.hasType(counted);
      const line = `if let Some(h) = use_context::<${ty}>() { h.${snake(slot!)}.update(|n| *n += 1); cleanup(move || { if let Some(n) = h.${snake(slot!)}.try_get() { h.${snake(slot!)}.try_set(n.saturating_sub(1)); } }); }`;
      if (!this.prelude.includes(line)) this.prelude.push(line);
    }
    for (const a of j.attrs.filter((x) => x.form === "data" && x.str && x.name !== "data-slot" && x.value)) {
      const key = `${a.name.slice(5)}=${a.value}`;
      const field = snake(key.replace("=", "_"));
      for (const counted of this.has.filter((x) => x.owner !== this.c.name && x.data?.has(key))) {
        const ty = this.hasType(counted);
        const line = `if let Some(h) = use_context::<${ty}>() { h.${field}.update(|n| *n += 1); cleanup(move || { if let Some(n) = h.${field}.try_get() { h.${field}.try_set(n.saturating_sub(1)); } }); }`;
        if (!this.prelude.includes(line)) this.prelude.push(line);
      }
    }
  }

  /** The local holding a group owner's context, read once per part. */
  groupCtx(g: ModuleGroup): string {
    const ty = this.ownerGroupType(g);
    if (!this.prelude.some((l) => l.startsWith(`let grp_${snake(g.name)} `))) this.prelude.push(`let grp_${snake(g.name)} = use_context::<${ty}>();`);
    return `grp_${snake(g.name)}`;
  }

  /** A group owner's data attribute `k` read by a part: `== v` (an enum variant, `true`), or set. */
  groupRead(g: ModuleGroup, k: string, v: string | undefined): string | undefined {
    const ex = g.exprs?.find((x) => x.k === k);
    if (ex) {
      if (!v || !ex.values.has(v)) return undefined;
      const local = this.groupCtx(g);
      return `${local}.is_some_and(|g| g.${snake(k)}_${snake(v)}.get())`;
    }
    const prop = g.data.get(k)!;
    const ty = this.ownerGroupType(g);
    if (!this.prelude.some((l) => l.startsWith(`let grp_${snake(g.name)} `))) this.prelude.push(`let grp_${snake(g.name)} = use_context::<${ty}>();`);
    const ownerFields = this.groupFields.get(g.owner)?.get(prop);
    if (!ownerFields) return undefined;
    const at = `grp_${snake(g.name)}.is_some_and(|g| `;
    if (ownerFields.enumName && v) {
      const e = this.enumNamed(ownerFields.enumName) ?? (ownerFields as FieldDef & { enumDef?: EnumDef }).enumDef;
      const variant = e?.variants.find((x) => x.literal === v);
      return variant ? `${at}g.${snake(k)}.get() == ${e!.name}::${variant.name})` : undefined;
    }
    if (ownerFields.inner === "bool") return v === "false" ? `${at}!g.${snake(k)}.get())` : `${at}g.${snake(k)}.get())`;
    return undefined;
  }

  /** The owner's props by name (their types), for the parts reading its group. */
  groupFields = new Map<string, Map<string, FieldDef>>();

  /** The context type a module's group owner provides. */
  ownerGroupType(g: ModuleGroup): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}${pascal(g.name)}Group`;
    const of = this.groupFields.get(g.owner);
    const fields = [...g.data].map(([k, prop]) => {
      const f = of?.get(prop);
      return `${snake(k)}: Prop<${f?.inner ?? "bool"}>,`;
    });
    if (g.svg) fields.push("svg: Memo<bool>,");
    for (const e of g.exprs ?? []) for (const v of e.values) fields.push(`${snake(e.k)}_${snake(v)}: Memo<bool>,`);
    for (const q of g.queries ?? []) fields.push(`q_${snake(q)}: Signal<bool>,`);
    for (const prop of new Set((g.slotStyles ?? []).map((x) => x.prop).filter((x): x is string => !!x))) fields.push(`${snake(prop)}: Prop<${of?.get(prop)?.kind === "option" ? `Option<${of.get(prop)!.inner}>` : (of?.get(prop)?.inner ?? "bool")}>,`);
    // Visible to the crate: another module's parts may read it (`group-data-[k=v]/name:`).
    this.moduleItems.set(name, `/// What a [\`${g.owner}\`] says of itself to its parts' \`group-*\` and container classes.\n#[derive(Clone, Copy)]\npub(crate) struct ${name} {\n${[...new Set(fields)].map((f) => `pub(crate) ${f}`).join("\n")}\n}`);
    return name;
  }

  /** The context type in which a module owner's parts count themselves. */
  hasType(h: ModuleHas): string {
    const name = `${h.owner}Parts`;
    const fields = [...[...h.slots].map((sl) => snake(sl)), ...[...(h.data ?? [])].map((d) => snake(d.replace("=", "_")))];
    this.moduleItems.set(name, `/// How many of a [\`${h.owner}\`]'s parts of each slot are there (its \`has-*\` classes test them).\n#[derive(Clone, Copy)]\nstruct ${name} {\n${fields.map((f) => `${f}: Signal<u32>,`).join("\n")}\n}`);
    return name;
  }

  /** A read of a module CSS variable: the root's own memo, else the context's (its base without one). */
  varRead(name: string, v: ModuleVar): string {
    if (v.owner === this.c.name) return `${v.field}.get()`;
    if (!this.prelude.some((l) => l.startsWith("let vars "))) this.prelude.push(`let vars = use_context::<${this.varsType()}>();`);
    return `vars.map_or(${(v.base ?? 0).toFixed(1)}, |v| v.${v.field}.get())`;
  }

  /** The owner of style-object variables: a memo of each, given to the module's parts. */
  provideStyleVars(): string[] {
    const mine = [...this.styleVars.values()].filter((v) => v.owner === this.c.name);
    if (!mine.length || !this.styleVarsRead()) return [];
    const out: string[] = [];
    for (const v of mine) {
      try {
        const x = new Tx(this.txScope()).exprAs(parse(v.expr), "f64");
        out.push(`let ${v.field} = computed(move || -> f64 { ${x.code} });`);
      } catch (e) {
        if (!(e instanceof Todo)) throw e;
        this.gaps.push({ component: this.c.name, kind: "todo", what: `style variable ${v.field}: ${e.message}`, ts: v.expr });
        out.push(`let ${v.field} = computed(move || -> f64 { todo!("tsx2rs: style variable") });`);
      }
    }
    out.push(`provide_context(${this.styleVarsType()} { ${mine.map((v) => v.field).join(", ")} });`);
    return out;
  }

  /** Whether some class of the module reads a style-object variable. */
  styleVarsRead(): boolean {
    const text = JSON.stringify(this.file.decls);
    return [...this.styleVars.keys()].some((k) => text.includes(`var(${k})`));
  }

  /** The context type a module's style-object variables travel in (one per module). */
  styleVarsType(): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}StyleVars`;
    const fields = [...this.styleVars.values()].map((v) => `    ${v.field}: Memo<f64>,`).join("\n");
    this.moduleItems.set(name, `/// The CSS variables a [\`${[...this.styleVars.values()][0].owner}\`]'s style sets for its parts' classes.\n#[derive(Clone, Copy)]\nstruct ${name} {\n${fields}\n}`);
    return name;
  }

  /** A read of a style-object variable: the owner's memo, or the context its parts find. */
  styleVarRead(name: string): string | undefined {
    const v = this.styleVars.get(name);
    if (!v) return undefined;
    if (v.owner === this.c.name) return `${v.field}.get()`;
    if (!this.prelude.some((l) => l.startsWith("let style_vars "))) this.prelude.push(`let style_vars = use_context::<${this.styleVarsType()}>();`);
    return `style_vars.map_or(0.0, |v| v.${v.field}.get())`;
  }

  /** `calc(0.5+var(--x)*0.5)` (numbers, the four operators, parentheses, style-object variables) as
   * a Rust `f64` expression; undefined for any other form. */
  calcValue(expr: string): string | undefined {
    const reads: string[] = [];
    let ok = true;
    const shape = expr.replace(/var\((--[\w-]+)\)/g, (_, n: string) => {
      const r = this.styleVarRead(n);
      if (!r) ok = false;
      reads.push(r ?? "");
      return `@${reads.length - 1}@`;
    });
    if (!ok || !/^[\d.+\-*/()\s@]+$/.test(shape)) return undefined;
    return shape
      .replace(/\s+/g, "")
      .replace(/(?<![\d.@])(\d+)(?![\d.@])/g, "$1.0")
      .replace(/([+\-*/])/g, " $1 ")
      .replace(/@(\d+)@/g, (_, i: string) => `(${reads[Number(i)]})`);
  }

  /** The context type a module's CSS variables travel in (one per module). */
  varsType(): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}Vars`;
    const fields = [...this.vars.values()].map((v) => `${v.field}: Memo<f32>,`).join("\n");
    this.moduleItems.set(name, `/// The CSS variables a [\`${[...this.vars.values()][0].owner}\`] gives its parts, in points.\n#[derive(Clone, Copy)]\nstruct ${name} {\n${fields}\n}`);
    return name;
  }

  /** An element's text color as an icon tone (`IconTone::PrimaryForeground`), if it sets one. */
  inkOf(parts: StylePart[], j: JsxIR & { k: "el" }): { tone: string; state?: string } | undefined {
    const toneOf = this.t.icon?.toneOf;
    if (!toneOf) return undefined;
    const color = (p: StylePart) => {
      const a = p.lowered.call?.method === "text_color" ? p.lowered.call.args[0] : undefined;
      return a?.k === "color" ? toneOf(a.token) : undefined;
    };
    const plain = parts.filter((p) => !p.when && !p.lowered.element && !p.lowered.refine.length && p.lowered.token !== "(base text color)");
    const own = plain.map(color).filter(Boolean).pop();
    if (own) return { tone: own };
    // A cva group setting the text color per variant: a match on its enum.
    for (const a of j.attrs) {
      const calls: ClassIR[] = a.form === "class" && a.class ? (a.class.k === "cn" ? a.class.args : [a.class]) : [];
      for (const c of calls) {
        if (c.k !== "variants") continue;
        const decl = this.variantsDecls.get(c.fn);
        for (const [key, group] of Object.entries(decl?.variants ?? {})) {
          const f = this.fields.find((f) => f.tsName === key);
          const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
          if (!f || !e) continue;
          const arms = e.variants.map((v) => {
            const classes = (group[v.literal] ?? "").split(/\s+/);
            const svg = classes.findLast((t) => t.startsWith("*:[svg]:text-"))?.slice("*:[svg]:text-".length);
            if (svg && svg !== "current") return { v, tone: toneOf(svg) };
            const tok = classes.findLast((t) => /^text-[\w-]+$/.test(t));
            return { v, tone: tok ? toneOf(tok.slice(5)) : undefined };
          });
          if (!arms.some((x) => x.tone)) continue;
          return { tone: `match props.${f.field}.get() { ${arms.map((x) => `${e.name}::${x.v.name} => ${x.tone ?? toneOf("foreground")},`).join(" ")} }` };
        }
      }
    }
    // Under a state only (a checkbox's `data-checked:text-primary-foreground`): its indicator,
    // drawn only in that state.
    const st = parts.find((p) => !p.when && !p.lowered.element && p.lowered.refine.length === 1 && color(p));
    if (st) return { tone: color(st)!, state: st.lowered.refine[0] };
    return undefined;
  }

  /** A part's classes as a class string nsh's parser applies with the element's states: base-ui's
   * data attributes as nsh's states (`data-checked:` → `checked:`, `data-unchecked:` the rest),
   * `data-[k=v]:`/`group-data-[k=v]/x:` and `aria-invalid:` as conditions on the props, `calc()`
   * evaluated (rem at 16px, `100%` the part's size under the same condition); what nsh cannot
   * apply (pseudo-elements, peers, other elements' states, cursors) is dropped and reported. */
  /** `open`: the caller appends to the string (an app's class). */
  partClasses(method: string, tokens: string[], open = false): string {
    type Tok = { cond: string[]; cls: string };
    const out: Tok[] = [];
    const states: Record<string, string | null> = { "data-checked": "checked", "data-unchecked": null, "data-disabled": "disabled", dark: "dark", "focus-visible": "focus-visible", active: "active", hover: "hover" };
    for (const tok of tokens) {
      const sv = splitVariants(tok);
      let u = sv.pop()!;
      // Switch binds these dimensions and the thumb's travel to font_scale.
      // App classes take precedence over the typed styles of a native part.
      if (this.c.name === "Switch" && /^(w|h|size|translate-x)-/.test(u)) continue;
      // The host owns keyboard focus; the track follows its named group.
      if (this.c.name === "Switch" && sv.includes("focus-visible")) continue;
      const cond: string[] = [];
      const pre: string[] = [];
      let ok = true;
      for (const v of sv) {
        const d = v.match(/^(?:group-)?data-\[([\w-]+)=([\w-]+)\](?:\/[\w-]+)?$/);
        const f = d && this.fields.find((f) => f.tsName === d[1]);
        const e = f?.enumName ? this.enumNamed(f.enumName) : undefined;
        const variant = e?.variants.find((x) => x.literal === d![2]);
        if (f && variant) cond.push(`props.${f.field}.get() == ${e!.name}::${variant.name}`);
        else if (v === "aria-invalid" && this.fields.some((f) => f.tsName === "invalid")) cond.push(`props.${this.fields.find((f) => f.tsName === "invalid")!.field}.get()`);
        else if (v in states) {
          if (states[v]) pre.push(states[v]!);
        } else ok = false;
      }
      if (/^(peer|group)(\/[\w-]+)?$/.test(u) || /^cursor-/.test(u) || /^-?inset-[xy]?-/.test(u) && sv.includes("after")) ok = false;
      if (!ok) {
        this.gap("class", "a part class nsh cannot apply", tok);
        continue;
      }
      out.push({ cond, cls: [...pre, u].join(":"), unchecked: sv.includes("data-unchecked") } as Tok);
    }
    // `data-unchecked:x` is the part's look while unchecked: its plain classes setting the same
    // property hold while checked (`bg-background data-unchecked:bg-muted-foreground`).
    const key = (c: string) => c.replace(/^([a-z]+(?:-[xy])?)-.*$/, "$1");
    for (const o of out as (Tok & { unchecked?: boolean })[]) {
      if (!o.unchecked) continue;
      for (const p of out as (Tok & { unchecked?: boolean })[]) if (p !== o && !p.unchecked && !p.cls.includes(":") && key(p.cls) === key(o.cls) && p.cond.join() === o.cond.join()) p.cls = `checked:${p.cls}`;
    }
    // calc(): rem at 16px; 100% is the part's own size under the same conditions (size-N).
    const sizeUnder = (cond: string[]) => {
      const t = out.find((o) => /^size-([\d.]+)$/.test(o.cls) && o.cond.every((c) => cond.includes(c)));
      return t ? Number(t.cls.match(/^size-([\d.]+)$/)![1]) * 4 : undefined;
    };
    for (const o of out) {
      const m = o.cls.match(/^(.*?)\[calc\((.+)\)\]$/);
      if (!m) continue;
      const pct = sizeUnder(o.cond);
      const expr = m[2].replace(/([\d.]+)rem/g, (_, n) => String(Number(n) * 16)).replace(/([\d.]+)px/g, "$1").replace(/([\d.]+)%/g, (_, n) => (pct === undefined ? "NaN" : String((Number(n) / 100) * pct)));
      let v: number;
      try {
        v = /^[\d.+\-*/ ()]+$/.test(expr) ? Number(new Function(`return (${expr});`)()) : NaN;
      } catch {
        v = NaN;
      }
      if (Number.isNaN(v)) {
        this.gap("class", "a calc() of a part class", o.cls);
        o.cls = "";
      } else o.cls = `${m[1]}[${Math.round(v * 100) / 100}px]`;
    }
    const always = out.filter((o) => !o.cond.length && o.cls).map((o) => o.cls);
    const groups = new Map<string, string[]>();
    for (const o of out) if (o.cond.length && o.cls) groups.set(o.cond.join(" && "), [...(groups.get(o.cond.join(" && ")) ?? []), o.cls]);
    // A few conditions: each combination's class string is a constant (no string built per change;
    // nsh parses each distinct string once).
    // Conditions on one enum value are one dimension (its variants, else none); bools another each.
    const dims: { read: string; arms: { pat: string; cond?: string }[] }[] = [];
    for (const c of groups.keys()) {
      const eq = c.match(/^(.+) == ([\w:]+)$/);
      const d = eq ? dims.find((x) => x.read === eq[1]) : undefined;
      if (eq && d) d.arms.splice(d.arms.length - 1, 0, { pat: eq[2], cond: c });
      else if (eq) dims.push({ read: eq[1], arms: [{ pat: eq[2], cond: c }, { pat: "_" }] });
      else dims.push({ read: c, arms: [{ pat: "true", cond: c }, { pat: "false" }] });
    }
    // Every variant named: no `_` arm.
    for (const d of dims) {
      const named = d.arms.filter((a) => a.cond && a.pat.includes("::"));
      const e = named.length ? this.enumNamed(named[0].pat.split("::")[0]) : undefined;
      if (e && named.length === e.variants.length) d.arms = d.arms.filter((a) => a.pat !== "_");
    }
    const combos = dims.reduce((n, d) => n * d.arms.length, 1);
    if (!open && combos <= 8) {
      if (!dims.length) return `.${method}(Some(SharedString::from(${JSON.stringify(always.join(" "))})))`;
      const arms: string[] = [];
      const walk = (i: number, pats: string[], on: string[]) => {
        if (i === dims.length) {
          const cls = [...always, ...on.flatMap((c) => groups.get(c)!)].join(" ");
          arms.push(`(${pats.join(", ")},) => ${JSON.stringify(cls)},`);
          return;
        }
        for (const a of dims[i].arms) walk(i + 1, [...pats, a.pat], a.cond ? [...on, a.cond] : on);
      };
      walk(0, [], []);
      return `.${method}(move || Some(SharedString::from(match (${dims.map((d) => `${d.read},`).join(" ")}) { ${arms.join(" ")} })))`;
    }
    const pushes = [...groups].map(([c, cls]) => `if ${c} {\nc.push_str(${JSON.stringify(` ${cls.join(" ")}`)});\n}\n`).join("");
    return `.${method}(move || {\nlet mut c = String::from(${JSON.stringify(always.join(" "))});\n${pushes}Some(SharedString::from(c))\n})`;
  }

  /** The context type a group's value travels in to its members (one per module). */
  groupType(rust: string): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}Value`;
    this.moduleItems.set(name, `/// The value a group gives its members: the checked one, whether all are disabled, and how a member asks to be checked.\n#[derive(Clone, Copy)]\nstruct ${name} {\nvalue: Memo<${rust}>,\ndisabled: Option<Prop<bool>>,\nselect: Stored<std::rc::Rc<dyn Fn(${rust})>>,\n}`);
    return name;
  }

  /** The context type a multi-part file's anchor travels in (one per module). */
  anchorType(): string {
    const name = `${pascal(this.file.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}Anchor`;
    this.moduleItems.set(name, `/// The element a [\`${this.c.name}\`]'s parts place their overlay against.\n#[derive(Debug, Clone, Copy)]\nstruct ${name}(ElementRef);`);
    return name;
  }

  /** A field the compiler adds (a platform mapping's), once. */
  /** A hint overlay its trigger holds (nsh's `tooltip`, as nsh-base's Tooltip is): the pointer
   * resting on the trigger (the keyboard's focus, off macOS) shows it after `delay`; `open`
   * controls it, `disabled` keeps it hidden, and `OpenChange` reports what the core asks. */
  holdHint(extra: string[]) {
    const open = this.addField({ tsName: "open", rust: "Option<bool>", doc: "Shown (controlled); without it the pointer and the focus decide." });
    const delay = this.addField({ tsName: "delay", rust: "f64", doc: `Milliseconds the pointer rests on the trigger before it shows (default ${this.api?.delay ?? "0"}, agentui's TooltipProvider's).` });
    delay.attrs = [`#[prop(default = ${Number(this.api?.delay ?? 0).toFixed(1)})]`];
    const dis = this.addField({ tsName: "disabled", rust: "bool", doc: "No tooltip: it never shows." });
    dis.attrs = ["#[prop(default)]"];
    if (!this.events.some((e) => e.name === "OpenChange")) this.events.push({ name: "OpenChange", doc: "The pointer or the focus asks it to show or hide (`onOpenChange`): set `open` to follow it.", args: { name: "open", rust: "bool" } });
    // What the core shows it for, unless `open` says (the core reports no show it was told to make).
    // Suppress trigger tooltips while a dropdown/context menu is open so Escape cancels the menu first.
    this.prelude.push(
      "let asked = signal(false);",
      "let menu_open = crate::popup::menu_open_signal();",
      `let suppressed = move || props.${dis.field}.get() || menu_open.get();`,
      `let (mounted, progress) = crate::shell::motion::hint(move || !suppressed() && props.${open.field}.get().unwrap_or_else(|| asked.get()));`,
      "let shown = move || !suppressed() && mounted.get();",
    );
    // Made each time it shows (a `when` placing the children again needs them made again).
    this.lazyChildren = true;
    extra.unshift(
      // Out of its trigger's flow, as a portal is: not its holder's `white-space`.
      ".whitespace_normal()",
      `.hint(move || std::time::Duration::from_secs_f64(props.${delay.field}.get().max(0.0) / 1000.0))`,
      ".hint_open(move || Some(shown()))",
      ".bind_opacity(&progress).bind_scale(&progress.interpolate(&[0.0, 1.0], &[0.95, 1.0]))",
      `.on_hint_show(move |_: &nsh_core::element::HintReason| { asked.set(true); cx.emit(${this.c.name}Event::OpenChange(true)); })`,
      `.on_hint_hide(move |_: &nsh_core::element::HintReason| { asked.set(false); cx.emit(${this.c.name}Event::OpenChange(false)); })`,
    );
    this.moduleItems.set(`${this.c.name}Element`, `/// As an element's \`tooltip\` it is the hint overlay itself, not one inside the core's.\nimpl nsh_core::element::IntoTooltip for ${this.c.name}Element {\nfn apply_tooltip(self, node: &mut nsh_core::element::ElNode) {\nnsh_core::element::__hint_tooltip(node, self.into_element());\n}\n}`);
  }

  /** A popup holding its trigger (the TSX library's Popover and HoverCard): the Root's open state
   * (crate::popup::Popup::root, which its Title and Description name) and the app's trigger, in
   * the Content's component; for a hover card, the trigger's delays. */
  holdPopup(hover: boolean) {
    this.addField({ tsName: "trigger", rust: "Option<Slot>", doc: hover ? "The element the pointer rests on to open it." : "The element that opens it (a Button)." });
    const open = this.addField({ tsName: "open", rust: "Option<bool>", doc: "Open (controlled; `defaultOpen` without it)." });
    const dflt = this.addField({ tsName: "defaultOpen", rust: "bool", doc: "Open at first, uncontrolled." });
    dflt.attrs = ["#[prop(default)]"];
    if (!this.events.some((e) => e.name === "OpenChange")) this.events.push({ name: "OpenChange", doc: "It opened or closed (`onOpenChange`).", args: { name: "open", rust: "bool" }, react: "onOpenChange" });
    this.prelude.unshift(`let popup = crate::popup::Popup::held(move || props.${open.field}.get(), untracked(|| props.${dflt.field}.get()), move |open| cx.emit(${this.c.name}Event::OpenChange(open)), ${hover});`);
    if (hover) {
      const d = this.api?.delays ?? {};
      const delay = this.addField({ tsName: "delay", rust: "f64", doc: "How long the pointer rests on the trigger before it opens, in milliseconds (base-ui's `delay`)." });
      delay.attrs = [`#[prop(default = ${Number(d.delay ?? 600).toFixed(1)})]`];
      const close = this.addField({ tsName: "closeDelay", rust: "f64", doc: "How long it stays once the pointer left the trigger and the card, in milliseconds (base-ui's `closeDelay`): time to move onto the card." });
      close.attrs = [`#[prop(default = ${Number(d.closeDelay ?? 300).toFixed(1)})]`];
      this.prelude.splice(1, 0, `effect(move || { popup.set_delay(std::time::Duration::from_millis(props.${delay.field}.get() as u64)); popup.set_close_delay(std::time::Duration::from_millis(props.${close.field}.get() as u64)); });`);
    }
  }

  /** Classes a held popup's `class` prop takes, as the string its run-time classes read: the
   * literal tokens (those on its own children, `[&>x]:`, are its own business) and the caller's
   * class props after them (`cn("w-72 p-0", sheetClassName)`). */
  classString(c: ClassIR | undefined): string | undefined {
    const lits: string[] = [];
    const refs: string[] = [];
    let wrapper = false;
    const walk = (x: ClassIR | undefined): boolean => {
      if (!x) return true;
      if (x.k === "lit") return (lits.push(...x.v.split(/\s+/).filter((t) => t && !t.startsWith("[&"))), true);
      if (x.k === "cn") return x.args.every(walk);
      if (x.k === "ref") {
        const p = this.c.props.find((q) => q.name === x.name || q.local === x.name);
        // The wrapper's own `className` (`cn("..", className)` around another module's held part,
        // agentui's MenubarContent): its `class`, and the classes the popup can take.
        if (!p && x.name === "className") {
          wrapper = true;
          refs.push(this.addField({ tsName: "class", rust: "Option<SharedString>", doc: "Classes for its popup." }).field);
          return true;
        }
        if (!p || !/string/.test(p.ts)) return false;
        refs.push(this.addField({ tsName: p.name, rust: "Option<SharedString>", doc: `agentui's \`${p.name}\`: classes for its popup.` }).field);
        return true;
      }
      return false;
    };
    if (!walk(c)) return undefined;
    const text = (wrapper ? lits.filter((tok) => {
      const l = this.t.lowerToken(tok);
      const ok = l.status === "typed" && !l.conds.length;
      if (!ok && l.status !== "ignored") this.gap("class", "a popup class nsh's popup cannot apply", tok);
      return ok;
    }) : lits).join(" ");
    if (!refs.length) return `move || Some(SharedString::from(${JSON.stringify(text)}))`;
    return `move || Some(SharedString::from(format!("${text.replace(/[{}]/g, "$&$&")}${" {}".repeat(refs.length)}", ${refs.map((r) => `props.${r}.get().unwrap_or_default()`).join(", ")})))`;
  }

  addField(a: { tsName: string; rust: string; doc: string; rename?: string }): FieldDef {
    let f = this.fields.find((f) => f.tsName === a.tsName);
    if (!f) {
      const kind = a.rust === "bool" ? "bool" : a.rust.startsWith("Option<") ? "option" : "value";
      f = { tsName: a.tsName, field: rustIdent(snake(a.tsName)), rust: `Prop<${a.rust}>`, inner: a.rust.replace(/^Option<(.*)>$/, "$1"), doc: a.doc, attrs: a.rename ? [`#[prop(rename = "${a.rename}")]`] : [], kind };
      this.fields.push(f);
    }
    return f;
  }

  emit(): string {
    // A held popup's content is made each time it opens: closed, it costs nothing.
    if (this.api?.held === "popup" || this.api?.held === "dialog") this.lazyChildren = true;
    this.props();
    let body = this.api?.native ? this.native() : this.body();
    // React facts can contain nodes. Retain the text API and let Rust callers supply
    // the same slot as a node when a status contains an icon or styled text.
    if (this.c.name === "ViewerFrame") {
      const facts = 'self::viewer_facts().facts(given).test_id("viewer-facts")';
      const shownFacts = '!props.status_bar.get() && !docked() && props.slot_nodes.with(|n| n.has("facts")) || !shown().is_empty()';
      body = body.replaceAll("(given().len() as f64) > 0.0", '(props.slot_nodes.with(|n| n.has("facts")) || !given().is_empty())')
        .replaceAll("when(move || (shown().len() as f64) > 0.0,", `when(move || ${shownFacts},`)
        .replaceAll("(shown().len() as f64) > 0.0", `(${shownFacts})`)
        .replaceAll(facts, 'crate::components::viewer_parts::frame_facts(given, props.slot_nodes)')
        .replaceAll('self::viewer_facts().facts(shown).test_id("viewer-facts")', 'crate::components::viewer_parts::frame_facts(shown, props.slot_nodes)');
    }
    if (this.needsChildren && !this.fields.some((f) => f.tsName === "children")) {
      this.fields.push({ tsName: "children", field: "children", rust: "Prop<Children>", inner: "Children", doc: this.lazyChildren ? "Its content, made each time it opens." : "Its content.", attrs: this.lazyChildren ? ["#[prop(lazy)]"] : [], kind: "value" });
    }
    const n = this.c.name;
    if (this.hasTests.size) {
      const ownTests = [...this.hasTests];
      const peerTests = [...new Set([...JSON.stringify(this.file.decls).matchAll(/(?<![\w-])peer-data-\[([\w-]+)=([\w-]+)\]:/g)].map((m) => `${m[1]}=${m[2]}`).filter((k) => this.t.hasData?.has(k) && !this.hasTests.has(k)))];
      const allTests = [...ownTests, ...peerTests];
      const binds = allTests.map((t) => `${this.hasTests.has(t) ? "" : "_"}has_${t.split("=").map(snake).join("_")}`);
      // Count a button in its parent before its own icon counts shadow that context.
      const afterButton = this.prelude.indexOf('crate::has::count("button", || true);') + 1;
      this.prelude.splice(afterButton, 0, `let [${binds.join(", ")}] = crate::has::provide([${allTests.map((t) => JSON.stringify(t)).join(", ")}]);`);
    }
    // An owner whose classes style its children by place: its registry (crate::places), the
    // classes a function of each child's place.
    let bodyOut = body;
    if (this.c.name === "Popover") {
      bodyOut = bodyOut
        .replace(".popup_dialog()", ".popup_dialog().focusable(true)")
        .replace(".child(props.children)", ".child(props.children).child(crate::popup::popover_focus_end())");
    }
    if (this.c.name === "NavigationMenuIndicator") bodyOut = `crate::shell::navigation_menu::indicator(${bodyOut})`;
    if (this.c.name === "FloatingButton") {
      bodyOut = `crate::shell::motion::floating(${bodyOut}, props.visible)`;
    }
    if (this.c.name === "MenubarTrigger") this.prelude.push("crate::popup::menubar_trigger(props.disabled);");
    if (this.c.name === "Menubar") this.prelude.push("crate::popup::provide_menubar();");
    if (this.c.name === "SidebarMenuButton") {
      this.prelude.push(
        "let hint_anchor = element_ref();",
        "let hint_focus = signal(false);",
        "hint_anchor.on_focus_in(move || hint_focus.set(true));",
        "hint_anchor.on_focus_out(move || hint_focus.set(false));",
      );
      bodyOut = bodyOut.replaceAll(".tooltip(super::tooltip::tooltip()", ".element_ref(&hint_anchor).tooltip(super::tooltip::tooltip().open(move || hint_focus.get().then_some(true)).on_open_change(move |open: &bool| { if !open { hint_focus.set(false); } })");
    }
    if (n === "Field") {
      const disabled = this.addField({ tsName: "disabled", rust: "bool", doc: "Dim the field's label and title." });
      disabled.attrs = ["#[prop(default)]"];
      this.prelude.push(`provide_context(crate::label::FieldDisabled(props.${disabled.field}));`);
    }
    if (n === "FieldLabel") {
      // A plain label has no focus ring. Share the card's reactive has-field
      // condition so the switch only defers focus styling to a painted card.
      this.moduleItems.set("label_draws_focus", `pub(super) fn label_draws_focus() -> impl Fn() -> bool + Copy {
        let label = use_context::<FieldLabelParts>();
        move || label.is_some_and(|parts| parts.field.get() > 0)
      }`);
    }
    if (n === "FieldLabel" || n === "FieldTitle") {
      this.prelude.push("let disabled = use_context::<crate::label::FieldDisabled>();");
      bodyOut += ".style_when(move || disabled.is_some_and(|field| field.0.get()), |s| s.opacity(0.5))";
    }
    if (n === "FieldSet") {
      this.prelude.push("let legends = signal(Vec::new());");
      bodyOut = bodyOut.replace(".child(props.children)", `.children_each(props.children, move |child, position| {
        crate::node::provided(move || provide_context(crate::label::FieldSibling { child, position, legends }), || child)
      })`);
    }
    if (n === "FieldLegend") {
      this.prelude.push("if let Some(part) = crate::label::FieldSibling::direct(cx.__host()) { part.mark_legend(move || props.variant.get() == FieldLegendVariant::Legend); }");
    }
    if (n === "FieldDescription") {
      this.prelude.push("let field = use_context::<FieldFieldGroup>();", "let legend = crate::label::FieldSibling::direct(cx.__host());", "let available = signal(0.0f32);");
      bodyOut = bodyOut.replace(`${this.t.textRun}.child(child)`, `${this.t.textRun}.child(child).when_some(field, |run, f| crate::label::balance_description(run, available, move || f.orientation.get() == FieldOrientation::Horizontal))`);
      bodyOut += `.when(field.is_some(), |v| v.on_layout(move |b: &Bounds<Points>| available.set(b.size.width.0)))
        .style_when(move || legend.is_some_and(|part| part.follows_legend()), |s| s.mt(px(-crate::theme::space(2.0))))`;
    }
    if (n === "InputGroup") {
      this.prelude.push("provide_context(props.size);");
      bodyOut += `.focus_within(|s| s.style_with(move |s| if field_group.holds("contenteditable") && !field_group.invalid() {
        s.ring(px(0.0)).border_color(color::ring().opacity(0.5))
      } else { s }))`;
    }
    if (n === "InputGroupAddon") {

      bodyOut += `.style_with(move |s| match props.align.get() {
        InputGroupAddonAlign::InlineStart => s.ml(px(addon.margin())),
        InputGroupAddonAlign::InlineEnd => s.mr(px(addon.margin())),
        _ => s,
      })`;
    }

    if (n === "InputGroupInput" || n === "InputGroupTextarea") {
      this.prelude.push("let group_size = use_context::<Prop<InputGroupSize>>();");
      bodyOut += `.style_with(move |s| if group_size.is_some_and(|size| size.get() == InputGroupSize::Lg) {
        s.text_size(px(number::text_base())).line_height(LineHeight::Points(px(number::leading_base())))
      } else { s })`;
    }
    if (n === "Switch") {
      // Keyboard focus belongs to the switch host. nsh-base projects checked,
      // disabled and active to the track, but not focus-visible.
      this.prelude.push(
        "let label_draws_focus = super::field::label_draws_focus();",
        "let scale = || nsh_core::element::font_scale() * crate::theme::number::text_sm() / 14.0;",
        "let thumb = move || scale() * if props.size.get() == SwitchSize::Sm { 12.0 } else { 16.0 };",
        "let height = move || thumb() + if props.size.get() == SwitchSize::Sm { 2.0 } else { 2.4 };",
      );
      bodyOut += `
        .hit_slop(move || {
            let unit = px(scale() * 4.0);
            EdgeInsets { left: unit * 3.0, right: unit * 3.0, top: unit * 2.0, bottom: unit * 2.0 }
        })
        .disabled_style(|s| s.cursor(nsh_core::Cursor::NotAllowed))
        .style_with(move |s| s.w(px(thumb() * 2.0)).h(px(height())))
        .rounded_full()
        .focus_visible(|s| s.style_with(move |s| {
            if label_draws_focus() || props.invalid.get() { s } else {
                s.ring(px(3.0)).ring_color(crate::theme::color::ring().opacity(0.5))
            }
        }))
        .track_style(|s| s.size_full().group_focus_visible_named("nsh-switch", |s| s.style_with(move |s| {
            if label_draws_focus() || props.invalid.get() { s } else { s.border_color(crate::theme::color::ring()) }
        })))
        .thumb_style(|s| s.style_with(move |s| {
            let checked = props.checked.get().unwrap_or_else(|| checked_own.get());
            let offset = if checked { thumb() - 2.0 } else { 0.0 };
            s.size(px(thumb())).translate_x(px(offset))
        }))`;
    }
    // An owner some of whose parts have a CSS `order` (an add-on's `order-first`): laid out by it.
    const orderOwner = (this.t.places ?? []).find((x) => x.owner === n && x.file === this.file.file && x.ordered);
    if (orderOwner) {
      // Its direction: where its own classes make it a column.
      const col = this.ownParts.filter((p) => p.lowered.call?.method === "flex_col").map((p) => p.when ?? "true");
      const vertical = col.length ? col.map((c) => `(${c})`).join(" || ") : "false";
      this.placeStyles.push({ owner: ["p.ordered()", `(${vertical})`], place: [], call: ".row_start(p.track())" }, { owner: ["p.ordered()", `!(${vertical})`], place: [], call: ".col_start(p.track())" });
      bodyOut = `${bodyOut}.style_with(move |s| places.layout(s, ${vertical}))`;
    }
    if (this.placeStyles.length) {
      const ty = `${n}Places`;
      this.moduleItems.set(ty, `/// The kind of [\`${n}\`]'s places (crate::places): its children by place.\npub struct ${ty};`);
      this.uses.add("StyleRefinement");
      const exprs = this.placeStyles.map((ps) => {
        const c = [...ps.owner, ...ps.place];
        return c.length ? `if ${c.join(" && ")} { s${ps.call} } else { s }` : `s${ps.call}`;
      });
      const lines = [...exprs.slice(0, -1).map((e) => `let s = ${e};`), exprs[exprs.length - 1]];
      this.prelude.push(`${orderOwner ? "let places = " : ""}crate::places::provide::<${ty}>(move |p: &crate::places::Place, s: StyleRefinement| { let _ = p; ${lines.join(" ")} });`);
    }
    // A part of such an owner: it registers its element and takes its styles by its place.
    let placeRef = "None";
    const rootJsx = this.c.returns.map((r) => r.jsx).find((j) => j?.k === "el") as (JsxIR & { k: "el" }) | undefined;
    const ownSlot = rootJsx?.attrs.find((a) => a.name === "data-slot" && a.value)?.value;
    for (const pl of ownSlot ? (this.t.places ?? []).filter((x) => x.parts.includes(ownSlot) && x.owner !== n) : []) {
      // Its root's own ref, when it has one (an element carries one ref): else one for its place.
      const firstChild = body.search(/\.child\(|\.children_each\(/);
      const head = firstChild < 0 ? body : body.slice(0, firstChild);
      const own = /^[\w:]+\(\)/.test(body) ? head.match(/\.element_ref\(&(\w+)\)/)?.[1] : undefined;
      // Its CSS `order` (`order-first`, an arm's `order-last`) and whether it grows (`flex-1`).
      const order = this.orderOf(rootJsx);
      const grow = classLits(rootJsx?.attrs.find((a) => a.form === "class")?.class).includes("flex-1");
      this.prelude.push(`let place = crate::places::take::<super::${pl.module}::${pl.owner}Places>(${own ? `Some(${own})` : "None"}, ${order}, ${grow});`);
      if (!own) this.prelude.push("let place_node = place.as_ref().map(|(p, _)| p.node());");
      // A root that is another module's component keeps its own refs: its place goes unattached
      // (the owner then orders it by its mount, last among ties of its `order`).
      // (only one that is itself a part of an owner: its own root carries its ref, an Input's).
      const inner = rootJsx?.tagKind === "component" ? this.t.component?.(rootJsx.module ?? "", rootJsx.tag) : undefined;
      const innerSlot = inner ? (this.t.decl?.(rootJsx!.module ?? "", rootJsx!.tag)?.returns.map((r) => r.jsx).find((j) => j?.k === "el") as (JsxIR & { k: "el" }) | undefined)?.attrs.find((a) => a.name === "data-slot" && a.value)?.value : undefined;
      const component = /^super::\w+::\w+\(\)/.test(body) && !!innerSlot && !!this.t.places?.some((x) => x.parts.includes(innerSlot));
      // Outside an owner nothing more than the lookup: no ref, no binding.
      placeRef = own ? `Some(${own})` : component ? placeRef : "place_node";
      if (n === "FieldDescription") {
        this.prelude.push("let description_place = place.as_ref().map(|(part, _)| part.clone());");
        bodyOut += ".style_when(move || place_node.is_some() && field.is_some_and(|f| f.orientation.get() == FieldOrientation::Horizontal), |s| s.flex_1().min_w_0()).style_when(move || description_place.as_ref().is_some_and(|part| part.penultimate()), |s| s.mt(px(-crate::theme::space(1.0))))";
      }
      bodyOut = `${bodyOut}${own || component ? "" : ".when_some(place_node, |e, n| e.element_ref(&n))"}.when_some(place, |e, place| e.style_with(move |s| crate::places::style(&place, s)))`;
    }
    if (n === "InputGroupAddon") {
      this.prelude.push("let addon = crate::text_input::addon();");
      bodyOut = bodyOut.replace("else { child.into_element() }", "else { addon.place(child) }");
    }
    if (["Button", "InputGroupButton", "Kbd"].includes(n)) {
      this.prelude.push(`crate::text_input::addon_child(${n !== "Kbd"}, cx.__host());`);
    }
    // A FieldDescription or FieldError: its element (its place's ref, else one of its own)
    // describes its Field's control.
    if (this.describes) {
      const shown = this.describes.shown ?? "true";
      this.prelude.push(`let described = crate::label::describes(crate::label::Description::${this.describes.kind}, ${placeRef}, move || ${shown});`);
      bodyOut = `${bodyOut}.when_some(described, |e, n| e.element_ref(&n))`;
    }
    // JSX a generated caller gives its slots: one prop more,
    // `slot_nodes`, and each slot read as the app's slot or that node.
    if (this.t.slotNodes?.has(`${this.file.file}#${n}`)) {
      const slots = this.fields.filter((f) => f.inner === "Slot" && this.c.props.some((p) => p.name === f.tsName));
      if (slots.length) {
        const rw = (code: string) => {
          for (const f of slots) {
            const args = `props.${f.field}, props.slot_nodes, ${JSON.stringify(f.tsName)}`;
            const at = `props\\.${f.field}\\.`;
            code = code
              .replace(new RegExp(`${at}get\\(\\)\\.is_some\\(\\)|${at}with\\(Option::is_some\\)`, "g"), `crate::node::given(${args})`)
              .replace(new RegExp(`${at}place\\(\\|e\\| e\\)`, "g"), `crate::node::place(${args})`)
              .replace(new RegExp(`${at}get\\(\\)\\.map\\(\\|s\\| s\\.element\\(\\)\\.into_element\\(\\)\\)`, "g"), `crate::node::take(${args})`);
          }
          return code;
        };
        bodyOut = rw(bodyOut);
        this.prelude = this.prelude.map(rw);
        this.fields.push({ tsName: "slotNodes", field: "slot_nodes", rust: "Prop<crate::node::Nodes>", inner: "crate::node::Nodes", doc: "What a Rust caller gives its slots as nodes, made where they are placed (a generated caller's JSX; TSX gives the slots themselves).", attrs: ["#[prop(default)]"], kind: "value", quiet: true });
      }
    }
    // A prop nothing reads (`alignOffset`: no lowering): not declared. Each prop is a node per
    // instance; one that does nothing costs every row and promises what it does not do.
    if (this.retyped.size) {
      const re = new RegExp(`\\b(${[...this.retyped.keys()].map((k) => k.replace(/:/g, ":")).join("|")})\\b`, "g");
      this.prelude = this.prelude.map((l) => l.replace(re, (m) => this.retyped.get(m) ?? m));
      bodyOut = bodyOut.replace(re, (m) => this.retyped.get(m) ?? m);
    }
    const used = bodyOut + this.prelude.join("\n");
    this.fields = this.fields.filter((f) => {
      if (this.api?.native === "resizable" || this.api?.native === "resizable-panel") return true;
      if (f.tsName === "children" || new RegExp(`props\\s*\\.\\s*${f.field}\\b`).test(used)) return true;
      if (!f.quiet) this.gaps.push({ component: n, kind: "class", what: "a prop nothing reads, not declared", ts: f.tsName });
      return false;
    });
    const fields = this.fields.map((f) => `/// ${f.doc}\n${f.attrs.map((a) => `${a}\n`).join("")}pub ${f.field}: ${f.rust},`).join("\n");
    const doc = `agentui's \`${n}\`.`;
    return [
      `/// The props of [\`${n}\`].`,
      "#[derive(Debug, Clone, PartialEq, Props)]",
      `pub struct ${n}Props {`,
      fields,
      "}",
      "",
      ...(this.events.length
        ? [
            "",
            `/// The events of a [\`${n}\`].`,
            "#[derive(Debug, Clone, PartialEq, Event)]",
            `pub enum ${n}Event {`,
            ...this.events.map((e) => `/// ${e.doc}\n${e.fields ? `${e.name} {\n${e.fields.map((f) => `/// ${f.name === "reply" ? "The app's answer." : `Its \`${f.name}\`.`}\n${f.name}: ${f.rust},`).join("\n")}\n}` : e.args ? `#[args(${e.args.name})]\n${e.name}(${e.args.rust})` : e.name},`),
            "}",
          ]
        : []),
      "",
      `/// ${doc}`,
      this.methods ? `#[component(methods = ${this.methods})]` : "#[component]",
      `pub fn ${n}(props: ${n}Props${this.events.length ? `, cx: Scope<${n}Event>` : this.methods || ["Kbd", "FieldLegend", "FieldDescription"].includes(n) ? ", cx: Scope<NoEvent>" : ""}) -> impl IntoElement {`,
      ...(this.build ? this.build.finish(this.prelude) : this.prelude),
      bodyOut,
      "}",
    ].join("\n");
  }
}

function emitEnum(e: EnumDef): string {
  if (!e.default || !e.variants.some((v) => v.literal === e.default)) e = { ...e, default: e.variants[0]?.literal };
  const variants = e.variants
    .map((v) => `/// ${v.doc}\n${v.literal === e.default ? "#[default]\n" : ""}${v.rename ? `#[prop(rename = "${v.rename}")]\n` : ""}${v.name},`)
    .join("\n");
  let out = `/// ${e.doc}\n#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]\npub enum ${e.name} {\n${variants}\n}`;
  if (e.methods.length) out += `\n\nimpl ${e.name} {\n${e.methods.join("\n\n")}\n}`;
  return out;
}

/** One React file → one Rust module; `only` limits it to some components. */
/** An element's data attributes whose value is an expression, not a prop's name. */
/** A span holding only a list of spans of text (`facts.map((f, i) => <span key={f}>{f}</span>)`): the
 * browser lays them out as one line of inline runs; nsh as one text (`nsh-text`, `text("")`) whose
 * rows are its spans (`nsh-span`). A row's `before:content-['x']` (`not-first:` too: after the first row only) is a
 * span of x before its text, in the `before:` color; a `before:mx-*` margin a space each side (a
 * span has no margins). Its alternative text (`'x' / ', '`) is not said: screen readers read x. */
export function inlineRun(j: JsxIR & { k: "el" }): (JsxIR & { k: "el" }) | undefined {
  const kids = j.children.filter((c) => !(c.k === "text" && !c.v.trim()));
  const list = kids.length === 1 && kids[0].k === "expr" && kids[0].form === "map" ? kids[0] : undefined;
  const row = list?.body;
  if (!list || row?.k !== "el" || row.tagKind !== "host" || row.tag !== "span") return undefined;
  if (!row.children.every((c) => c.k === "text" || (c.k === "expr" && (c.form === "value" || c.form === "reactive")))) return undefined;
  if (row.attrs.some((a) => a.form === "spread" || a.form === "handler" || a.form === "ref")) return undefined;
  const cls = row.attrs.find((a) => a.form === "class");
  // The row's `before:` tokens (under `not-first:`, or none), out of its classes.
  const before: string[] = [];
  let notFirst = false;
  const strip = (c: ClassIR): ClassIR => {
    if (c.k === "lit") {
      const keep: string[] = [];
      for (const t of c.v.split(/\s+/).filter(Boolean)) {
        const m = t.match(/^(not-first:)?before:(.+)$/);
        if (!m) keep.push(t);
        else {
          if (m[1]) notFirst = true;
          before.push(m[2]);
        }
      }
      return { k: "lit", v: keep.join(" ") };
    }
    if (c.k === "cn") return { ...c, args: c.args.map(strip) };
    if (c.k === "cond") return { ...c, then: strip(c.then), else: c.else && strip(c.else) };
    return c;
  };
  const rowCls = cls?.class ? strip(cls.class) : undefined;
  const content = before.map((t) => t.match(/^content-\['([^']*)'(?:_\/_'[^']*')?\]$/)?.[1]).find((x) => x !== undefined);
  if (before.length && content === undefined) return undefined;
  const loc = row.loc;
  let children = row.children;
  let params = list.params;
  if (content !== undefined) {
    const spaced = before.some((t) => /^m[xse]?-/.test(t));
    const mark = content.replace(/_/g, " ");
    const text = spaced ? ` ${mark} ` : mark;
    const color = before.filter((t) => /^text-/.test(t));
    const sep: JsxIR = { k: "el", tag: "nsh-span", tagKind: "host", attrs: color.length ? [{ name: "className", form: "class", class: { k: "lit", v: color.join(" ") } }] : [], children: [{ k: "expr", form: "value", text: JSON.stringify(text), loc }], loc };
    if (notFirst) {
      const ix = params?.[1] && /^\w+$/.test(params[1]) ? params[1] : "index";
      params = [params?.[0] ?? "_item", ix];
      children = [{ k: "expr", form: "and", text: `${ix} > 0`, then: sep, loc }, ...children];
    } else children = [sep, ...children];
  }
  const attrs = row.attrs.map((a) => (a === cls && rowCls ? { ...a, class: rowCls } : a));
  const body: JsxIR = { ...row, tag: "nsh-span", attrs, children };
  return { ...j, tag: "nsh-text", children: [{ ...list, params, body }] };
}

function dataExprsOf(j: JsxIR & { k: "el" }): Map<string, string> {
  const data = j.attrs.filter((a) => a.form === "data" && a.value && !a.str && !/^\w+$/.test(a.value)).map((a): [string, string] => [a.name, a.value!]);
  // Its states said by an expression (`aria-current={selected ? "true" : undefined}`), which its own
  // `aria-current:` classes read.
  const aria = j.attrs.filter((a) => /^aria-(current|expanded|busy|selected|pressed|checked)$/.test(a.name) && a.value && !a.str).map((a): [string, string] => [a.name, a.value!]);
  return new Map([...data, ...aria]);
}

/** An ARIA state's expression as the condition it holds under (`x || undefined`, `x ? "true" :
 * undefined`: x). */
export function ariaCondText(text: string): string {
  return text
    .trim()
    .replace(/\s*\|\|\s*undefined$/, "")
    .replace(/\s*\?\s*(["'])true\1\s*:\s*undefined$/, "");
}

/** `h-lh` (a box as tall as a line of the text around it): nsh has no `lh` unit, and a view's
 * line height is its text's. The box holds a text of no width first (a zero-width space), so it
 * is as tall as the line its cascade gives (`text-base leading-7`: 28pt), not a fixed size. */
/** A prop whose default reads another prop (`label = orientation === "horizontal" ? "w-12" :
 * "w-1/4"`): an attribute's default cannot read the props, so the prop is optional with no default
 * (`labelGiven` in the body) and the body's `label` a derived value, the given one or the default. */
export function defaultsOfProps(c: ComponentIR): ComponentIR {
  const names = c.props.filter((p) => !p.name.startsWith("...")).map((p) => p.local ?? p.name);
  const reading = c.props.filter((p) => p.default !== undefined && !p.local && names.some((n) => n !== p.name && new RegExp(`(?<![\\w.])${n}\\b`).test(p.default!)));
  if (!reading.length) return c;
  const locals: LocalIR[] = [];
  const props = c.props.map((p) => {
    if (!reading.includes(p)) return p;
    const given = `${p.name}Given`;
    const inner = p.type.rust.replace(/^Option<(.+)>$/, "$1");
    locals.push({ name: p.name, form: "derived", reads: [given, ...names.filter((n) => n !== p.name && new RegExp(`(?<![\\w.])${n}\\b`).test(p.default!))], text: `${p.name} = ${given} ?? (${p.default})`, init: `${given} ?? (${p.default})`, type: { ...p.type, rust: inner, ts: p.ts.replace(/\s*\|\s*undefined$/, "") }, loc: c.loc });
    return { ...p, default: undefined, optional: true, local: given };
  });
  return { ...c, props, locals: [...locals, ...c.locals] };
}

function lineHeightBoxes(c: ComponentIR): ComponentIR {
  const strip = (k: ClassIR): ClassIR =>
    k.k === "lit" ? { ...k, v: k.v.split(/\s+/).filter((x) => x !== "h-lh").join(" ") } : k.k === "cn" ? { ...k, args: k.args.map(strip) } : k;
  const walk = (j: JsxIR): JsxIR => {
    if (j.k === "expr") return { ...j, then: j.then && walk(j.then), else: j.else && walk(j.else), body: j.body && walk(j.body) };
    if (j.k !== "el") return j;
    const cls = j.attrs.find((a) => a.form === "class");
    const kids = j.children.map(walk);
    if (!cls?.class || !classLits(cls.class).includes("h-lh")) return { ...j, children: kids };
    const strut: JsxIR = { k: "el", tag: "span", tagKind: "host", loc: j.loc, attrs: [{ name: "aria-hidden", form: "literal", value: "true", str: true }, { name: "className", form: "class", class: { k: "lit", v: "w-0" } }], children: [{ k: "text", v: "\u200B" }] };
    return { ...j, attrs: j.attrs.map((a) => (a === cls ? { ...a, class: strip(a.class!) } : a)), children: [strut, ...kids] };
  };
  return { ...c, returns: c.returns.map((r) => ({ ...r, jsx: r.jsx && walk(r.jsx) })) };
}

/** Where `.method(` is called on the chain at the top level of `el` (not inside an argument), or -1. */
function topLevelCall(el: string, method: string): number {
  let depth = 0;
  for (let i = 0; i < el.length; i++) {
    const c = el[i];
    if (c === "(" || c === "{" || c === "[") depth++;
    else if (c === ")" || c === "}" || c === "]") depth--;
    else if (depth === 0 && el.startsWith(`.${method}(`, i)) return i;
    if (c === '"') for (i++; i < el.length && el[i] !== '"'; i++) if (el[i] === "\\") i++;
  }
  return -1;
}

export function emitFile(ir: FileIR, t: Target, only?: string[]): EmitResult {
  // An area's rewrite of a file's IR before it is lowered.
  ir = t.rewriteFile?.(ir) ?? ir;
  // Labels types it imports (an intersection's parts): their module's struct, its fields.
  setLabelsImports(ir, (typeName) => {
    const imp = ir.imports.find((i) => i.names.includes(typeName));
    if (!imp) return undefined;
    const mod = /^\.\.?\//.test(imp.module) ? `@/${[...ir.file.replace(/^src\//, "").split("/").slice(0, -1), imp.module].join("/").replace(/\/\.\//g, "/")}` : imp.module;
    const other = t.file?.(mod);
    const l = other ? labelsOf(other, typeName) : undefined;
    return other && l ? { path: `${modulePath(ir.file, other.file)}::${l.name}`, fields: l.fields.map((f) => f.ts) } : undefined;
  });
  // Other modules' components it renders, resolved first (their modules are emitted to read them).
  const pre = (j: unknown): void => {
    if (!j || typeof j !== "object") return;
    if (Array.isArray(j)) return j.forEach(pre);
    const el = j as JsxIR;
    if (el.k === "el" && el.tagKind === "component" && el.module) t.component?.(el.module, el.tag);
    for (const v of Object.values(j as object)) if (v && typeof v === "object") pre(v);
  };
  for (const d of ir.decls) if (d.kind === "component") pre(d.returns);
  const gaps: Gap[] = [];
  const enums: EnumDef[] = [];
  const uses = new Set<string>();
  const variantsDecls = new Map<string, VariantsIR>();
  for (const d of ir.decls) if (d.kind === "variants") variantsDecls.set(d.name, d);
  const declared = ir.decls.filter((d): d is ComponentIR => d.kind === "component");
  // A component that renders another of its file with its props spread (`<DropdownMenuContent
  // align={align} {...props} />`) is that one with its own defaults and its classes where the
  // other's `className` goes, as React's wrapper is.
  const wrapped = (c: ComponentIR): ComponentIR => {
    const root = c.returns.length === 1 ? c.returns[0].jsx : undefined;
    const target = root?.k === "el" && root.tagKind === "component" ? declared.find((d) => d.name === root.tag && d !== c) : undefined;
    if (!root || root.k !== "el" || !target || !root.attrs.some((a) => a.form === "spread" && a.value === "props")) return c;
    // One that reads a context, derives values or gives children of its own is a component of its own
    // (`<ViewerTool label={label} {...props}><Icon/></ViewerTool>`: a call to it).
    if (c.hooks.length || c.locals.length || root.children.length) return c;
    const cls = root.attrs.find((a) => a.form === "class")?.class;
    const swap = (k: ClassIR): ClassIR =>
      k.k === "ref" && k.name === "className" && cls ? cls : k.k === "cn" ? { ...k, args: k.args.map(swap) } : k.k === "cond" ? { ...k, then: swap(k.then), else: k.else && swap(k.else) } : k;
    const walk = (j: JsxIR): JsxIR => (j.k !== "el" ? (j.k === "expr" && (j.then || j.else) ? { ...j, then: j.then && walk(j.then), else: j.else && walk(j.else) } : j) : { ...j, attrs: j.attrs.map((a) => (a.form === "class" && a.class ? { ...a, class: swap(a.class) } : a)), children: j.children.map(walk) });
    return {
      ...target,
      name: c.name,
      exported: c.exported,
      props: target.props.map((p) => {
        const own = c.props.find((q) => q.name === p.name);
        return own && own.default !== undefined ? { ...p, default: own.default } : p;
      }),
      returns: target.returns.map((r) => ({ ...r, jsx: r.jsx && walk(r.jsx) })),
    };
  };
  let comps = declared.filter((d) => d.exported && (!only || only.includes(d.name))).map(wrapped).map((c) => t.rewriteComponent?.(ir.file, c, ir) ?? c).map(defaultsOfProps).map(lineHeightBoxes);
  // Components of the file it does not export that the others make (`<RailBar>`): emitted too,
  // called by their constructors, not registered. A file the pack generates in part (`only`)
  // emits what it lists: an element an area writes by hand (viewer's edit bar) is not pulled in.
  const own = new Set<string>();
  for (let grew = !only; grew; ) {
    grew = false;
    const text = JSON.stringify(comps.map((c) => c.returns));
    for (const d of declared) {
      if (d.exported || own.has(d.name) || !new RegExp(`"tag":"${d.name}","tagKind":"component"(?!,"module")`).test(text)) continue;
      own.add(d.name);
      comps.push(lineHeightBoxes(defaultsOfProps(t.rewriteComponent?.(ir.file, wrapped(d), ir) ?? wrapped(d))));
      grew = true;
    }
  }
  // The Rust API where it differs from the composition (api.json).
  const api = t.api?.(ir.file);
  const apiOf = new Map<string, ComponentIR>();
  const apis = new Map<ComponentIR, ComponentApi & { delay?: string }>();
  if (api) {
    for (const [name, a] of Object.entries(api.components ?? {})) {
      const from = comps.find((c) => c.name === a.from);
      if (!from) continue;
      const delay = a.delayFrom ? declared.find((d) => d.name === a.delayFrom)?.props.find((p) => p.name === "delay")?.default : undefined;
      const made = { ...from, name };
      apiOf.set(a.from, made);
      const hv = a.hoverFrom ? declared.find((d) => d.name === a.hoverFrom) : undefined;
      // The hover trigger's defaults are base-ui's (its props pass through): the element rule's.
      const delays = hv ? { delay: hv.props.find((p) => p.name === "delay")?.default, closeDelay: hv.props.find((p) => p.name === "closeDelay")?.default } : undefined;
      apis.set(made, { ...a, delay, delays });
    }
    comps = comps.filter((c) => !api.drop?.includes(c.name)).map((c) => apiOf.get(c.name) ?? c);
  }
  const bodies: string[] = [];
  const moduleItems = new Map<string, string>();
  // The CSS variables the components' roots define (`[--x:v]`, `data-[..]:[--x:v]`).
  const vars = new Map<string, ModuleVar>();
  // A string const's text (`SIDEBAR_WIDTH = "16rem"`), for a root's style.
  const constString = (n: string) => {
    const d = ir.decls.find((x) => x.kind === "const" && x.name === n);
    return d?.kind === "const" ? d.init?.trim().match(/^["']([^"'\\]*)["']$/)?.[1] : undefined;
  };
  for (const c of comps) {
    let root = c.returns.length === 1 ? c.returns[0].jsx : undefined;
    // Under a context's provider, the element it holds.
    while (root?.k === "el" && root.tagKind === "provider" && root.children.length === 1) root = root.children[0];
    if (!root || root.k !== "el") continue;
    // `style={{ "--x": CONST, ...style }}` on a root: a variable it defines, as `[--x:v]` does (the
    // caller's `style` has no form here).
    for (const a of root.attrs) {
      if (a.form !== "style" || !a.value) continue;
      for (const m of a.value.matchAll(/["'](--[\w-]+)["']\s*:\s*(\w+)/g)) {
        const text = constString(m[2]);
        const pts = text === undefined ? undefined : cssPoints(text);
        if (pts !== undefined && !vars.has(m[1])) vars.set(m[1], { owner: c.name, field: snake(m[1].slice(2)), base: pts, conds: [] });
      }
    }
    for (const a of root.attrs) {
      if (a.form !== "class") continue;
      for (const tok of classLits(a.class)) {
        const sv = splitVariants(tok);
        const m = sv.pop()!.match(/^\[(--[\w-]+):(.+)\]$/);
        const pts = m && cssPoints(m[2]);
        if (!m || pts === undefined) continue;
        const v = vars.get(m[1]) ?? { owner: c.name, field: snake(m[1].slice(2)), conds: [] };
        vars.set(m[1], v);
        if (sv.length === 0) v.base = pts;
        else if (sv.length === 1) v.conds.push({ cond: sv[0], value: pts });
      }
    }
  }
  // CSS variables a root's style object sets from its body's values (`style={{ "--voice-level":
  // heard }}`, not a const's text: a module variable above) that the module's classes read (`scale-[calc(..var(--voice-level)..)]`).
  const styleVars = new Map<string, StyleVar>();
  // Through a context's provider around it (`<XContext value={..}><div ..>`).
  const isContext = (j: JsxIR & { k: "el" }) => j.tagKind === "provider" || (j.tagKind === "component" && !j.module && ir.decls.some((d) => d.kind === "const" && d.form === "context" && d.name === j.tag));
  const inside = (j: JsxIR | null | undefined): JsxIR | null | undefined => (j?.k === "el" && isContext(j) && j.children.length === 1 ? inside(j.children[0]) : j);
  for (const c of comps) {
    const root = inside(c.returns.length === 1 ? c.returns[0].jsx : undefined);
    if (!root || root.k !== "el") continue;
    for (const a of root.attrs) {
      if (a.form !== "style" || !a.value) continue;
      for (const m of a.value.matchAll(/["'](--[\w-]+)["']\s*:\s*([\w.]+)/g)) if (!styleVars.has(m[1]) && !vars.has(m[1])) styleVars.set(m[1], { owner: c.name, field: snake(m[1].slice(2)), expr: m[2] });
    }
  }
  // Group owners (`group/name` with `data-k={prop}` on a root) and what owners test their parts for.
  const groups: ModuleGroup[] = [];
  const has: ModuleHas[] = [];
  // A modal's root is its Portal: the element its classes and data are on is its Popup.
  const modalPopup = (j: JsxIR | null | undefined): (JsxIR & { k: "el" }) | undefined => {
    if (!j || j.k !== "el") return undefined;
    if (t.element(j.tagKind === "host" ? "#host" : j.module, j.tag)?.popup === "modal-popup") return j;
    for (const c of j.children) {
      const f = modalPopup(c);
      if (f) return f;
    }
    return undefined;
  };
  // A component of several returns (early ones guarded): the one whose root is a group owner, and
  // when it is shown.
  const shownRoot = new Map<string, string>();
  const rootOf = (c: ComponentIR) => {
    if (c.returns.length > 1) {
      const i = c.returns.findIndex((r) => r.jsx?.k === "el" && r.jsx.attrs.some((a) => a.form === "class" && classLits(a.class).some((t) => /^group(\/[\w-]+)?$/.test(t))));
      if (i < 0) return undefined;
      const guards = c.returns.slice(0, i).filter((r) => r.when).map((r) => `!(${r.when})`);
      if (c.returns[i].when) guards.push(`(${c.returns[i].when})`);
      shownRoot.set(c.name, guards.join(" && ") || "true");
      return c.returns[i].jsx;
    }
    const root = c.returns.length === 1 ? c.returns[0].jsx : undefined;
    return modalPopup(root) ?? inside(root);
  };
  const slotOf = (c: ComponentIR) => {
    const root = rootOf(c);
    const of = (j: JsxIR | null | undefined) => (j?.k === "el" ? j.attrs.find((a) => a.name === "data-slot" && a.value)?.value : undefined);
    // A root of two forms with one slot (`c ? <button data-slot=x> : <div data-slot=x>`): that slot.
    if (root?.k === "expr") {
      const a = of((root as { then?: JsxIR }).then);
      return a && a === of((root as { else?: JsxIR }).else) ? a : undefined;
    }
    return of(root);
  };
  const partSlots = new Set(comps.map(slotOf).filter((x): x is string => !!x));
  const partData = new Set<string>();
  for (const c of comps) {
    const r = rootOf(c);
    if (r?.k === "el") {
      for (const a of r.attrs) if (a.form === "data" && a.str && a.name !== "data-slot" && a.value) partData.add(`${a.name.slice(5)}=${a.value}`);
    }
  }
  // A root's class tokens, its cva call's base among them; and its cva variants' arms.
  const cvaOf = (cls: ClassIR | undefined): VariantsIR[] => (!cls ? [] : cls.k === "variants" ? [variantsDecls.get(cls.fn)].filter((d): d is VariantsIR => !!d) : cls.k === "cn" ? cls.args.flatMap(cvaOf) : []);
  // base-ui's orientation attributes (`group-data-horizontal/tabs:`) read as `data-orientation`'s.
  const moduleText = (JSON.stringify(comps.map((c) => c.returns)) + JSON.stringify([...variantsDecls.values()])).replace(/group-data-(horizontal|vertical)(?=\/)/g, "group-data-[orientation=$1]");
  /** Owners (`group/name`, `@container/name`) → their group name. */
  const ownerNames = new Map<string, string>();
  for (const c of comps) {
    const root = rootOf(c);
    if (!root || root.k !== "el") continue;
    const cvas = root.attrs.filter((a) => a.form === "class").flatMap((a) => cvaOf(a.class));
    const tokens = [...root.attrs.filter((a) => a.form === "class").flatMap((a) => classLits(a.class)), ...cvas.flatMap((d) => d.base.split(/\s+/).filter(Boolean))];
    const gname = tokens.map((t) => t.match(/^group(?:\/([\w-]+))?$/)).find(Boolean);
    if (gname || tokens.some((t) => /^@container/.test(t))) ownerNames.set(c.name, gname?.[1] ?? tokens.find((t) => /^@container\//.test(t))?.split("/")[1] ?? "group");
    const data = new Map(root.attrs.filter((a) => a.form === "data" && a.value && /^\w+$/.test(a.value) && a.name !== "data-slot").map((a) => [a.name.slice(5), a.value!] as [string, string]));
    const name = gname?.[1] ?? "group";
    const g: ModuleGroup = { owner: c.name, name, data };
    // Data of an expression (a local, a condition): the values the module's parts test.
    const propNames = new Set(c.props.map((p) => p.local ?? p.name));
    for (const a of root.attrs) {
      const k = a.name.match(/^data-([\w-]+)$/)?.[1];
      if (!gname || !k || k === "slot" || a.form !== "data" || !a.value || a.str || (/^\w+$/.test(a.value) && propNames.has(a.value))) continue;
      data.delete(k);
      const read = new RegExp(`group-data-\\[${k}=([\\w-]+)\\]${name === "group" ? "(?!/)" : `/${name}(?![\\w-])`}`, "g");
      const values = new Set([...moduleText.matchAll(read)].map((m) => m[1]));
      if (!values.size) continue;
      (g.exprs ??= []).push({ k, expr: a.value, values });
      data.delete(k);
    }
    if (g.exprs) g.shown = shownRoot.get(c.name) ?? "true";
    // `has-[>svg]:` on the owner, `group-has-[>svg]/name:` on a part: an icon among its children.
    if (gname && (tokens.some((t) => t.startsWith("has-[>svg]:")) || moduleText.includes(`group-has-[>svg]/${name}:`))) g.svg = true;
    // `@container/name`: the queries the module reads under it.
    const cont = tokens.find((t) => /^@container(\/[\w-]+)?$/.test(t));
    if (cont) {
      const cname = cont.split("/")[1];
      // Queries in a cva variant's arm too: the arm's class is taken under its condition and the query's.
      const queryText = JSON.stringify(comps.map((c) => c.returns)) + [...variantsDecls.values()].map((d) => [d.base, ...Object.values(d.variants).flatMap((g) => Object.values(g))].join(" ")).join(" ");
      const qs = new Set([...queryText.matchAll(new RegExp(`@((?:max-)?[\\w]+)${cname ? `/${cname}` : ""}:`, "g"))].map((m) => m[1]).filter((q) => q !== "container" && containerTest(q, "w")));
      if (qs.size) g.queries = qs;
    }
    // `*:data-[slot=x]:cls`: the owner styles its part x (under a variant of its own, in an arm).
    const styles: NonNullable<ModuleGroup["slotStyles"]> = [];
    const slotStyle = (tok: string, prop?: string, lit?: string, not?: boolean) => {
      // `data-[status=running]:*:data-[slot=x]:cls`, the owner's data attribute from its prop: the
      // part x takes `cls` while the prop is that value.
      const dm = !prop ? tok.match(/^data-\[([\w-]+)=([\w-]+)\]:\*:data-\[slot=([\w-]+)\]:(.+)$/) : null;
      if (dm && partSlots.has(dm[3]) && data.has(dm[1])) {
        styles.push({ slot: dm[3], prop: data.get(dm[1]), lit: dm[2], cls: dm[4] });
        return;
      }
      // `max-sm:*:data-[slot=x]:cls`: the part takes `max-sm:cls`.
      const m = tok.match(/^((?:[\w-]+:)*?)\*:data-\[slot=([\w-]+)\]:(.+)$/);
      if (m && partSlots.has(m[2])) styles.push({ slot: m[2], prop, lit, not, cls: `${m[1]}${m[3]}` });
      // `[&>[data-slot=x]:is(button,a):hover]:cls`: the part x, rendered as one of those, in that state.
      const r = tok.match(/^((?:[\w-]+:)*?)\[&>\[data-slot=([\w-]+)\]:is\(([\w,]+)\):(hover|active|focus-visible)\]:(.+)$/);
      if (r && partSlots.has(r[2])) styles.push({ slot: r[2], prop, lit, not, cls: `${r[1]}[${r[3]}]:${r[4]}:${r[5]}` });
    };
    for (const t of tokens) slotStyle(t);
    // `has-[>[data-slot=x]]:[&>[data-slot=y]>[data-slot=z]]:cls`, x an element the owner makes itself
    // under one of its bool props (`{showCloseButton && <Close data-slot="dialog-close">}`): the part
    // z takes `cls` while that prop holds (inside the owner, its context; y's place not checked).
    const madeUnder = (j: JsxIR | null | undefined, slot: string, cond?: string): string | undefined => {
      if (!j) return undefined;
      if (j.k === "expr") {
        const c = j.form === "and" && /^\w+$/.test(j.text.split("&&")[0].trim()) ? j.text.split("&&")[0].trim() : cond;
        return madeUnder(j.then, slot, c) ?? madeUnder(j.else, slot, cond) ?? madeUnder(j.body, slot, cond);
      }
      if (j.k !== "el") return undefined;
      if (j.attrs.some((a) => a.name === "data-slot" && a.value === slot)) return cond ?? "";
      for (const ch of j.children) {
        const f = madeUnder(ch, slot, cond);
        if (f !== undefined) return f;
      }
      return undefined;
    };
    // A field group's `has-[>[data-align=v]]:[&>input]:cls`: the part whose root is an `<Input>`
    // (InputGroupInput) takes `cls` while the group holds an add-on of that align (crate::text_input).
    for (const t of tokens) {
      const am = t.match(/^has-\[>\[data-align=([\w-]+)\]\]:\[&>(input|textarea)\]:(.+)$/);
      if (!am) continue;
      const part = comps.find((x) => {
        const r = rootOf(x);
        return r?.k === "el" && r.tag.toLowerCase() === am[2];
      });
      const ps = part && slotOf(part);
      if (part && ps) styles.push({ slot: ps, part: part.name, align: am[1], cls: am[3] });
    }
    for (const t of tokens) {
      const hm = t.match(/^has-\[>\[data-slot=([\w-]+)\]\]:\[&>\[data-slot=[\w-]+\]>\[data-slot=([\w-]+)\]\]:(.+)$/);
      if (!hm || !partSlots.has(hm[2])) continue;
      const under = madeUnder(root, hm[1]);
      if (under) styles.push({ slot: hm[2], prop: under, lit: "true", cls: hm[3] });
      else if (under === "") styles.push({ slot: hm[2], cls: hm[3] });
    }
    // Under a condition on one of the owner's props (`size === "default" && ..`): while it holds.
    const condArms = (c: ClassIR | undefined): void => {
      if (!c) return;
      if (c.k === "cn") return c.args.forEach(condArms);
      if (c.k !== "cond") return;
      const m = c.test.match(/^(\w+) (===|!==) "([\w-]+)"$/);
      if (m) for (const t of classLits(c.then)) slotStyle(t, m[1], m[3], m[2] === "!==");
    };
    for (const a of root.attrs.filter((a) => a.form === "class")) condArms(a.class);
    for (const d of cvas) for (const [prop, arms] of Object.entries(d.variants)) for (const [lit, cls] of Object.entries(arms)) for (const t of cls.split(/\s+/).filter(Boolean)) slotStyle(t, prop, lit);
    if (styles.length) g.slotStyles = styles;
    const pad = tokens.map((t) => t.match(/^p-(\d+(?:\.\d+)?)$/)).find(Boolean);
    if (pad && styles.some((x) => /(^|:)sticky$/.test(x.cls)) && t.element(root.tagKind === "host" ? "#host" : root.module, root.tag)?.rust === "scroll()") g.stickyPad = Number(pad[1]) * 4;
    if (gname && (data.size || g.exprs || g.svg || g.queries || g.slotStyles)) groups.push(g);
    else if (!gname && (g.queries || g.slotStyles)) groups.push(g);
    const wants = new Set<string>();
    const wantsData = new Set<string>();
    // The root's tokens under its conditions (`size === "default" && ..`) too.
    const armTokens = (c: ClassIR | undefined): string[] => (!c ? [] : c.k === "cn" ? c.args.flatMap(armTokens) : c.k === "cond" ? [...classLits(c.then), ...armTokens(c.then), ...(c.else ? armTokens(c.else) : [])] : []);
    // And its cva variants' arms (a test under a variant is taken under that variant).
    const cvaArms = root.attrs.filter((a) => a.form === "class").flatMap((a) => cvaOf(a.class)).flatMap((d) => Object.values(d.variants).flatMap((g) => Object.values(g)).flatMap((x) => x.split(/\s+/).filter(Boolean)));
    for (const tok of [...tokens, ...root.attrs.filter((a) => a.form === "class").flatMap((a) => armTokens(a.class)), ...cvaArms]) {
      // A test whose style goes to another element (`has-[..]:[&>..]:pe-8`) is not lowered: nothing counts.
      if (splitVariants(tok).slice(0, -1).some((v) => v.startsWith("[&"))) continue;
      for (const v of splitVariants(tok).slice(0, -1)) {
        const m = v.match(/^has-data-\[slot=([\w-]+)\]$/) ?? v.match(/^has-\[>?\[data-slot=([\w-]+)\]\]$/);
        if (m && partSlots.has(m[1])) wants.add(m[1]);
      }
    }
    // `group-has-data-[k=v]/name:` read by a part: the owner counts those parts.
    if (gname?.[1]) {
      for (const m of moduleText.matchAll(new RegExp(`group-has-data-\\[([\\w-]+)=([\\w-]+)\\]/${gname[1]}:`, "g"))) {
        if (m[1] === "slot" && partSlots.has(m[2])) wants.add(m[2]);
        else if (m[1] !== "slot" && partData.has(`${m[1]}=${m[2]}`)) wantsData.add(`${m[1]}=${m[2]}`);
      }
    }
    // An icon is the children its parts are not: the owner counts every part of its module.
    const own = slotOf(c);
    if (g.svg) for (const sl of partSlots) if (sl !== own) wants.add(sl);
    if (wants.size || wantsData.size) has.push({ owner: c.name, ...(gname?.[1] ? { groupName: gname[1] } : {}), slots: wants, ...(wantsData.size ? { data: wantsData } : {}) });
  }
  // Named peers (`peer/name`) whose hover or data attributes sibling parts read.
  const peers: ModulePeer[] = [];
  for (const c of comps) {
    const root = rootOf(c);
    if (!root || root.k !== "el") continue;
    const cvas = root.attrs.filter((a) => a.form === "class").flatMap((a) => cvaOf(a.class));
    const tokens = [...root.attrs.filter((a) => a.form === "class").flatMap((a) => classLits(a.class)), ...cvas.flatMap((d) => d.base.split(/\s+/).filter(Boolean))];
    const pm = tokens.map((t) => t.match(/^peer\/([\w-]+)$/)).find(Boolean);
    if (!pm) continue;
    const pname = pm[1];
    const hover = moduleText.includes(`peer-hover/${pname}:`);
    const bools = new Map<string, string>();
    const enums = new Map<string, { prop: string; enumName: string; defaultVariant: string }>();
    for (const m of moduleText.matchAll(new RegExp(`peer-data-([\\w-]+)\\/${pname}:`, "g"))) {
      const k = m[1];
      const attr = root.attrs.find((a) => a.name === `data-${k}` && a.value && /^\w+$/.test(a.value));
      const prop = attr && c.props.find((p) => (p.local ?? p.name) === attr.value);
      if (prop && (optOf(prop.type.rust) ?? prop.type.rust) === "bool") bools.set(k, prop.name);
    }
    for (const m of moduleText.matchAll(new RegExp(`peer-data-\\[([\\w-]+)=([\\w-]+)\\]\\/${pname}:`, "g"))) {
      const k = m[1];
      if (enums.has(k)) continue;
      const attr = root.attrs.find((a) => a.name === `data-${k}` && a.value && /^\w+$/.test(a.value));
      const prop = attr && c.props.find((p) => (p.local ?? p.name) === attr.value);
      const vd = prop ? cvas.find((d) => d.variants[prop.name]) : undefined;
      if (prop && vd) {
        const def = vd.defaults[prop.name] ?? Object.keys(vd.variants[prop.name])[0];
        enums.set(k, { prop: prop.name, enumName: `${c.name}${pascal(prop.name)}`, defaultVariant: variantName(def) });
      }
    }
    if (!hover && !bools.size && !enums.size) continue;
    // Find the enclosing group owner: a group/G owner whose group name appears on this peer or on
    // a sibling component that also reads peer-.../pname:.
    const owner = [...ownerNames.entries()].find(([, gn]) => {
      if (gn === "group") return false;
      const gPat = `/${gn}:`;
      const cText = JSON.stringify(c.returns) + JSON.stringify(cvas);
      if (cText.includes(gPat)) return true;
      return comps.some((s) => {
        const sText = JSON.stringify(s.returns);
        return sText.includes(gPat) && sText.includes(`/${pname}:`);
      });
    })?.[0];
    if (!owner) continue;
    const type = `${c.name}Peer`;
    const fields: string[] = [];
    if (hover) fields.push("hover: Signal<bool>,");
    for (const k of bools.keys()) fields.push(`${snake(k)}: Signal<bool>,`);
    for (const [k, info] of enums) fields.push(`${snake(k)}: Signal<${info.enumName}>,`);
    moduleItems.set(type, `/// Live state a [\`${c.name}\`] (\`peer/${pname}\`) publishes to sibling parts in its [\`${owner}\`].\n#[derive(Clone, Copy)]\nstruct ${type} {\n${fields.join("\n")}\n}`);
    peers.push({ name: pname, peer: c.name, owner, type, hover, bools, enums });
  }
  // Only owners some part reads (`group-data-[..]/name:`), or that read their own children or size.
  for (let i = groups.length - 1; i >= 0; i--) {
    const g = groups[i];
    const read = new RegExp(`group-data-\\[[\\w=-]+\\]${g.name === "group" ? "(?!/)" : `/${g.name}(?![\\w-])`}`);
    if (g.svg || g.queries || g.slotStyles || has.some((x) => x.owner === g.owner)) {
      if (!read.test(moduleText)) g.data = new Map();
      continue;
    }
    if (!read.test(moduleText)) groups.splice(i, 1);
  }
  const groupFields = new Map<string, Map<string, FieldDef>>();
  const emitters = comps.map((c) => new ComponentEmitter(c, ir, t, enums, gaps, uses, variantsDecls, moduleItems));
  // Owners first: their props' types are what their parts read.
  // The element rules the module's JSX uses (what its primitives keep: an open state).
  const ruleList: ElementRule[] = [];
  const walkRules = (j: JsxIR | null | undefined) => {
    if (!j) return;
    if (j.k === "expr") [j.then, j.else, j.body].forEach(walkRules);
    if (j.k !== "el") return;
    const r = t.element(j.module, j.tag);
    if (r) ruleList.push(r);
    j.attrs.forEach((a) => walkRules(a.jsx));
    j.children.forEach(walkRules);
  };
  for (const c of comps) for (const r of c.returns) walkRules(r.jsx);
  const moduleRules = JSON.stringify(ruleList);
  for (const e of emitters) {
    e.api = apis.get(e.c);
    e.siblings = api?.siblings;
    e.direct = !!api?.direct?.includes(e.c.name);
    e.whole = !!api?.whole?.includes(e.c.name);
    e.describes = api?.describes?.[e.c.name];
    e.roles = !!api?.roles?.includes(e.c.name);
    e.moduleRules = moduleRules;
    e.vars = vars;
    e.styleVars = styleVars;
    e.groups = groups;
    e.has = has;
    e.peers = peers;
    e.groupFields = groupFields;
    // A part of a module with an owner (`group/x`) is used inside it: it inherits its text color.
    // (A part says so: its classes name the owner's group, or the owner counts or styles its slot.)
    const text = JSON.stringify(e.c.returns);
    const slot = slotOf(e.c);
    e.insideOwner = !!api?.inside?.includes(e.c.name) || (!ownerNames.has(e.c.name) && [...ownerNames].some(([o, n]) => text.includes(`/${n}:`) || (!!slot && (has.some((h) => h.owner === o && h.slots.has(slot)) || groups.some((g) => g.owner === o && g.slotStyles?.some((x) => x.slot === slot))))));
  }
  const order = [...emitters].sort((a, b) => Number(!groups.some((g) => g.owner === a.c.name)) - Number(!groups.some((g) => g.owner === b.c.name)));
  const out = new Map<ComponentEmitter, string>();
  // A component of this file another one makes (`<LongRun>` in LongText): emitted first, called by
  // its constructor (`self::long_run()`).
  const emitting = new Set<ComponentEmitter>();
  // Its enums: the module's and the ones it takes from other modules (a Button's variant it passes on).
  const infoOf = (e: ComponentEmitter): ComponentInfo => ({ path: "self", ctor: snake(e.c.name), fields: e.fields, events: e.events, enums: [...enums, ...e.foreignEnums.filter((x) => !enums.some((y) => y.name === x.name))] });
  for (const e of emitters) {
    e.localComponent = (tag) => {
      const o = emitters.find((x) => x.c.name === (ir.aliases?.[tag] ?? tag));
      if (!o || o === e || emitting.has(o)) return undefined;
      if (!out.has(o)) {
        emitting.add(o);
        try {
          out.set(o, o.emit());
        } finally {
          emitting.delete(o);
        }
      }
      return infoOf(o);
    };
  }
  for (const e of order) {
    if (out.has(e)) continue;
    emitting.add(e);
    out.set(e, e.emit());
    emitting.delete(e);
    if (groups.some((g) => g.owner === e.c.name)) groupFields.set(e.c.name, new Map(e.fields.map((f) => [f.tsName, { ...f, enumDef: e.enumNamed(f.enumName) }])));
  }
  for (const e of emitters) bodies.push(out.get(e)!);
  // A group no part reads at run time (its parts' classes resolved against the props at compile
  // time, as a Switch thumb's): neither its context nor its type.
  for (const [name, item] of [...moduleItems]) {
    if (!/^struct \w+Group \{/m.test(item) || bodies.some((b) => b.includes(`use_context::<${name}>`))) continue;
    moduleItems.delete(name);
    for (let i = 0; i < bodies.length; i++) bodies[i] = bodies[i].replace(new RegExp(`\\s*provide_context\\(${name} \\{[^;]*\\}\\);`), "");
  }
  // A group's field no part reads (a data attribute only the owner's own classes test): dropped.
  for (const [name, item] of [...moduleItems]) {
    const m = item.match(/^(?:\/\/\/.*\n)*#\[derive\(Clone, Copy\)\]\nstruct (\w+Group) \{\n([\s\S]*)\n\}$/);
    if (!m) continue;
    const fields = m[2].split("\n");
    const keep = fields.filter((f) => {
      const n = f.match(/^(\w+):/)?.[1];
      // Parts read a group's fields as `|g| g.<field>`.
      return !n || bodies.some((b) => new RegExp(`\\bg\\.${n}\\b`).test(b));
    });
    if (keep.length === fields.length || !keep.length) continue;
    moduleItems.set(name, item.replace(m[2], keep.join("\n")));
    const gone = fields.filter((f) => !keep.includes(f)).map((f) => f.match(/^(\w+):/)![1]);
    for (let i = 0; i < bodies.length; i++)
      bodies[i] = bodies[i].replace(new RegExp(`provide_context\\(${m[1]} \\{([^;]*)\\}\\);`), (_, inner: string) => `provide_context(${m[1]} { ${inner.split(/,\s*(?=\w+(?::|\s*$|,))/).filter((x) => !gone.includes(x.trim().split(":")[0].trim())).join(", ")} });`);
  }
  // A variant method with the same body as an earlier one (a render branch's): the earlier one.
  for (const e of enums) {
    const seen = new Map<string, string>();
    e.methods = e.methods.filter((m) => {
      const name = m.match(/fn (\w+)\(/)?.[1];
      const body = m.replace(/^\/\/\/.*\n/, "").replace(/fn \w+\(/, "fn (");
      const first = seen.get(body);
      if (!name || !first) {
        if (name) seen.set(body, name);
        return true;
      }
      for (let i = 0; i < bodies.length; i++) bodies[i] = bodies[i].split(`.${name}(`).join(`.${first}(`);
      return false;
    });
  }
  // A variant method no element reads (text classes of a variant on a view): dropped, reported.
  const all = bodies.join("\n");
  for (const e of enums) {
    e.methods = e.methods.filter((m) => {
      const name = m.match(/fn (\w+)\(/)?.[1];
      if (!name || all.includes(`.${name}(`)) return true;
      gaps.push({ component: e.name, kind: "class", what: "variant classes no element takes (text classes on a view)", ts: name });
      return false;
    });
  }
  // An enum no prop takes any more (a prop passed on to another module's component, typed as its).
  // A group nothing reads (no part of the module, no other module's `group-data-[..]/name:`): not
  // provided (a context per instance for nothing).
  for (const [name, item] of [...moduleItems]) {
    if (!/Group \{/.test(item) || !name.endsWith("Group")) continue;
    const local = new RegExp(`use_context::<${name}>`).test(bodies.join("\n"));
    const g = groups.find((x) => name === `${pascal(ir.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}${pascal(x.name)}Group`);
    if (local || !g || t.crossGroups?.has(g.name)) continue;
    moduleItems.delete(name);
    for (let i = 0; i < bodies.length; i++) bodies[i] = bodies[i].replace(new RegExp(`provide_context\\(${name} \\{[^}]*\\}\\);\\n?`, "g"), "");
  }
  for (const [name, item] of [...moduleItems]) {
    if (!/StyleVars \{/.test(item) || !name.endsWith("StyleVars")) continue;
    if (new RegExp(`use_context::<${name}>`).test(bodies.join("\n"))) continue;
    moduleItems.delete(name);
    for (let i = 0; i < bodies.length; i++) bodies[i] = bodies[i].replace(new RegExp(`provide_context\\(${name} \\{[^}]*\\}\\);\\n?`, "g"), "");
  }
  // The contexts its components provide or read: `XContext(Memo<T>)`, with the value's enum.
  for (const d of ir.decls) {
    if (d.kind !== "const" || d.form !== "context" || !d.context) continue;
    if (!emitters.some((e) => e.providedContexts.has(d.name)) && !bodies.some((b) => new RegExp(`\\b${d.name}\\b`).test(b))) continue;
    const v = d.context.value;
    const accName = optOf(v.rust) ?? v.rust;
    const itemName = contextItem(d.name, v.rust);
    if (moduleItems.has(`accessor:${accName}`)) {
      moduleItems.set(`context:${d.name}`, `/// agentui's \`${d.name}\`: the struct of accessors a provider gives what it makes.\n#[derive(Clone, Copy)]\npub struct ${itemName}(pub ${accName});`);
      continue;
    }
    const nodeT = nodeContextType(v);
    if (nodeT) {
      moduleItems.set(d.name, `/// agentui's \`${d.name}\`: the value a provider gives what it makes (a memo of it).\n#[derive(Clone, Copy)]\npub struct ${d.name}(pub Memo<${nodeT}>);`);
      continue;
    }
    if (v.unresolved) continue;
    for (const df of v.defines ?? []) {
      if (df.kind === "enum" && !enums.some((e) => e.name === df.name)) {
        const lit = d.context.default.trim().match(/^["'](.*)["']$/)?.[1];
        enums.push({ name: df.name, doc: `A \`${d.name}\` value.`, variants: (df.literals ?? []).map((l, i) => ({ name: df.members[i], literal: l, doc: `\`"${l}"\`.`, rename: needsRename(l, df.members[i]) ? l : undefined })), default: lit, methods: [] });
      }
      if (df.kind === "struct" && !moduleItems.has(df.name) && !moduleItems.has(`labels:${df.name}`)) {
        const fields = df.members.map((m) => {
          const [k, ty] = m.split(/:\s*(?!:)(?<!::\s*)/);
          return `    /// Its \`${k}\`.\n    pub ${k}: ${ty},`;
        });
        moduleItems.set(df.name, `/// A \`${d.name}\` value.\n#[derive(Debug, Clone, PartialEq, Default)]\npub struct ${df.name} {\n${fields.join("\n")}\n}`);
      }
    }
    moduleItems.set(`context:${d.name}`, `/// agentui's \`${d.name}\`: the value a provider gives what it makes (a memo of it).\n#[derive(Clone, Copy)]\npub struct ${itemName}(pub Memo<${jsType(v.rust)}>);`);
  }
  // The exported hooks of agentui's own components, for the modules that call them.
  if (!ir.file.startsWith("src/components/ui/") && emitters.length) {
    for (const d of ir.decls) {
      if (d.kind !== "hook" || !d.exported || moduleItems.has(`hook:${d.name}`)) continue;
      const r = emitters[0].compileHook(d);
      if (r) moduleItems.set(`pubhook:${d.name}`, r.item);
    }
  }
  // Consts and structs the translator made for code that later fell back to a todo!(): only the
  // ones something names.
  for (;;) {
    for (const [k, v] of [...moduleItems]) if (/^fn:/.test(k) && !v) moduleItems.delete(k);
    const made = [...moduleItems].filter(([k]) => /^(const|struct|fn|hook|accessor|labels):/.test(k));
    const gone = made.filter(([k]) => {
      const item = moduleItems.get(k)!;
      const id = item.match(/^(?:const (\w+):|fn (\w+)\(|pub struct (\w+) |pub fn (\w+)\()/m);
      const name = id?.[1] ?? id?.[2] ?? id?.[3] ?? id?.[4];
      if (!name) return false;
      const re = new RegExp(`\\b${name}\\b`);
      return !bodies.some((b) => re.test(b)) && ![...moduleItems].some(([k2, v]) => k2 !== k && re.test(v));
    });
    if (!gone.length) break;
    for (const [k] of gone) moduleItems.delete(k);
  }
  const text = bodies.join("\n");
  // The object types props carry (`items: { id: string; name: string }[]`): data structs, made
  // from JS objects by TSX callers.
  for (const c of comps) {
    for (const p of c.props) {
      for (const d of p.type.defines ?? []) {
        const typed = emitters.some((e) => e.fields.some((f) => new RegExp(`\\b${d.name}\\b`).test(f.rust)));
        if (d.kind !== "struct" || moduleItems.has(d.name) || moduleItems.has(`labels:${d.name}`) || labelsOf(ir, d.name) || !typed || p.type.unresolved) continue;
        const fields = d.members.map((m) => {
          const [k, v] = m.split(/:\s*(?!:)(?<!::\s*)/);
          return `    /// Its \`${k.replace(/_([a-z])/g, (_, ch: string) => ch.toUpperCase())}\`.\n    pub ${k}: ${v},`;
        });
        moduleItems.set(d.name, `/// A \`${p.name}\` entry of [\`${c.name}\`].\n#[derive(Debug, Clone, PartialEq, Default, JsObject)]\npub struct ${d.name} {\n${fields.join("\n")}\n}`);
      }
    }
  }
  for (let i = enums.length - 1; i >= 0; i--) if (!new RegExp(`\\b${enums[i].name}\\b`).test(text)) enums.splice(i, 1);
  // A constructor no element calls any more (the icon element when every icon is a glyph).
  for (const u of [...uses]) if (u === "super::icon::icon" && !/\bicon\(\)/.test(text)) uses.delete(u);
  // The idiom's type where no arm names it any more (a component left out by `only`).
  if (uses.has("nsh_core::element::Idiom") && !/\bIdiom::/.test(bodies.join("\n") + [...moduleItems.values()].join("\n"))) uses.delete("nsh_core::element::Idiom");
  // The idiom JS sees (`crate::platform`): imported over the prelude's.
  for (const f of ["idiom", "is_desktop"]) if (new RegExp(`(?<![\\w:])${f}\\(\\)`).test(text)) uses.add(`crate::platform::${f}`);
  // The library's scroll view (`crate::scroll`: buttons act while the keyboard is up), over the prelude's.
  if (/(?<![\w:.])scroll\(\)/.test(text)) uses.add("crate::scroll::scroll");
  const header = t.header(ir, comps.map((c) => c.name).join(", "));
  const imports: string[] = [];
  // Types imported only where the code names them.
  for (const u of [...uses]) {
    if (!u.startsWith("?")) continue;
    uses.delete(u);
    const name = u.slice(u.lastIndexOf("::") + 2);
    if (new RegExp(`\\b${name}\\b`).test(bodies.join("\n") + [...moduleItems.values()].join("\n"))) uses.add(u.slice(1));
  }
  // std's collections the translator's Maps and Sets are.
  const coll = ["HashMap", "HashSet"].filter((x) => new RegExp(`\\b${x}\\b`).test(bodies.join("\n") + [...moduleItems.values()].join("\n")));
  if (coll.length) imports.push(`use std::collections::${coll.length > 1 ? `{${coll.join(", ")}}` : coll[0]};`, "");
  // `use nsh_core::{..}` with what the module names beside the prelude.
  if (uses.has("StyleRefinement")) uses.add("nsh_core::element::StyleRefinement");
  const core = [...uses].filter((u) => u.startsWith("nsh_core::")).map((u) => u.slice("nsh_core::".length)).sort();
  imports.push(core.length ? `use nsh_core::{${[...core, "prelude::*"].join(", ")}};` : "use nsh_core::prelude::*;");
  const base = [...uses].filter((u) => u.startsWith("nsh_base::")).map((u) => u.slice("nsh_base::".length)).sort();
  if (base.length) imports.push(base.length === 1 ? `use nsh_base::${base[0]};` : `use nsh_base::{${base.join(", ")}};`);
  // `use super::{..};` then one `use crate::{..};`, as cargo fmt keeps the hand-written modules.
  const item = (mod: string, items: string[]) => (items.length === 1 ? `${mod}::${items[0]}` : `${mod}::{${[...new Set(items)].sort().join(", ")}}`);
  for (const root of ["super", "crate"]) {
    const groups = new Map<string, string[]>();
    for (const u of [...uses].filter((u) => u.startsWith(`${root}::`))) {
      const [mod, it] = [u.slice(0, u.lastIndexOf("::")), u.slice(u.lastIndexOf("::") + 2)];
      groups.set(mod, [...(groups.get(mod) ?? []), it]);
    }
    // `crate::js` (a module itself, not an item of one): named as it is.
    const items = [...groups].sort().flatMap(([mod, its]) => (mod === root ? its : [item(mod.slice(root.length + 2), its)]));
    if (items.length) imports.push("", items.length === 1 ? `use ${root}::${items[0]};` : `use ${root}::{${items.join(", ")}};`);
  }
  const rust = [...header, "", ...imports, "", ...[...moduleItems.values()].flatMap((i) => [i, ""]), ...enums.map(emitEnum).flatMap((e) => [e, ""]), bodies.join("\n\n"), ""].join("\n");
  const mod = snake(ir.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""));
  const infos: Record<string, ComponentInfo> = {};
  for (const e of emitters) {
    const root = e.c.returns.length === 1 ? e.c.returns[0].jsx : undefined;
    const rootRule = root?.k === "el" ? t.element(root.tagKind === "host" ? "#host" : root.module, root.tag) : undefined;
    const og = groups.find((g) => g.owner === e.c.name);
    const group = og && og.name !== "group" ? { name: og.name, type: `${pascal(ir.file.replace(/^.*\//, "").replace(/\.tsx?$/, ""))}${pascal(og.name)}Group`, data: Object.fromEntries(og.data) } : undefined;
    // Enums its fields take from other modules (`InputSize` of `super::input`): their own module, so a
    // caller imports them from there, not from this module (which does not re-export them).
    const foreign = [...e.uses].flatMap((u) => {
      const m = u.match(/^(super::\w+)::([A-Z]\w*)$/);
      const d = m && !enums.some((x) => x.name === m[2]) ? e.foreignEnums.find((x) => x.name === m[2]) : undefined;
      return d ? [{ ...d, path: d.path ?? m![1] }] : [];
    });
    infos[e.c.name] = { path: `super::${mod}`, ctor: snake(e.c.name), fields: e.fields, events: e.events, enums: [...enums, ...foreign], rootData: rootRule?.data, group, classProp: !!e.api?.held && e.fields.some((f) => f.tsName === "class"), methods: e.methods };
  }
  // Characters that show nothing (a zero-width space) are written as escapes in the source.
  const visible = rust.replace(/[\u200B-\u200D\u2060\uFEFF]/g, (c) => `\\u{${c.codePointAt(0)!.toString(16).toUpperCase()}}`);
  return { rust: visible, components: comps.filter((c) => !own.has(c.name)).map((c) => c.name), gaps, infos };
}

export type { Call };

/** A struct of `file`'s types that holds functions, as a struct of accessors: each data field a memo,
 * each function (`Callback<(A,), R>` of data) a stored function; fields of other kinds (a DOM
 * element, a value holding functions itself) are left out, and reading one stays a `todo!()`.
 * Undefined for a struct with no function, or none of that name. */
export function accessorsOf(file: FileIR, name: string): Record<string, Accessor> | undefined {
  const defs = new Map<string, { kind: string; members: string[]; literals?: string[] }>();
  const add = (t: import("../ir.ts").RustType | undefined) => {
    for (const d of [...(t?.defines ?? []), ...(t?.nested ?? [])]) if (!defs.has(d.name) && d.name !== "Empty") defs.set(d.name, d);
  };
  for (const d of file.decls) {
    if (d.kind === "type" || d.kind === "const") add(d.type);
    if (d.kind === "const" && d.context) add(d.context.value);
    if (d.kind === "component") for (const p of d.props) add(p.type);
  }
  const def = defs.get(name);
  if (!def || def.kind !== "struct" || labelsOf(file, name)) return undefined;
  const split = (m: string) => [m.slice(0, m.indexOf(":")).trim().replace(/^r#/, ""), m.slice(m.indexOf(":") + 1).trim()];
  if (!def.members.some((m) => /^(?:Option<)?Callback</.test(split(m)[1]))) return undefined;
  const data = (t: string, seen: Set<string>): boolean => {
    const inner = t.match(/^(?:Option|Vec)<(.*)>$/)?.[1];
    if (inner !== undefined) return data(inner, seen);
    if (/^(f64|f32|usize|bool|SharedString)$/.test(t)) return true;
    const d = defs.get(t);
    if (!d || seen.has(t)) return false;
    if (d.kind === "enum") return !!d.literals?.length;
    seen.add(t);
    return d.members.every((m) => data(split(m)[1], seen));
  };
  const out: Record<string, Accessor> = {};
  for (const m of def.members) {
    const [k, t] = split(m);
    const key = k.replace(/_([a-z])/g, (_, c: string) => c.toUpperCase());
    // An optional function (`((v: T) => void) | undefined`): there or not, as the app gives it.
    const optional = /^Option<Callback</.test(t);
    const cb = (optional ? t.slice(7, -1) : t).match(/^Callback<\((.*?),?\), (.+)>$/);
    if (cb) {
      const args = cb[1] ? cb[1].split(/,\s*/).map(jsType) : [];
      const ret = jsType(cb[2]);
      if (args.every((a) => data(a, new Set())) && (ret === "()" || data(ret, new Set()))) out[key] = optional ? { kind: "fn", args, ret, optional } : { kind: "fn", args, ret };
      continue;
    }
    if (data(t, new Set())) out[key] = { kind: "memo", type: jsType(t) };
  }
  return out;
}

/** The Rust type a context is provided as: its own name, unless its value's type has it (agentui's
 * `VoiceModeContext` of a `VoiceModeContext | null`), then `<Name>Provided`. */
export function contextItem(name: string, value: string): string {
  return (optOf(value) ?? value) === name ? `${name}Provided` : name;
}

/** A component with nothing in it: the frame a hook's body is lowered in. */
/** A context's value that is a node or a portal's element: its crate::node type. */
function nodeContextType(v: { rust: string; ts?: string; unresolved?: string }): string | undefined {
  if (v.rust === "AnyElement" && (v.ts ?? "ReactNode") === "ReactNode") return "crate::node::Node";
  if (v.unresolved === "DOM type HTMLElement" && /^HTMLElement( \| null)?( \| undefined)?$/.test(v.ts ?? "")) return "Option<crate::node::Target>";
  return undefined;
}

/** `move || f()` as a closure: `f` itself where it is a function's path (clippy's redundant_closure). */
function thunk(code: string): string {
  return /^[\w:]+\(\)$/.test(code) && !/^(view|text)\(\)$/.test(code) ? code.slice(0, -2) : `move || ${code}`;
}

/** `!(c)`, a comparison flipped (`a > b` → `a <= b`; clippy's neg_cmp_op_on_partial_ord). */
export function negate(c: string): string {
  if (/^[\w.:]+\(\)$/.test(c) || /^[\w.:]+\(\)\.[\w_]+\(\)$/.test(c)) return `!${c}`;
  // `a || b > 0` is not one comparison: only a condition with no `||`/`&&` outside parentheses flips.
  if (topLevelLogic(c)) return `!(${c})`;
  const m = c.match(/^(\(?[\w.()|& ]+? as f64\)?|[\w.()]+) (>|<|>=|<=) ([\w.()]+)$/);
  if (m) return `${m[1]} ${({ ">": "<=", "<": ">=", ">=": "<", "<=": ">" } as Record<string, string>)[m[2]]} ${m[3]}`;
  return `!(${c})`;
}

/** Whether `c` has `||` or `&&` outside its parentheses. */
function topLevelLogic(c: string): boolean {
  let depth = 0;
  for (let i = 0; i < c.length; i++) {
    const ch = c[i];
    if (ch === "(" || ch === "[" || ch === "{") depth++;
    else if (ch === ")" || ch === "]" || ch === "}") depth--;
    else if (depth === 0 && (c.startsWith("||", i) || c.startsWith("&&", i))) return true;
  }
  return false;
}

function emptyComponent(): ComponentIR {
  return { kind: "component", name: "", exported: false, loc: { line: 0, col: 0 } as never, wrappers: [], props: [], rest: undefined as never, hooks: [], locals: [], returns: [], unknown: [], blockers: [] } as unknown as ComponentIR;
}
