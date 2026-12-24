// Native picker stand-ins inspect request filters without opening a system dialog.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
const pickerTest = (await isHeadless()) ? test : test.skip;
pickerTest("default picker requests multiple files and validated extensions then hands bytes to the app", async () => {
  const app = await open("./fixtures/composer-system-picker.tsx", { platform: "macos", width: 720, height: 500 });
  app.onPick(() => [{ name: "spec.PDF", type: "application/pdf", data: new TextEncoder().encode("Sample document") }]);
  await app.press("label:Attach files");
  await app.waitFor("Bytes: Sample document");
  const pick = app.picks()[0]!;
  expect(pick.kind).toBe("files");
  expect(pick.multiple).toBe(true);
  expect(pick.filters?.[0]?.extensions).toContain("pdf");
  expect(pick.filters?.[0]?.extensions).toContain("png");
});
