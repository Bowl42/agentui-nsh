// Every use of a DOM or browser API in a project, one site each, with what it
// is for, where it sits (file, top-level declaration, the effect or handler
// inside it) and, for DOM queries, the selector. The input of the primitive
// layer's analysis: which sites are coupling that is wrong
// even on the web, which are a real platform need, and which reimplement a
// platform component.
//
// A site is a name the checker resolves to TypeScript's lib.dom. Closers of a
// pair (`removeEventListener`, `clearTimeout`, `disconnect`) and fields of
// value objects (`rect.top`, `entry.width`) are not sites of their own.
import type { Project } from "./program.ts";
import { ts } from "./ts.ts";

type Node = import("typescript").Node;

/** DOM name → what it is for. */
export const domPurpose: Record<string, string> = Object.create(null);
const groups: Record<string, string[]> = {
  "query-selector": ["querySelector", "querySelectorAll", "matches", "getElementById", "getElementsByClassName", "getElementsByTagName"],
  "query-ancestor": ["closest", "parentElement", "parentNode", "offsetParent", "getRootNode", "ownerDocument"],
  "query-children": ["children", "firstElementChild", "lastElementChild", "nextElementSibling", "previousElementSibling", "childNodes", "isConnected", "tagName"],
  "attributes": ["dataset", "getAttribute", "setAttribute", "removeAttribute", "hasAttribute", "toggleAttribute", "classList", "escape"],
  "inline-style": ["style"],
  "dom-build": ["createElement", "createTextNode", "appendChild", "removeChild", "replaceWith", "insertBefore", "textContent", "innerText", "innerHTML"],
  "mutation-observer": ["MutationObserver"],
  measure: ["getBoundingClientRect", "getClientRects", "offsetWidth", "offsetHeight", "offsetTop", "offsetLeft", "clientWidth", "clientHeight", "scrollWidth", "scrollHeight", "getComputedStyle", "elementFromPoint", "elementsFromPoint"],
  "resize-observer": ["ResizeObserver"],
  scroll: ["scrollTop", "scrollLeft", "scrollTo", "scrollBy", "scrollIntoView", "scrollIntoViewIfNeeded"],
  viewability: ["IntersectionObserver"],
  focus: ["focus", "blur", "activeElement", "setSelectionRange", "selectionStart", "selectionEnd", "select", "tabIndex"],
  "press-outside": ["contains"],
  listener: ["addEventListener"],
  "synthetic-event": ["dispatchEvent", "CustomEvent", "KeyboardEvent", "PointerEvent", "MouseEvent", "FocusEvent", "InputEvent"],
  "event-object": ["preventDefault", "stopPropagation", "defaultPrevented", "currentTarget", "target", "relatedTarget", "key", "code", "metaKey", "ctrlKey", "shiftKey", "altKey", "isComposing", "nativeEvent", "button", "buttons"],
  pointer: ["clientX", "clientY", "pointerId", "pointerType", "touches", "setPointerCapture", "releasePointerCapture", "deltaX", "deltaY"],
  timers: ["requestAnimationFrame", "setTimeout", "setInterval", "queueMicrotask", "requestIdleCallback", "performance"],
  env: ["innerWidth", "innerHeight", "devicePixelRatio", "visualViewport", "matchMedia"],
  clipboard: ["clipboard", "ClipboardItem", "writeText", "readText"],
  storage: ["localStorage", "sessionStorage"],
  selection: ["getSelection", "createRange", "Range", "Selection", "caretRangeFromPoint", "caretPositionFromPoint", "startContainer", "commonAncestorContainer", "cloneContents", "setEndAfter", "setStart", "setEnd"],
  "text-highlight": ["Highlight", "highlights", "NodeFilter", "createTreeWalker"],
  media: ["play", "pause", "currentTime", "duration", "paused", "volume", "muted", "playbackRate", "ended", "HTMLVideoElement", "HTMLAudioElement", "MediaRecorder", "getUserMedia", "AudioContext", "videoWidth", "videoHeight"],
  canvas: ["getContext", "CanvasRenderingContext2D", "toDataURL", "toBlob", "drawImage", "OffscreenCanvas"],
  fullscreen: ["requestFullscreen", "exitFullscreen", "fullscreenElement", "requestPictureInPicture", "pictureInPictureElement"],
  "url-blob": ["URL", "createObjectURL", "location", "history", "open"],
  network: ["fetch"],
  "image-load": ["onload", "onerror", "crossOrigin", "decode", "naturalWidth", "naturalHeight", "complete"],
};
for (const [purpose, names] of Object.entries(groups)) for (const n of names) domPurpose[n] = purpose;

/** Closers of a pair: counted with their opener. */
const closers = new Set(["removeEventListener", "clearTimeout", "clearInterval", "cancelAnimationFrame", "cancelIdleCallback", "disconnect", "unobserve", "revokeObjectURL"]);

export interface DomUse {
  file: string;
  /** The top-level declaration it sits in. */
  decl: string;
  /** The function inside the declaration it sits in (an effect's callback, a handler), when not in render. */
  unit?: string;
  name: string;
  purpose: string;
  /** A query's selector, or a listener's event type, when literal. */
  arg?: string;
  line: number;
}

function topDecl(n: Node): string {
  let cur: Node | undefined = n;
  let name = "(module)";
  while (cur && !ts.isSourceFile(cur)) {
    if ((ts.isFunctionDeclaration(cur) || ts.isClassDeclaration(cur)) && cur.name && ts.isSourceFile(cur.parent)) name = cur.name.text;
    if (ts.isVariableDeclaration(cur) && ts.isIdentifier(cur.name) && cur.parent?.parent && ts.isVariableStatement(cur.parent.parent) && ts.isSourceFile(cur.parent.parent.parent)) name = cur.name.text;
    cur = cur.parent;
  }
  return name;
}

/** The outermost function inside the top-level declaration's own function. */
function unitOf(n: Node, sf: import("typescript").SourceFile): string | undefined {
  const fns: Node[] = [];
  for (let cur: Node | undefined = n.parent; cur && !ts.isSourceFile(cur); cur = cur.parent) {
    if (ts.isArrowFunction(cur) || ts.isFunctionExpression(cur) || ts.isFunctionDeclaration(cur)) fns.push(cur);
  }
  // fns: innermost first; the last is the declaration itself.
  if (fns.length < 2) return undefined;
  const u = fns[fns.length - 2];
  const p = u.parent;
  if (p && ts.isCallExpression(p)) return p.expression.getText(sf).split(".").pop();
  if (p && ts.isVariableDeclaration(p)) return p.name.getText(sf);
  if (p && ts.isJsxExpression(p) && p.parent && ts.isJsxAttribute(p.parent)) return p.parent.name.getText(sf);
  if (ts.isFunctionDeclaration(u) && u.name) return u.name.text;
  return "function";
}

export function domUses(project: Project): DomUse[] {
  const out: DomUse[] = [];
  for (const sf of project.files) {
    const file = project.rel(sf.fileName);
    const visit = (n: Node) => {
      if (ts.isIdentifier(n) && (domPurpose[n.text] || closers.has(n.text)) && !closers.has(n.text)) {
        const p = n.parent;
        const typePosition = p && (ts.isTypeReferenceNode(p) || ts.isQualifiedName(p) || ts.isExpressionWithTypeArguments(p) || ts.isTypeQueryNode(p) || ts.isJsxAttribute(p));
        if (!typePosition) {
          const sym = project.checker.getSymbolAtLocation(n);
          const decl = sym?.declarations?.[0]?.getSourceFile().fileName ?? "";
          if (/lib\.dom(\.iterable)?\.d\.ts$/.test(decl)) {
            let arg: string | undefined;
            const call = p && ts.isPropertyAccessExpression(p) && p.name === n ? p.parent : p;
            if (call && ts.isCallExpression(call) && call.arguments[0]) arg = call.arguments[0].getText(sf).replace(/\s+/g, " ").slice(0, 80);
            out.push({ file, decl: topDecl(n), unit: unitOf(n, sf), name: n.text, purpose: domPurpose[n.text], arg, line: sf.getLineAndCharacterOfPosition(n.getStart(sf)).line + 1 });
          }
        }
      }
      ts.forEachChild(n, visit);
    };
    visit(sf);
  }
  return out;
}
