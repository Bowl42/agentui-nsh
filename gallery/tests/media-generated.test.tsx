// Verifies source flow geometry and independent per-image clipboard feedback.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
test("Generated places cards side by side and copies only the completed source", async () => {
  const headless = await isHeadless();
  using app = await open("./fixtures/media-generated.tsx", {
    platform: "macos",
    width: 784,
    height: 800,
    modules: headless
      ? {
          nsh: {
            "Clipboard.writeImage": (src: string) => {
              if (!src.includes("acme-wide")) throw new Error("Unexpected image source");
            },
          },
        }
      : undefined,
  });
  const made = app.layout("id:generated:card:0")!,
    pending = app.layout("id:generated:card:1")!;
  const picture = app.layout("role:button[Acme landscape]")!;
  expect(made.width).toBe(368);
  expect(picture.width).toBe(342);
  expect(picture.height).toBe(228);
  expect(pending.x - made.x - made.width).toBe(16);
  expect(pending.y).toBe(made.y);
  expect(app.layout("role:group[Generating]")!.height).toBe(320);
  expect(app.texts()).toContain("3:2 · 2K");
  expect(app.texts()).toContain("Sample cost");
  // The app's Edit is its own 44-point button. agentui's Copy image and Open in new tab are
  // icon-xs (24 points); their larger place for a finger (`touchLarge`, 12pt slop -> 48pt target)
  // is on coarse pointers only.
  expect(app.layout("role:button[Edit]")!.height).toBeGreaterThanOrEqual(44);
  expect(app.layout("role:button[Edit]")!.width).toBeGreaterThanOrEqual(44);
  for (const selector of ["role:button[Copy image]", "role:link[Open in new tab]"]) {
    expect(app.layout(selector)!.height).toBe(24);
    expect(app.layout(selector)!.width).toBe(24);
  }
  await app.press("Edit");
  expect(app.texts()).toContain("Edits 1");
  await app.press("Copy image");
  await app.waitFor("role:button[Copied]");
  expect(app.count("id:generated:card:1 >> role:button")).toBe(0);
  expect(app.accessibility("role:group[Generating]")!.busy).toBe(true);
});

test("Generated phone: small image actions stay 24pt and accept taps in their 48pt touch target", async () => {
  const headless = await isHeadless();
  let phone;
  try {
    phone = await open("./fixtures/media-generated.tsx", {
      platform: "ios",
      width: 390,
      height: 800,
      modules: headless
        ? {
            nsh: {
              "Clipboard.writeImage": (src: string) => {
                if (!src.includes("acme-wide")) throw new Error("Unexpected image source");
              },
            },
          }
        : undefined,
    });
  } catch (error) {
    if (String(error).includes("`platform` is unsupported on --target")) return;
    throw error;
  }
  using app = phone;
  for (const selector of ["role:button[Copy image]", "role:link[Open in new tab]"]) {
    const box = app.layout(selector)!;
    expect(box.height).toBe(24);
    expect(box.width).toBe(24);
  }
  // agentui's touchLarge (-inset-3 = 12pt slop -> 48x48pt touch target).
  await app.press("role:button[Copy image]", { position: { x: 12, y: -10 } });
  await app.waitFor("role:button[Copied]");
  // Open in new tab accepts a tap in its extended hit area below its 24pt visual box.
  await app.press("role:link[Open in new tab]", { position: { x: 12, y: 34 } });
});
