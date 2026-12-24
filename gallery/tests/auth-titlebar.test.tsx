// Source titlebar stories reserve native drag chrome above both responsive layouts.
import { test, open, expect } from "nsh/test";
for (const [name, width] of [
  ["Titlebar", 1280],
  ["TitlebarNarrow", 390],
] as const)
  test(name + " keeps brand and switch below the native drag row", async () => {
    const app = await open("./fixtures/auth-titlebar.tsx", { platform: "macos", width, height: 844 });
    const bar = app.layout("id:auth:titlebar")!,
      top = app.layout("id:auth:top")!;
    expect(bar.y).toBe(0);
    expect(bar.height).toBe(52);
    expect(bar.width).toBe(width);
    expect(top.y).toBe(60);
    expect(app.layout("id:brand")!.y >= 60).toBe(true);
    if (width > 768) expect(app.layout("id:auth:aside")!.y).toBe(0);
  });
