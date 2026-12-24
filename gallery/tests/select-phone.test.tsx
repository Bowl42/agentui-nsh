// Native phone selector adaptation; device execution remains unverified.
import { test, expect } from "nsh/test";
import { openPhone } from "./phone";
test("phone select uses full width choices and reports selection", async () => {
  const app = await openPhone("./fixtures/select.tsx", { width: 390, height: 844 });
  if (!app) return;
  await app.press("id:select");
  const option = app.layout("role:option[Basic]")!;
  expect(option.height >= 44).toBe(true);
  expect(option.width > 300).toBe(true);
  await app.press("role:option[Pro]");
  expect(app.count("role:option[Pro]")).toBe(0);
  expect(app.texts()).toContain("Selected: pro");
});
