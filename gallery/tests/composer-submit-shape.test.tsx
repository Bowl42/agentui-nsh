// Read resolved dimensions and theme color; native captures verify circular corners.
import { open, test, expect } from "nsh/test";
for (const platform of ["macos", "ios"] as const)
  test("submit and stop use circular control dimensions on " + platform, async () => {
    let app;
    try {
      app = await open("./fixtures/composer-submit-shape.tsx", { platform });
    } catch (error) {
      if (platform === "ios" && String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED"))
        return;
      throw error;
    }
    const size = platform === "ios" ? 36 : 32;
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.press("Ready");
      expect(app.layout("id:composer:submit")!.width).toBe(size);
      expect(app.layout("id:composer:submit")!.height).toBe(size);
      expect(app.viewStyle("id:composer:submit")!.backgroundColor).toBe(app.spanStyle("text:Primary reference").color);
      await app.press("Streaming");
      expect(app.layout("label:Stop")!.width).toBe(size);
      expect(app.layout("label:Stop")!.height).toBe(size);
      expect(app.layout("id:composer:submit-glyph")!.width).toBe(14);
      await app.press("Empty");
      expect(app.accessibility("label:Send")?.disabled).toBe(true);
    }
  });
