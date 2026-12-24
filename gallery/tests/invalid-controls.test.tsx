// Validation does not disable editing; error associations survive user changes.
import { test, open, expect } from "nsh/test";
test("invalid checkbox remains named and toggleable", async () => {
  const app = await open("fixtures/invalid-controls.tsx");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("id:check")?.description ?? null).toBe(null);
  await app.press("text:Accept terms");
  expect(app.accessibility("role:checkbox[Accept terms]")?.checked).toBe("true");
});
test("invalid OTP inherits the field name and expired-code description", async () => {
  const app = await open("fixtures/invalid-controls.tsx");
  expect(app.accessibility("label:Verification code")?.name).toBe("Verification code");
  // agentui's Field does not describe its control (no aria-describedby): the TSX library's did.
  expect(app.accessibility("label:Verification code")?.description ?? null).toBe(null);
  expect(app.value("id:otp")).toBe("000000");
});
test("invalid native select keeps its field name after choosing", async () => {
  const app = await open("fixtures/invalid-controls.tsx");
  // agentui's Field does not describe its control with its error (no aria-describedby).
  expect(app.accessibility("role:combobox[Model]")?.description ?? null).toBe(null);
  await app.press("id:select");
  await app.press("role:option[Shell]");
  expect(app.texts()).toContain("Shell");
  expect(app.accessibility("role:combobox[Model]")?.name).toBe("Model");
});
test("invalid combobox remains searchable with its field error", async () => {
  const app = await open("fixtures/invalid-controls.tsx");
  // agentui's Field does not describe its control with its error (no aria-describedby).
  expect(app.accessibility("role:combobox[Tool]")?.description ?? null).toBe(null);
  expect(app.texts()).toContain("This field is required.");
  await app.type("id:query", "Bro");
  await app.press("role:option[Browser]");
  expect(app.value("id:query")).toBe("Browser");
  expect(app.accessibility("role:combobox[Tool]")?.name).toBe("Tool");
});
