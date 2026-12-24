// Verifies source chip names and changes that remain facts in controlled and quiet footers.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/changes-footer.tsx", { width: 800, height: 800, platform: "macos" });
test("Sources strips www preserves custom titles and uses 28pt chips", async () => {
  using app = await start();
  expect(app.count("role:list[Sources] >> role:link")).toBe(5);
  for (const [title, icon] of [["Rich report", "R"], ["Second report", "S"]]) {
    await app.waitFor(`role:link[${title}]`);
    expect(app.shows(`role:link[${title}] >> text:${icon}`)).toBe(true);
    expect(app.shows(`role:link[${title}] >> text:${title}`)).toBe(true);
  }
  for (const name of ["example.com", "acme.example.com", "Sample reference"]) {
    expect(app.accessibility(`role:link[${name}]`)?.name).toBe(name);
    expect(app.layout(`role:link[${name}]`)!.height).toBe(28);
  }
});
test("InTheFooterControlled starts open with a functional summary and closes", async () => {
  using app = await start();
  expect(app.accessibility("id:controlled")?.expanded).toBe(true);
  expect(app.accessibility("id:controlled")?.name).toContain("2 updated files");
  expect(app.shows("role:region[2 updated files]")).toBe(true);
  expect(app.shows("role:button[Status added src/sample.ts +1 −0]")).toBe(true);
  await app.press("id:controlled");
  expect(app.accessibility("id:controlled")?.expanded).toBe(false);
  expect(app.shows("role:region[2 updated files]")).toBe(false);
});
test("InTheFooterHover retains an operable changes fact after hidden actions", async () => {
  using app = await start();
  expect(app.viewStyle("id:quiet-action")!.effectiveOpacity).toBe(0);
  expect(app.viewStyle("id:hover")!.effectiveOpacity).toBe(1);
  const action = app.layout("id:quiet-action")!,
    trigger = app.layout("id:hover")!;
  expect(trigger.x).toBeGreaterThan(action.x + action.width);
  await app.press("id:hover");
  expect(app.shows("role:region[2 files changed]")).toBe(true);
});
