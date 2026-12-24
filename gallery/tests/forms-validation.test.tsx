// Native accessibility snapshots expose selected, but not invalid. The shared object
// recomputes on validation changes. A trace confirms View receives invalid=true,
// but the current native Input host drops invalid on both input forms (parity records this).
import { test, open, expect } from "nsh/test";
test("accessibility object updates without losing input", async () => {
  const app = await open("./fixtures/forms-validation.tsx", { platform: "macos", width: 640, height: 480 });
  for (const id of ["input", "textarea"]) {
    await app.type(`id:${id}`, "acme");
    expect(app.accessibility(`id:${id}`)?.selected).toBe(false);
  }
  for (const selected of [true, false]) {
    await app.press("id:validate");
    for (const id of ["input", "textarea"]) {
      expect(app.accessibility(`id:${id}`)?.selected).toBe(selected);
      expect(app.value(`id:${id}`)).toBe("acme");
    }
  }
});

test.todo("native Input retains the invalid accessibility state");
