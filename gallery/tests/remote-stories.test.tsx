// Remote stories verify native frame geometry, handoff and selection clipboard callbacks.
import { test, open, expect, type App } from "nsh/test";
import { writeRemoteSelection } from "../../src/components/browser-remote";
async function remote() {
  const options = { width: 900, height: 700, platform: "macos" as const };
  try {
    return await open("./fixtures/remote-stories.tsx", {
      ...options,
      modules: { nsh: { "Image.prefetch": () => undefined } },
    });
  } catch (error) {
    if (!String(error).includes("unsupported") && !String(error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    return open("./fixtures/remote-stories.tsx", options);
  }
}
const events = (app: App) => JSON.parse(app.accessibility("id:input-events")!.name) as Array<Record<string, unknown>>;
test("BrowserRemote sends the first size immediately and coalesces subsequent changes", async () => {
  using app = await remote();
  const sizes = () => events(app).filter((event) => event.type === "resize");
  const initial = sizes();
  expect(initial.length).toBe(1);
  await app.wait(200);
  expect(sizes()).toEqual(initial);
  await app.press("role:button[Bounce resize]");
  await app.wait(200);
  expect(sizes()).toEqual(initial);
  await app.press("role:button[Resize]");
  await app.wait(200);
  expect(sizes().length).toBe(initial.length + 1);
  expect(sizes().at(-1)?.height).toBe(Number(initial.at(-1)?.height) - 40);
});
test("BrowserRemote Frames: decoded picture fills the viewport and resize reports native DPR", async () => {
  using app = await remote();
  await app.press("role:button[Picture]");
  await app.waitFor("id:remote-picture");
  const root = app.layout("id:browser-remote")!,
    picture = app.layout("id:remote-picture")!;
  expect(Math.abs(root.width - picture.width) < 1).toBe(true);
  const resize = events(app)
    .filter((e) => e.type === "resize")
    .at(-1)!;
  expect(resize.width).toBe(root.width);
  expect(resize.height).toBe(root.height);
  expect(app.texts()).toContain(`DPR ${resize.devicePixelRatio}`);
  expect(app.count("role:progressbar[Connecting]")).toBe(0);
});
test("BrowserRemote Canvas: caller surface scales and pointer coordinates use source viewport", async () => {
  using app = await remote();
  await app.press("role:button[Canvas]");
  const root = app.layout("id:browser-remote")!,
    canvas = app.layout("id:caller-canvas")!;
  expect(Math.abs(canvas.width - root.width) < 1).toBe(true);
  expect(Math.abs(canvas.height - (canvas.width * 480) / 800) < 1).toBe(true);
  await app.press("id:browser-remote");
  const down = events(app).find((e) => e.type === "pointer" && e.action === "down")!;
  expect(Math.abs(Number(down.x) - 400) < 1).toBe(true);
  expect(Math.abs(Number(down.y) - ((root.height / 2) * 800) / root.width) < 1).toBe(true);
});
test("BrowserRemote CanvasToPicture: decoded handoff never restores the connecting state", async () => {
  using app = await remote();
  await app.press("role:button[Canvas]");
  expect(app.count("id:caller-canvas")).toBe(1);
  await app.press("role:button[Picture]");
  for (let i = 0; i < 5; i++) {
    expect(app.count("role:progressbar[Connecting]")).toBe(0);
    expect(app.count("id:remote-frame")).toBe(1);
    await app.wait(50);
  }
  await app.waitFor("id:remote-picture");
  expect(app.count("id:caller-canvas")).toBe(0);
});
test("BrowserRemote PictureToCanvas: ready caller surface immediately replaces decoded picture", async () => {
  using app = await remote();
  await app.press("role:button[Picture]");
  await app.waitFor("id:remote-picture");
  await app.press("role:button[Canvas]");
  expect(app.count("id:remote-picture")).toBe(0);
  expect(app.count("id:caller-canvas")).toBe(1);
  expect(app.count("role:progressbar[Connecting]")).toBe(0);
});
test("BrowserRemote Cut: action reaches caller once and cut keys stay out of page inputs", async () => {
  using app = await remote();
  await app.press("role:button[Canvas]");
  await app.press("id:browser-remote");
  await app.keyboard.press("mod+x");
  await app.wait(100);
  expect(app.accessibility("id:copy-calls")!.name).toBe('["browser:cut"]');
  expect(app.clipboard()).toBe("Pro plan");
  expect(events(app).some((e) => e.type === "key" && e.key === "x")).toBe(false);
});
test("BrowserRemote CopyNothing: empty selection leaves the existing clipboard untouched", async () => {
  using app = await remote();
  await app.press("role:button[Canvas]");
  await app.press("role:button[Empty selection]");
  await app.press("id:browser-remote");
  await app.keyboard.press("mod+c");
  await app.wait(100);
  expect(app.accessibility("id:copy-calls")!.name).toBe('["browser:copy"]');
  expect(app.clipboard()).toBe("Existing selection");
});
test("BrowserRemote CopyFallback: refused rich writes fall back to plain text exactly once", async () => {
  for (const rejected of [false, true]) {
    const writes: string[] = [];
    await writeRemoteSelection(
      { text: Promise.resolve("Pro plan"), formats: Promise.resolve({ html: "<b>Pro</b> plan" }) },
      {
        write: async () => {
          if (rejected) throw new Error("Refused");
          return "failed";
        },
        writeText: async (text) => {
          writes.push(text);
          return "written";
        },
      },
    );
    expect(writes).toEqual(["Pro plan"]);
  }
});

test("BrowserRemote clipboard shortcuts yield to the caller shortcut policy", async () => {
  using app = await remote();
  await app.press("role:button[Canvas]");
  await app.press("role:button[Empty selection]");
  await app.press("role:button[Own shortcut]");
  await app.press("id:browser-remote");
  await app.keyboard.press("mod+x");
  expect(app.accessibility("id:copy-calls")!.name).toBe("[]");
  expect(app.clipboard()).toBe("Existing selection");
});

test("BrowserRemote pending surfaces retain the previous mounted surface until ready", async () => {
  using app = await remote();
  await app.press("role:button[Canvas]");
  await app.press("role:button[Pending canvas]");
  expect(app.count("id:caller-canvas")).toBe(1);
  expect(app.viewStyle("id:remote-surface-previous")!.effectiveOpacity).toBe(1);
  expect(app.viewStyle("id:remote-surface")!.effectiveOpacity).toBe(0);
  await app.press("role:button[Ready canvas]");
  expect(app.count("id:caller-canvas")).toBe(0);
  expect(app.viewStyle("id:remote-surface")!.effectiveOpacity).toBe(1);
});

test("BrowserRemote CopyFormats: text precedes HTML and stale formats never overwrite a later copy", async () => {
  const writes: unknown[] = [];
  const clipboard = {
    writeText: async (text: string) => {
      writes.push(text);
      return "written" as const;
    },
    write: async (item: { text: string; html?: string | null }) => {
      writes.push(item);
      return "written" as const;
    },
  };
  let resolve!: (value: { html: string }) => void;
  const old = writeRemoteSelection(
    {
      text: Promise.resolve("Old"),
      formats: new Promise((r) => {
        resolve = r;
      }),
    },
    clipboard,
  );
  await Promise.resolve();
  await Promise.resolve();
  await writeRemoteSelection(
    { text: Promise.resolve("New"), formats: Promise.resolve({ html: "<b>New</b>" }) },
    clipboard,
  );
  resolve({ html: "<b>Old</b>" });
  await old;
  expect(writes).toEqual(["Old", "New", { text: "New", html: "<b>New</b>" }]);
});

test("BrowserRemote CopyNothing: absent empty or rejected text never writes formats", async () => {
  const writes: unknown[] = [];
  const clipboard = {
    writeText: async (text: string) => {
      writes.push(text);
      return "written" as const;
    },
    write: async (item: unknown) => {
      writes.push(item);
      return "written" as const;
    },
  };
  for (const text of [undefined, "", "reject"]) {
    await writeRemoteSelection(
      {
        text: text === "reject" ? Promise.reject(new Error("Unavailable")) : Promise.resolve(text),
        formats: Promise.resolve({ html: "<b>Selection</b>" }),
      },
      clipboard,
    );
  }
  expect(writes).toEqual([]);
  await writeRemoteSelection(
    { text: Promise.resolve("Keep text"), formats: Promise.reject(new Error("Unavailable")) },
    clipboard,
  );
  expect(writes).toEqual(["Keep text"]);
});

test("BrowserRemote copy ordering serializes native writes already in flight", async () => {
  const writes: string[] = [];
  let finish!: () => void;
  const clipboard = {
    writeText: async (text: string) => {
      if (text === "Old")
        await new Promise<void>((resolve) => {
          finish = resolve;
        });
      writes.push(text);
      return "written" as const;
    },
    write: async () => "written" as const,
  };
  const old = writeRemoteSelection({ text: Promise.resolve("Old") }, clipboard);
  await Promise.resolve();
  await Promise.resolve();
  const next = writeRemoteSelection({ text: Promise.resolve("New") }, clipboard);
  finish();
  await Promise.all([old, next]);
  expect(writes).toEqual(["Old", "New"]);
});

test("BrowserRemote CopyFormats: browser page identity and copy cut requests cross both wrappers", async () => {
  using app = await open("./fixtures/remote-copy.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("id:browser-remote:browser");
  await app.keyboard.press("mod+c");
  await app.wait(50);
  expect(app.accessibility("id:copy-page")!.name).toBe("browser:copy");
  let headless = true;
  let item;
  try {
    item = app.clipboardItem();
  } catch (error) {
    if (!String(error).includes("the clipboard's item is only read in a headless test")) throw error;
    headless = false;
  }
  if (headless) expect(item?.html).toBe("<b>Pro</b> plan");
  expect(app.clipboard()).toBe("Pro plan");
  await app.keyboard.press("mod+x");
  await app.wait(50);
  expect(app.accessibility("id:copy-page")!.name).toBe("browser:cut");
  // Only the headless clipboard guarantees a null text result after SetClipboardImage.
  if (headless) await app.waitUntil(() => app.clipboard() === null);
});
test("Browser remote callbacks name the page they come from", async () => {
  using app = await open("./fixtures/remote-split.tsx", { platform: "macos", width: 900, height: 700 });
  await app.press("id:browser-remote:docs");
  await app.wait(50);
  expect(app.accessibility("id:remote-calls")!.name).toBe("docs:pointer");
  await app.press("role:tab[App]");
  await app.press("role:button[Take over]");
  await app.wait(50);
  expect(app.accessibility("id:remote-calls")!.name).toBe("docs:pointer,app:takeover");
});
test("Browser docked panes navigate their own tab", async () => {
  using app = await open("./fixtures/remote-split-navigation.tsx", { platform: "macos", width: 1000, height: 700 });
  expect(app.accessibility("id:tabs")!.name).toBe("left=docs.example.com,right=app.example.com/settings");
  await app.press("id:browser-pane:right >> role:button[Back]");
  expect(app.accessibility("id:tabs")!.name).toBe("left=docs.example.com,right=app.example.com");
  await app.press("id:browser-pane:left");
  await app.type("id:browser-pane:right >> id:browser-address", "status.example.com");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:tabs")!.name).toBe("left=docs.example.com,right=status.example.com");
});
test("Browser controlled docked panes navigate their own tab", async () => {
  using app = await open("./fixtures/remote-split-navigation-controlled.tsx", { platform: "macos", width: 1000, height: 700 });
  await app.press("id:browser-pane:right >> role:button[Back]");
  expect(app.accessibility("id:tabs")!.name).toBe("left=docs.example.com,right=app.example.com");
  await app.press("id:browser-pane:left");
  await app.type("id:browser-pane:right >> id:browser-address", "status.example.com");
  await app.keyboard.press("enter");
  expect(app.accessibility("id:tabs")!.name).toBe("left=docs.example.com,right=status.example.com");
});
test("Browser half-width panes keep a usable address beside icon tools", async () => {
  using app = await open("./fixtures/remote-split-navigation-controlled.tsx", { platform: "macos", width: 960, height: 700 });
  const address = app.layout("id:browser-pane:right >> id:browser-address")!;
  const reload = app.layout("id:browser-pane:right >> role:button[Reload]")!;
  expect(address.width).toBeGreaterThan(160);
  // Note: agentui places Back, Forward and Reload together in the left history island before the
  // address bar (the frozen TSX library previously placed Reload after the address bar).
  expect(reload.x + reload.width <= address.x).toBe(true);
  // agentui's BrowserWebTools omits "Point at an element" when `onPickElement` is not provided.
  expect(app.count("id:browser-pane:right >> role:button[Point at an element]")).toBe(0);
  for (const tool of ["Viewport", "Console", "More"])
    expect(app.layout(`id:browser-pane:right >> role:button[${tool}]`)!.width).toBe(28);
});
