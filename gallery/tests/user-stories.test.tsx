// Pins source user-message line geometry, functional labels, mention names and controlled author state.
import { expect, open, test } from "nsh/test";
const start = () => open("./fixtures/user-stories.tsx", { width: 900, height: 1600 });
test("Long clips six visual lines and expands beyond twenty with a reader action", async () => {
  using app = await start();
  expect(app.layout("id:long:content")!.height).toBe(168);
  expect(app.texts()).toContain("24 lines");
  expect(app.texts()).toContain("· 72 words");
  await app.press("id:long >> role:button[Open in reader]");
  expect(app.texts()).toContain("Opened reader; changes 0");
  await app.press("id:long >> role:button[Show all]");
  expect(app.accessibility("id:long >> role:button[Show less]")?.expanded).toBe(true);
  expect(app.layout("id:long:content")!.height).toBe(672);
});
test("Labels preserves functional counts author heading and custom reader action", async () => {
  using app = await start();
  expect(app.accessibility("role:header[Reader]")?.level).toBe(2);
  expect(app.texts()).toContain("24 rows");
  expect(app.texts()).toContain("· 72 terms");
  await app.press("id:labels >> role:button[Read all]");
  expect(app.accessibility("id:labels >> role:button[Read less]")?.expanded).toBe(true);
  await app.press("id:labels >> role:button[Read separately]");
  expect(app.texts()).toContain("Opened custom; changes 0");
});
test("Mentions combines file name and detail and invokes its action", async () => {
  using app = await start();
  await app.press("role:button[spec.pdf 12 pages]");
  expect(app.texts()).toContain("Opened spec; changes 0");
});
test("FromControlled emits each requested state and reveals the full report", async () => {
  using app = await start();
  const row = "id:from >> role:button[Helper: First report]";
  expect(app.accessibility(row)?.expanded).toBe(false);
  await app.press(row);
  expect(app.accessibility(row)?.expanded).toBe(true);
  expect(app.texts()).toContain("First report\nSecond report");
  expect(app.texts()).toContain("Opened none; changes 1");
  await app.press(row);
  expect(app.accessibility(row)?.expanded).toBe(false);
  expect(app.texts()).toContain("Opened none; changes 2");
});

test("Command is a 28pt monospace line at the message end", async () => {
  using app = await start();
  const command = app.layout("id:command")!,
    message = app.layout("id:command-message")!;
  expect(command.height).toBe(28);
  expect(command.x + command.width).toBe(message.x + message.width);
  expect(app.spanStyle("id:command >> text:/compact").fontFamily?.toString()).toContain("mono");
  expect(app.count("id:command-message >> role:button")).toBe(0);
});
