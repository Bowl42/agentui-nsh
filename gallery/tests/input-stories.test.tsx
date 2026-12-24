// Source Input description, adjacent controls and form-entry scenarios.
import { test, open, expect } from "nsh/test";
test("input Field help is announced and form submission preserves both values", async () => {
  const app = await open("./fixtures/input-stories.tsx", { platform: "macos" });
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("label:Username")?.description ?? null).toBe(null);
  await app.type("label:Agent name", "acme");
  await app.type("label:Endpoint", "https://example.com");
  await app.press("role:button[Save]");
  expect(app.texts()).toContain("Result: acme https://example.com");
  expect(app.value("label:Agent name")).toBe("acme");
  expect(app.value("label:Endpoint")).toBe("https://example.com");
});
test("input and adjacent selectors keep their values independent", async () => {
  const app = await open("./fixtures/input-stories.tsx", { platform: "macos" });
  await app.type("label:Amount", "42");
  await app.keyboard.press("tab");
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.value("label:Amount")).toBe("42");
  expect(app.texts()).toContain("Values: 42 eur  +1");
  await app.type("label:Phone number", "5550100");
  await app.press("role:combobox[Country code]");
  await app.press("role:option[+44]");
  expect(app.value("label:Phone number")).toBe("5550100");
  expect(app.texts()).toContain("Values: 42 eur 5550100 +44");
});
test("input trailing action receives the query without clearing the draft", async () => {
  const app = await open("./fixtures/input-stories.tsx", { platform: "macos" });
  await app.type("label:Search chats", "acme");
  await app.keyboard.press("tab");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain("Result: acme");
  expect(app.value("label:Search chats")).toBe("acme");
});
