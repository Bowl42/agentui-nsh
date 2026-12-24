// Taps, drags and selection with the software keyboard up, on a phone:
//   nsh test tests/keyboard-matrix.test.tsx --target ios --device <udid>
//   nsh test tests/keyboard-matrix.test.tsx --target android --device <serial>
// Without a phone every test is skipped, which is not a pass. Each item runs
// three times in a new app, whatever became of the others; its first failure
// ends that item and leaves out/keyboard-*.png.
import { type App, expect, open, test } from "nsh/test";

type Phone = "ios" | "android";

/** Opens the scene; null where this target cannot, as `platform` or `modules` is not its own. */
async function tryOpen(options: Parameters<typeof open>[1]): Promise<App | null> {
  try {
    return await open("../KeyboardMatrix.tsx", options);
  } catch (error) {
    if (!String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    return null;
  }
}

/** The phone the tests run on. `modules` stand-ins work headless only, and a desktop is neither phone. */
async function target(): Promise<Phone | null> {
  using headless = await tryOpen({ platform: "ios", modules: { nsh: {} } });
  if (headless) return null;
  for (const platform of ["ios", "android"] as const) {
    using app = await tryOpen({ platform });
    if (app) return platform;
  }
  return null;
}

const phone = await target();
const phoneTest = phone ? test : test.skip;
const ROUNDS = 3;

function item(name: string, run: (app: App, round: number) => Promise<void>, scene = "../KeyboardMatrix.tsx") {
  phoneTest(
    name,
    async () => {
      for (let round = 1; round <= ROUNDS; round++) {
        using app = await open(scene, { platform: phone! });
        try {
          await run(app, round);
          console.log(`PASS ${phone} ${name} ${round}/${ROUNDS}`);
        } catch (error) {
          console.log(`FAIL ${phone} ${name} ${round}/${ROUNDS}: ${error}`);
          const file = `out/keyboard-${phone}-${name.replace(/\W+/g, "-")}-${round}.png`;
          await app.screenshot(file).catch((e) => console.log(`no screenshot: ${e}`));
          // The app's own picture has no keyboard: time for one of the device's screen.
          await app.wait(4000);
          throw error;
        }
      }
    },
    240000,
  );
}

/** Types into `field`, which takes the focus, until the keyboard is up. */
async function raise(app: App, field = "id:field") {
  await app.type(field, "a");
  await app.waitFor("text:keyboard up");
  await app.wait(500);
  up(app);
}

const up = (app: App) => expect(app.shows("text:keyboard up")).toBe(true);

/** After a tap: `name` heard exactly one press, and none late. */
async function once(app: App, name: string) {
  await app.waitFor(`text:${name}: 1`);
  await app.wait(500);
  expect(app.shows(`text:${name}: 1`)).toBe(true);
}

item("a button acts on the first tap", async (app) => {
  await raise(app);
  await app.press("id:body");
  await once(app, "body");
  up(app);
});

item("the composer sends on the first tap", async (app) => {
  await raise(app, "id:composer:editor");
  await app.press("id:composer:submit");
  await once(app, "send");
});

// Whose choice decides differs: iOS asks the innermost scroll view, Android
// the outermost that is not `always`.
const nesting: { name: string; ios: boolean; android: boolean }[] = [
  { name: "library-in-library", ios: true, android: true },
  { name: "library-in-handled", ios: true, android: true },
  { name: "library-in-never", ios: true, android: false },
  { name: "never-in-library", ios: false, android: true },
  { name: "never-in-always", ios: false, android: false },
];
for (const { name, ...acts } of nesting) {
  item(
    `nested: ${name}`,
    async (app) => {
      await raise(app);
      await app.press(`id:${name}`);
      if (acts[phone!]) {
        await once(app, "presses");
        up(app);
      } else {
        await app.waitFor("text:keyboard down");
        await app.wait(500);
        expect(app.shows("text:presses: 0")).toBe(true);
      }
    },
    "../KeyboardNesting.tsx",
  );
}

item("a menu opens and its item is chosen on the first tap", async (app, round) => {
  await raise(app);
  await app.press("id:menu-trigger");
  await app.waitFor("id:menu-item");
  await app.wait(500);
  // The menu holds no field, so whether the keyboard stays under it is the
  // platform's: reported, not required.
  console.log(`menu open: ${app.texts().find((t) => t.startsWith("keyboard "))}`);
  if (round === 1) await app.screenshot(`out/keyboard-${phone}-menu-open.png`);
  await app.press("id:menu-item");
  await app.waitFor("id:menu-item", { state: "gone" });
  await once(app, "menu");
});

for (const name of ["popover", "dialog"]) {
  item(`a button in a ${name} acts on the first tap`, async (app, round) => {
    await raise(app);
    await app.press(`id:${name}-trigger`);
    await app.waitFor(`id:${name}-field`);
    await app.wait(500);
    await raise(app, `id:${name}-field`);
    if (round === 1) await app.screenshot(`out/keyboard-${phone}-${name}-open.png`);
    await app.press(`id:${name}-button`);
    await once(app, name);
    up(app);
  });
}

item("a link opens on the first tap", async (app) => {
  await raise(app);
  // A link in a text is a span of it, with no role of its own.
  await app.press("text:setup guide");
  await once(app, "link");
  up(app);
});

item("a long press selects text", async (app) => {
  await raise(app);
  expect(app.shows("text:selected: nothing")).toBe(true);
  await app.longPress("id:paragraph");
  await app.waitFor("text:selected: nothing", { state: "gone" });
  console.log(`selected with: ${app.texts().find((t) => t.startsWith("keyboard "))}`);
});

item("a tap on empty space puts the keyboard away", async (app) => {
  await raise(app);
  // A real touch that stays where it lands (`press` needs a pressable view).
  await app.drag("id:blank", { x: 0, y: 0 });
  await app.waitFor("text:keyboard down");
  expect(app.shows("text:body: 0")).toBe(true);
});

item("a drag that starts on a button scrolls and presses nothing", async (app) => {
  const offset = () => Number(app.texts().find((t) => t.startsWith("offset: "))!.slice("offset: ".length));
  await raise(app);
  const before = offset();
  await app.drag("id:row-1", { x: 0, y: -80 });
  await app.waitUntil(() => offset() > before + 20);
  await app.wait(1000);
  expect(app.shows("text:row: 0")).toBe(true);
  up(app);
  await app.press("id:row-6");
  await once(app, "row");
  up(app);
});

item("a tap in a multi-line field moves the caret and keeps the keyboard", async (app) => {
  await raise(app, "id:notes");
  await app.type("id:notes", "\nbravo\ncharlie\ndelta\necho");
  const typed = app.value("id:notes")!;
  up(app);
  await app.drag("id:notes", { x: 0, y: 0 });
  await app.wait(500);
  up(app);
  // The field has the focus, so this goes in at the caret, no longer at the end.
  await app.type("id:notes", "X");
  const value = app.value("id:notes")!;
  expect(value.replace("X", "")).toBe(typed);
  expect(value.endsWith("X")).toBe(false);
});
