export { };
export namespace JSX {
  type Element = import("react").ReactElement;
  interface IntrinsicElements extends globalThis.JSX.IntrinsicElements {}
  interface ElementChildrenAttribute {
    children: {};
  }
  interface IntrinsicAttributes {
    key?: import("react").Key;
  }
}
export function jsx(type: unknown, props: unknown): JSX.Element;
export function jsxs(type: unknown, props: unknown): JSX.Element;
export const Fragment: unknown;
