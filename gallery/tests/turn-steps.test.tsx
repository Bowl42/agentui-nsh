// Measures grouped step rhythm and live-to-completed disclosure transitions from agentui.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
const start = () => open("./fixtures/turn-steps.tsx", { platform: "macos", width: 900, height: 1000 });
test("StepsOpened keeps collapsed exploration and twelve-point paragraph gaps", async () => {
  using app = await start();
  expect(app.accessibility("id:steps:work")?.expanded).toBe(true);
  expect(app.accessibility("id:read-a:look")?.expanded).toBe(false);
  expect(app.accessibility("id:edit:run")?.name).toContain("1 failed");
  const gap = (a: string, b: string) => {
    const x = app.layout(a)!,
      y = app.layout(b)!;
    return y.y - x.y - x.height;
  };
  expect(gap("id:read-a:look", "id:plan:part")).toBe(12);
  expect(gap("id:edit:run", "id:answer:part")).toBe(12);
  expect(app.shows("id:steps:work:failures")).toBe(false);
});
test("StepsRunning keeps the live command in a closed run and retains its fold through completion", async () => {
  using app = await start();
  await app.press("Run steps");
  expect(app.accessibility("id:steps:work")?.name).toBe("Working · 47s");
  expect(app.accessibility("id:read-a:look")?.name).toBe("Read 2 files, listed 1 folder");
  expect(app.accessibility("id:edit:run")?.name).toBe("Running acme test");
  expect(app.accessibility("id:edit:run")?.expanded).toBe(false);
  expect(app.count("role:progressbar")).toBe(1);
  expect(app.shows("id:test")).toBe(false);
  await app.press("Finish steps");
  expect(app.accessibility("id:edit:run")?.expanded).toBe(false);
  expect(app.accessibility("id:edit:run")?.name).toBe("Edited a file, ran 2 commands · 1 failed");
  expect(app.count("role:progressbar")).toBe(0);
  expect(app.shows("id:answer:part")).toBe(true);
});

test("StepsFailedOpened retains the kind icon, command label, tail tones and hover duration", async () => {
  using app = await start();
  await app.press("id:edit:run");
  await app.press("id:test");
  expect(app.accessibility("id:test")?.name).toContain("Exit 1");
  expect(app.shows("id:test:icon")).toBe(true);
  expect(app.layout("id:test:command-header")!.height).toBe(32);
  expect(app.spanStyle("id:test:command-header >> text:acme test").fontFamily ?? "").not.toContain("mono");
  expect(app.shows("role:button[Show 86 earlier lines]")).toBe(true);
  expect(app.accessibility("id:edit")?.name).toContain("+4 −2");
  await app.hover("id:steps:work");
  expect(app.viewStyle("id:test:duration")?.opacity).toBe(0);
  await app.hover("id:test");
  expect(app.viewStyle("id:test:duration")?.opacity).toBe(1);
  const plain = app.spanStyle("id:test:output >> text:Mismatch").color;
  expect(app.spanStyle("id:test:output >> text:Expected sample").color).toBe(plain);
  expect(app.spanStyle("id:test:output >> text:Received sample").color).toBe(plain);
  expect(app.spanStyle("id:test:output >> text:Tests 1 failed").color).not.toBe(plain);
  await app.press("id:test:command >> role:button[Copy command]");
  expect(app.clipboard()).toBe("acme test");
  if (!(await isHeadless())) {
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/steps-failed-${scheme}.png`);
    }
  }
  await app.press("Show 86 earlier lines");
  expect(app.texts().join("\n")).toContain("Sample check 1");
});
