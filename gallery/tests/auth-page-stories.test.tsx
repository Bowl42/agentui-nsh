// Source Wide and Narrow: measured pane geometry, aligned chrome and contained form.
import { open, test, expect } from "nsh/test";
test("Wide divides its measured width and keeps terms at the foot", async () => {
  const app = await open("./fixtures/auth-page-stories.tsx", { platform: "macos", width: 1280, height: 800 });
  await app.waitFor("Work together");
  const aside = app.layout("id:auth:aside")!,
    main = app.layout("id:auth:main")!;
  expect(aside.x).toBe(0);
  expect(aside.width).toBe(640);
  expect(main.x).toBe(640);
  expect(main.width).toBe(640);
  expect(app.layout("id:auth:form")!.width).toBe(384);
  const brand = app.layout("id:brand")!,
    link = app.layout("id:switch")!;
  expect(Math.abs(brand.y + brand.height / 2 - link.y - link.height / 2) < 1).toBe(true);
  const terms = app.layout("id:auth:terms")!;
  expect(Math.round(main.y + main.height - terms.y - terms.height)).toBe(32);
});
test("Narrow hides the aside and retains the brand and form", async () => {
  const app = await open("./fixtures/auth-page-stories.tsx", { platform: "macos", width: 390, height: 844 });
  expect(app.shows("Work together")).toBe(false);
  expect(app.shows("acme")).toBe(true);
  expect(app.shows("Sign up")).toBe(true);
  const form = app.layout("id:auth:form")!;
  expect(form.width <= 390 - 48).toBe(true);
  expect(app.layout("label:Email")!.height).toBe(32);
});
test("ErrorAfterSending retains fields and their height through validation and mode changes", async () => {
  const app = await open("./fixtures/auth-page-errors.tsx", { platform: "macos", width: 1280, height: 800 });
  await app.waitFor("Max");
  expect(app.layout("id:auth:aside")!.width).toBe(640);
  expect(app.layout("id:fields")!.height).toBeGreaterThan(100);
  await app.type("label:Email", "sam");
  await app.press("role:button[Sign in]");
  await app.waitFor("Enter an email address.");
  expect(app.value("label:Email")).toBe("sam");
  await app.press("Have an account? Sign in");
  await app.waitFor("role:header[Sign in]");
  await app.type("label:Email", "");
  await app.keyboard.press("mod+a");
  await app.type("label:Email", "sam@example.com");
  await app.type("id:password", "wrong");
  await app.press("role:button[Sign in]");
  await app.waitFor("Wrong password");
  expect(app.value("label:Email")).toBe("sam@example.com");
  expect(app.value("id:password")).toBe("wrong");
  expect(app.layout("id:password")!.height).toBe(32);
  expect(app.layout("id:fields")!.height).toBeGreaterThan(100);
});
