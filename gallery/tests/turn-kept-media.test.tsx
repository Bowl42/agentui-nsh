// Source media retention plays assert actual gallery geometry and exactly-once native output.
import { isHeadless } from "./target";
import { test, open, expect } from "nsh/test";
const start = () => open("fixtures/turn-kept-media.tsx", { platform: "macos", width: 784, height: 1200 });
test("MediaKeptShapes keeps single cards at their own widths and collections on a full row", async () => {
  const headless = await isHeadless();
  using app = await start();
  expect(app.accessibility("id:turn:work")?.expanded).toBe(false);
  const row = app.layout("id:turn")!;
  for (const id of ["desktop", "phone", "phone-two"]) {
    const slot = app.layout(`id:${id}:part`)!,
      card = app.layout(`id:gallery-${id}:card:0`)!;
    expect(Math.abs(slot.width - card.width)).toBeLessThan(1);
  }
  expect(app.layout("id:desktop:part")!.width).toBe((row.width - 16) / 2);
  expect(app.layout("id:phone:part")!.width).toBeLessThan((row.width - 16) / 2);
  expect(app.layout("id:pair:part")!.width).toBe(row.width);
  for (const name of ["Desktop", "Phone", "Phone signed in", "Before", "After"])
    expect(app.count(`role:button[${name}]`)).toBe(1);
  if (!headless) {
    for (const scheme of ["light", "dark"] as const) {
      await app.setColorScheme(scheme);
      await app.screenshot(`out/turn-media-shapes-${scheme}.png`);
    }
  }
});
test("MediaSideBySide keeps two portrait cards adjacent without squaring their pictures", async () => {
  using app = await start();
  await app.press("side-by-side");
  const a = app.layout("role:button[Empty list]")!,
    b = app.layout("role:button[Orders]")!;
  expect(Math.abs(a.y - b.y)).toBeLessThan(1);
  expect(b.x).toBeGreaterThan(a.x + a.width);
  for (const box of [a, b]) expect(Math.abs(box.width / box.height - 1080 / 2400)).toBeLessThan(0.02);
});
test("Media keeps answer image and video visible while tool media occurs once through both folds", async () => {
  using app = await start();
  await app.press("media");
  const once = () => {
    expect(app.count("role:button[Pricing page]")).toBe(1);
    expect(app.shows("role:button[Build times]")).toBe(true);
    expect(app.shows("label:deploy.mp4")).toBe(true);
  };
  once();
  await app.press("id:turn:work");
  once();
  await app.press("id:open:run");
  once();
  expect(app.count("id:screenshots >> role:button")).toBe(0);
  expect(app.layout("id:open:title")!.x).toBe(app.layout("id:screenshots:title")!.x);
});
test("KeptWhenFolded preserves decision before media once across both fold levels", async () => {
  using app = await start();
  await app.press("kept");
  const once = () => {
    expect(app.count("text:Answered: Which branch? · main")).toBe(1);
    expect(app.count("role:button[Pricing page]")).toBe(1);
    expect(app.layout("text:Answered: Which branch? · main")!.y).toBeLessThan(
      app.layout("role:button[Pricing page]")!.y,
    );
  };
  once();
  await app.press("id:turn:work");
  once();
  await app.press("id:lint:run");
  once();
  expect(app.layout("id:lint")!.y).toBeLessThan(app.layout("text:Answered: Which branch? · main")!.y);
  await app.press("id:lint:run");
  once();
  await app.press("id:turn:work");
  once();
});
test("KeptUnderWay retains an unfinished nested agent once after its outer turn ends", async () => {
  using app = await start();
  await app.press("under-way");
  expect(app.accessibility("id:turn:work")?.expanded).toBe(false);
  expect(app.count("text:Exploring the CI config")).toBe(1);
  await app.press("id:turn:work");
  expect(app.count("text:Exploring the CI config")).toBe(1);
  expect(app.shows("text:Reading config.json")).toBe(true);
});

test("KeptWhileRunning retains the earlier decision once beside a collapsed run and names the live command", async () => {
  using app = await start();
  await app.press("running");
  expect(app.accessibility("id:turn:work")?.expanded).toBe(true);
  expect(app.accessibility("id:earlier-read:run")?.expanded).toBe(false);
  expect(app.shows("text:Explored 1 file, ran a command")).toBe(true);
  expect(app.count("text:Answered: Which branch? · main")).toBe(1);
  expect(app.shows("text:Answered: Which branch? · main")).toBe(true);
  expect(app.layout("id:earlier-read:run")!.y).toBeLessThan(app.layout("text:Answered: Which branch? · main")!.y);
  expect(app.layout("text:Answered: Which branch? · main")!.y).toBeLessThan(
    app.layout("text:Checking the build next.")!.y,
  );
  expect(app.shows("text:Running acme build")).toBe(true);
  expect(app.accessibility("id:live-read:run")?.expanded).toBe(false);
});
