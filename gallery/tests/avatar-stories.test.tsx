// Avatar story assertions cover loaded images, sizes, overlap, overflow names and empty-state placement.
import { test, open, expect } from "nsh/test";
test("local avatar image exposes its accessible name", async () => {
  const app = await open("fixtures/avatar-stories.tsx", { platform: "macos" });
  expect(app.accessibility("id:portrait")?.name).toBe("sam");
  expect(app.accessibility("id:portrait")?.role).toBe("image");
});
test("avatar sizes keep 24 32 and 40 point bounds with matching initials", async () => {
  const app = await open("fixtures/avatar-stories.tsx", { platform: "macos" });
  for (const [size, points, font] of [
    ["sm", 24, 12],
    ["default", 32, 14],
    ["lg", 40, 14],
  ] as const) {
    const box = app.layout(`id:size-${size}`)!;
    expect(box.width).toBe(points);
    expect(box.height).toBe(points);
    expect(app.spanStyle(`id:size-${size} >> text:SA`).fontSize).toBe(font);
  }
});
test("avatar groups overlap by eight points in source reading order", async () => {
  const app = await open("fixtures/avatar-stories.tsx", { platform: "macos" });
  for (const size of ["sm", "default", "lg"]) {
    const sam = app.layout(`id:${size}-sam`)!,
      acme = app.layout(`id:${size}-acme`)!,
      example = app.layout(`id:${size}-example`)!;
    expect(acme.x - sam.x - sam.width).toBe(-8);
    expect(example.x - acme.x - acme.width).toBe(-8);
    const names: string[] = [];
    const visit = (node: ReturnType<typeof app.accessibility>) => {
      if (!node) return;
      if (node.role === "image") names.push(node.name);
      for (const child of node.children) visit(child);
    };
    visit(app.accessibility(`id:group-${size}`));
    expect(names).toEqual(["sam", "acme", "example"]);
  }
});
test("avatar icon count has a spoken overflow label", async () => {
  const app = await open("fixtures/avatar-stories.tsx", { platform: "macos" });
  expect(app.accessibility("label:More people")?.name).toBe("More people");
  expect(app.layout("label:More people")?.width).toBe(32);
});
test("avatar group is centered above empty state title", async () => {
  const app = await open("fixtures/avatar-stories.tsx", { platform: "macos" });
  const outer = app.layout("id:empty")!,
    group = app.layout("id:empty-group")!,
    title = app.layout("text:No team members")!;
  expect(Math.round(group.x + group.width / 2)).toBe(Math.round(outer.x + outer.width / 2));
  expect(title.y).toBeGreaterThan(group.y + group.height);
});

test("avatar warning badge uses the warning background token", async () => {
  const app = await open("fixtures/avatar-stories.tsx", { platform: "macos" });
  expect(app.viewStyle("id:warning-badge")?.backgroundColor).toBe(app.viewStyle("id:warning-ink")?.backgroundColor);
  expect(app.viewStyle("id:warning-badge")?.backgroundColor).toBeTruthy();
});
