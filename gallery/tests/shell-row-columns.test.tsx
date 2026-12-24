// Source mixed rows share logical end columns despite children, details, missing statuses and times.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
const modes = (await isHeadless()) ? ["hover", "focus", "touch"] : ["hover", "focus"];
for (const rtl of [false, true]) {
  for (const mode of modes)
    test(`Tree RowEndsInColumns${rtl ? "RightToLeft" : ""} aligns project actions with conversation marks under ${mode}`, async () => {
      const app = await open(`fixtures/shell-row-columns${rtl ? "-rtl" : ""}.tsx`, {
        platform: "macos",
        width: 1200,
        height: 800,
        ...(mode === "touch" ? { modules: { nsh: { platform: { os: "ios", idiom: "pad" } } } } : {}),
      });
      const rows = [
        { id: "web", name: "web", project: true },
        { id: "ship", name: "Ship the web app", status: "Running" },
        { id: "tests", name: "Run the web tests", status: "Needs you" },
        { id: "docs", name: "Write the docs", status: "Unread" },
        { id: "plain", name: "Plan the release" },
        { id: "api", name: "api", project: true, status: "Running" },
        { id: "app", name: "app", project: true },
        { id: "sync", name: "Review cache sync" },
      ];
      const columns: number[][] = [[], [], []];
      for (const row of rows) {
        if (mode === "hover") await app.hover(`id:sidebar-row:${row.id}`);
        if (mode === "focus") {
          // agentui keeps row actions mounted at opacity-0 so keyboard Tab reaches them, then
          // reveals them on group-focus-within (the old TSX library mounted them lazily).
          for (let steps = 0; (app.viewStyle(`role:button[More for ${row.name}]`)?.opacity ?? 0) < 0.5 && steps < 80; steps++)
            await app.keyboard.press("tab");
        }
        const box = app.layout(`id:sidebar-row:${row.id}`)!;
        const more = app.layout(`role:button[More for ${row.name}]`)!;
        const second = app.layout(
          row.project ? `role:button[New conversation in ${row.name}]` : `id:sidebar-mark:${row.id}`,
        )!;
        const distance = (b: typeof box) => (rtl ? b.x + b.width / 2 - box.x : box.x + box.width - b.x - b.width / 2);
        columns[0].push(distance(more));
        columns[1].push(distance(second));
        expect(Math.abs(more.y + more.height / 2 - second.y - second.height / 2)).toBeLessThanOrEqual(1);
        expect(Math.round(distance(second) - distance(more))).toBe(28);
        if (row.status) {
          const status = app.layout(`id:sidebar-row:${row.id} >> role:image[${row.status}]`)!;
          columns[2].push(distance(status));
          expect(Math.abs(more.y + more.height / 2 - status.y - status.height / 2)).toBeLessThanOrEqual(1);
        }
      }
      expect(columns[2].length).toBe(4);
      for (const column of columns)
        for (const value of column) expect(Math.abs(value - column[0])).toBeLessThanOrEqual(1);
    });
}
