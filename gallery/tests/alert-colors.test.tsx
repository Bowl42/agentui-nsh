// Source destructive story checks actual resolved text colors in both appearances.
import { test, open, expect } from "nsh/test";
for (const colorScheme of ["light", "dark"] as const) {
  test(`destructive alert title and description inherit error ink in ${colorScheme}`, async () => {
    const app = await open("fixtures/alert-colors.tsx", { platform: "macos", colorScheme });
    const error = app.spanStyle("text:Error ink").color;
    for (const text of ["Something went wrong!", "The tool call failed."])
      expect(app.spanStyle(`text:${text}`).color).toBe(error);
    // agentui: a destructive alert's description is the error ink at 90% (`text-destructive/90`).
    for (const text of ["Your session has expired. Please log in again.", "Check the tool credentials and try again."]) {
      expect(app.spanStyle(`text:${text}`).color).not.toBe(error);
      expect(app.spanStyle(`text:${text}`).color).not.toBe(app.spanStyle("text:Normal ink").color);
    }
    expect(app.spanStyle("text:Run finished").color).toBe(app.spanStyle("text:Normal ink").color);
    expect(app.spanStyle("text:The run completed successfully.").color).toBe(app.spanStyle("text:Muted ink").color);
    expect(error).not.toBe(app.spanStyle("text:Normal ink").color);
  });
}
