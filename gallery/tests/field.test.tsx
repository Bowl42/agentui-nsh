// Source WithError: the field names its input and associates the deduplicated error.
import { test, open, expect } from "nsh/test";
test("field label and error are associated without manual control labels", async () => {
  const app = await open("../App.tsx", { width: 1100, height: 800 });
  await app.press("id:page:field");
  const input = app.accessibility("label:Email");
  expect(input?.name).toBe("Email");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(input?.description ?? null).toBe(null);
  expect(app.count("text:Enter an email address.")).toBe(1);
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("label:Project name")?.description ?? null).toBe(null);
});

test("field associates selector and checkbox labels", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 1000 });
  await app.press("id:page:field");
  expect(app.accessibility("role:combobox[Model]")?.name).toBe("Model");
  await app.hover("id:field-select");
  expect(app.texts()).toContain("Choose a model");
  expect(app.accessibility("id:field-check")?.name).toBe("Web browser");
  await app.press("id:field-check");
  expect(app.accessibility("id:field-check")?.checked).toBe("true");
});
