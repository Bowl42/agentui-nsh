// Group A Rust primitives verified directly against agentui (af666c4) values:
// Empty (src/components/ui/empty.tsx), Kbd (kbd.tsx), Table (table.tsx),
// Breadcrumb (breadcrumb.tsx), Skeleton (skeleton.tsx), AspectRatio (aspect-ratio.tsx).
import { test, open, expect } from "nsh/test";

const fixture = "fixtures/parity-forms.tsx";

for (const colorScheme of ["light", "dark"] as const) {
  test(`group A components match agentui af666c4 at rest in ${colorScheme}`, async () => {
    const app = await open(fixture, { platform: "macos", colorScheme, width: 1600, height: 1600 });
    const mutedBg = app.viewStyle("id:probe:bg:muted")?.backgroundColor;
    expect(mutedBg).toBeTruthy();

    // Empty (empty.tsx:9,32, af666c4): full width of w-96 (384), EmptyMedia icon is size-8 (32x32) bg-muted.
    expect(app.layout("id:rs:empty")?.width).toBe(384);
    expect(app.layout("id:rs:empty")?.height).toBeGreaterThan(100);
    expect([app.layout("id:rs:empty-media")?.width, app.layout("id:rs:empty-media")?.height]).toEqual([32, 32]);
    expect(app.viewStyle("id:rs:empty-media")?.backgroundColor).toBe(mutedBg);
    expect(app.layout("id:rs:empty-muted")?.width).toBe(384);
    expect(app.viewStyle("id:rs:empty-muted")?.backgroundColor).toBe(mutedBg);

    // Kbd & KbdGroup (kbd.tsx:7,19, af666c4): h-5 (20pt), min-w-5 (20pt), bg-muted.
    for (const id of ["rs:kbd", "rs:kbd-icons", "rs:kbd-mono"]) {
      const box = app.layout(`id:${id}`)!;
      expect({ id, height: box.height }).toEqual({ id, height: 20 });
      expect(box.width).toBeGreaterThanOrEqual(20);
      expect({ id, bg: app.viewStyle(`id:${id}`)?.backgroundColor }).toEqual({ id, bg: mutedBg });
    }
    expect(app.layout("id:rs:kbd-group")?.height).toBe(20);

    // Table (table.tsx:12, af666c4): table role + name inside scroll wrapper, full w-96 width.
    expect(app.layout("id:rs:table")?.width).toBe(384);
    const tableA11y = app.accessibility("id:rs:table >> role:table");
    expect(tableA11y?.role).toBe("table");
    expect(tableA11y?.name).toBe("Agents");
    expect(app.layout("id:rs:table-row")?.height).toBeGreaterThan(0);
    expect(app.layout("id:rs:table-selected")?.height).toBe(app.layout("id:rs:table-row")?.height);

    // Breadcrumb, Skeleton (skeleton.tsx:6: bg-muted), AspectRatio (w-40 = 160, 16:9 -> 90).
    expect(app.layout("id:rs:breadcrumb")?.height).toBeGreaterThan(0);
    expect(app.layout("id:rs:breadcrumb-item")?.height).toBeGreaterThan(0);
    expect([app.layout("id:rs:skeleton")?.width, app.layout("id:rs:skeleton")?.height]).toEqual([96, 16]);
    expect(app.viewStyle("id:rs:skeleton")?.backgroundColor).toBe(mutedBg);
    expect([app.layout("id:rs:skeleton-circle")?.width, app.layout("id:rs:skeleton-circle")?.height]).toEqual([32, 32]);
    expect(app.viewStyle("id:rs:skeleton-circle")?.backgroundColor).toBe(mutedBg);
    expect([app.layout("id:rs:aspect")?.width, app.layout("id:rs:aspect")?.height]).toEqual([160, 90]);
  });

  test(`group A texts match agentui af666c4 in ${colorScheme}`, async () => {
    const app = await open(fixture, { platform: "macos", colorScheme, width: 1600, height: 1600 });
    const fg = app.spanStyle("text:Ink foreground").color;
    const muted = app.spanStyle("text:Ink muted").color;

    // EmptyTitle (text-sm font-medium, 14/20) & EmptyDescription (text-sm/relaxed, 14/22.75, text-muted-foreground).
    const title = app.spanStyle("id:rs:empty >> text:No projects");
    expect([title.fontSize, title.fontWeight, title.color]).toEqual([14, 500, fg]);
    const desc = app.spanStyle("id:rs:empty >> text:Add one from ~/code/app.");
    expect([desc.fontSize, desc.lineHeight, desc.color]).toEqual([14, 22.75, muted]);
    const mutedTitle = app.spanStyle("id:rs:empty-muted >> text:Nothing here");
    expect([mutedTitle.fontSize, mutedTitle.fontWeight, mutedTitle.color]).toEqual([14, 500, fg]);

    // Kbd texts (kbd.tsx:7: text-xs font-medium text-muted-foreground, 12pt/500; mono uses monospace).
    for (const [part, label] of [
      ["kbd", "⌘K"],
      ["kbd-icons", "Move"],
      ["kbd-mono", "File"],
    ] as const) {
      const style = app.spanStyle(`id:rs:${part} >> text:${label}`);
      expect({ part, fontSize: style.fontSize, fontWeight: style.fontWeight, color: style.color }).toEqual({
        part,
        fontSize: 12,
        fontWeight: 500,
        color: muted,
      });
      if (part === "kbd-mono") expect(style.fontFamily).toContain("monospace");
    }

    // Table texts (table.tsx: text-sm 14pt).
    for (const [part, label] of [
      ["table", "Name"],
      ["table", "linux-box"],
      ["table-selected", "acme"],
    ] as const) {
      const sel = `id:rs:${part} >> text:${label}`;
      expect(app.layout(sel)?.width).toBeGreaterThan(0);
      expect(app.spanStyle(sel).fontSize).toBe(14);
      expect(app.spanStyle(sel).color).toBe(fg);
    }
  });
}
