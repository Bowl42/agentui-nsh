// Source size variants preserve track geometry while changing checked state.
import { test, open, expect } from "nsh/test";
test("switch sizes retain their tracks through keyboard changes", async () => {
  const app = await open("fixtures/switch-sizes.tsx", { platform: "macos" });
  // agentui's tracks (src/components/ui/switch.tsx:22, af666c4): w-6 h-[calc(0.75rem+2px)] (14)
  // and w-8 h-[calc(1rem+2.4px)] (18.4 -> 18 at 1x headless, 18.5 at 2x macOS Retina).
  for (const [id, width, height, tol] of [
    ["small", 24, 14, 0],
    ["normal", 32, 18.4, 0.5],
  ] as const) {
    expect(app.layout(`id:${id}`)!.width).toBe(width);
    expect(Math.abs(app.layout(`id:${id}`)!.height - height)).toBeLessThanOrEqual(tol);
    await app.keyboard.press("tab");
    await app.keyboard.press("space");
    expect(app.accessibility(`id:${id}`)?.checked).toBe("true");
    expect(app.layout(`id:${id}`)!.width).toBe(width);
    expect(Math.abs(app.layout(`id:${id}`)!.height - height)).toBeLessThanOrEqual(tol);
  }
  expect(app.accessibility("id:small")?.checked).toBe("true");
});
