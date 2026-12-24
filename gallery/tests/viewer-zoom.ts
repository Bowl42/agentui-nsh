// ViewerZoom names its button with the current percentage, including when fitted.
import type { AccessibilityNode, App } from "nsh/test";

export function zoomButton(app: App): string {
  const root = app.accessibility();
  const pending: AccessibilityNode[] = root ? [root] : [];
  while (pending.length) {
    const node = pending.shift()!;
    if (node.role === "button" && /^Zoom \d+%$/.test(node.name)) return `role:button[${node.name}]`;
    pending.push(...node.children);
  }
  throw new Error("No zoom button with a percentage in its accessible name");
}
