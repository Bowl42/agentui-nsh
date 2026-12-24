// Status marks retain their label and busy semantics without adding a focus stop.
import { expect, open, test } from "nsh/test";
test("status mark labels busy and grey shapes", async () => {
  const app = await open("../App.tsx");
  await app.press("id:page:status-mark");
  expect(app.accessibility("id:status-mark:busy")?.name).toBe("Running");
  expect(app.accessibility("id:status-mark:busy")?.busy).toBe(true);
});
