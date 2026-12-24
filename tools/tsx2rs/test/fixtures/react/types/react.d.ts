// A minimal stand-in for @types/react: enough for the fixtures to type-check.
export type ReactNode = ReactElement | string | number | boolean | null | undefined | ReactNode[];
export interface ReactElement {
  type: unknown;
  props: unknown;
}
export type Key = string | number;
export interface RefObject<T> {
  current: T | null;
}
export type Ref<T> = RefObject<T> | ((instance: T | null) => void) | null;
export interface SyntheticEvent<T = Element> {
  currentTarget: T;
  preventDefault(): void;
  stopPropagation(): void;
}
export type MouseEvent<T = Element> = SyntheticEvent<T> & { clientX: number; clientY: number };
export type KeyboardEvent<T = Element> = SyntheticEvent<T> & { key: string };
export interface DOMAttributes<T> {
  children?: ReactNode;
  onClick?: (event: MouseEvent<T>) => void;
  onKeyDown?: (event: KeyboardEvent<T>) => void;
}
export interface HTMLAttributes<T> extends DOMAttributes<T> {
  key?: Key;
  ref?: Ref<T>;
  className?: string;
  id?: string;
  role?: string;
  tabIndex?: number;
  title?: string;
  style?: Record<string, string | number>;
  "aria-label"?: string;
  "aria-invalid"?: boolean;
  "data-slot"?: string;
}
export interface ButtonHTMLAttributes<T> extends HTMLAttributes<T> {
  type?: "button" | "submit" | "reset";
  disabled?: boolean;
  form?: string;
}
export type FormEvent<T = Element> = SyntheticEvent<T>;
export interface FormHTMLAttributes<T> extends HTMLAttributes<T> {
  onSubmit?: (event: FormEvent<T>) => void;
}
export interface InputHTMLAttributes<T> extends HTMLAttributes<T> {
  type?: string;
  value?: string;
}
export interface ImgHTMLAttributes<T> extends HTMLAttributes<T> {
  src?: string;
  alt?: string;
  draggable?: boolean;
}
interface Elements {
  div: HTMLAttributes<HTMLDivElement>;
  span: HTMLAttributes<HTMLSpanElement>;
  p: HTMLAttributes<HTMLParagraphElement>;
  h2: HTMLAttributes<HTMLHeadingElement>;
  ul: HTMLAttributes<HTMLUListElement>;
  li: HTMLAttributes<HTMLLIElement>;
  button: ButtonHTMLAttributes<HTMLButtonElement>;
  form: FormHTMLAttributes<HTMLFormElement>;
  input: InputHTMLAttributes<HTMLInputElement>;
  img: ImgHTMLAttributes<HTMLImageElement>;
}
export type ComponentProps<T extends keyof Elements | ((props: any) => unknown)> = T extends keyof Elements
  ? Elements[T] & { ref?: Ref<unknown>; key?: Key }
  : T extends (props: infer P) => unknown
    ? P
    : never;
export function memo<P, R>(component: (props: P) => R, compare?: (before: P, after: P) => boolean): (props: P) => R;
export function useState<S>(initial: S | (() => S)): [S, (next: S | ((prev: S) => S)) => void];
export function useEffect(effect: () => void | (() => void), deps?: readonly unknown[]): void;
export function useLayoutEffect(effect: () => void | (() => void), deps?: readonly unknown[]): void;
export function useMemo<T>(factory: () => T, deps: readonly unknown[]): T;
export function useCallback<T extends (...args: never[]) => unknown>(fn: T, deps: readonly unknown[]): T;
export function useRef<T>(initial: T | null): RefObject<T>;
export function useId(): string;
export interface Context<T> {
  Provider: (props: { value: T; children?: ReactNode }) => ReactElement;
  /** React 19: the context is its own provider (`<XContext value>`). */
  (props: { value: T; children?: ReactNode }): ReactElement;
}
export type CSSProperties = Record<string, string | number>;
export function createContext<T>(value: T): Context<T>;
export function useContext<T>(context: Context<T>): T;
declare global {
  namespace JSX {
    type Element = ReactElement;
    interface ElementChildrenAttribute {
      children: {};
    }
    interface IntrinsicAttributes {
      key?: Key;
    }
    interface IntrinsicElements extends Elements {}
  }
}
