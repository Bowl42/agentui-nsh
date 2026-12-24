// Exercises native scroller content controls and retained agentui copy, fold and streaming behavior.
import { expect, open, test } from "nsh/test";

test("copy feedback belongs to the copied value", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:copy-button");
  await app.press("id:copy-value");
  expect(app.accessibility("id:copy-value")?.name).toBe("Copied");
  await app.press("id:change-value");
  expect(app.accessibility("id:copy-value")?.name).toBe("Copy");
});

test("code folds and source is retained", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:code-block");
  await app.press("Show all");
  expect(app.texts().filter((t) => t === "Show less").length).toBe(2);
});

test("markdown supports incomplete fenced code and streaming updates", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 1000 });
  await app.press("id:page:markdown");
  expect(app.texts().some((t) => t.includes('const sample = "acme"'))).toBe(true);
  await app.press("Stream a line");
  expect(app.texts().some((t) => t.includes('console.log("sample")'))).toBe(true);
});

test("all text pages render without runtime errors", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  for (const id of [
    "clamp",
    "long-text",
    "search-highlight",
    "floating-button",
    "message-scroller-load-earlier",
    "use-follow-end",
    "use-highlighted-code",
    "message-scroller",
  ]) {
    await app.press(`id:page:${id}`);
    expect(app.texts().length).toBeGreaterThan(5);
  }
});

test("load earlier stays hidden while away from the start", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:message-scroller-load-earlier");
  expect(app.viewStyle("id:hidden-history")!.opacity).toBe(0);
  let blocked = false;
  try {
    await app.press("id:hidden-history");
  } catch {
    blocked = true;
  }
  expect(blocked).toBe(true);
});

test("long unbroken runs reveal the rest on request", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:long-text");
  expect(app.texts().some((text) => text === "sample".repeat(200))).toBe(false);
  await app.press("Show 688 more characters");
  expect(app.texts().some((text) => text === "sample".repeat(200))).toBe(true);
  await app.press("Stream more");
  expect(app.texts().some((text) => text === "sample".repeat(300))).toBe(true);
});

test("clamp only offers expansion for content that exceeds its lines", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:clamp");
  expect(app.texts().filter((text) => text === "Show all").length).toBe(2);
  await app.press("Toggle controlled text");
  expect(app.texts().filter((text) => text === "Show all").length).toBe(1);
  expect(app.texts().includes("Show less")).toBe(true);
});

test("copy table supplies plain text and HTML in one item", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:copy-button");
  await app.press("id:copy-table");
  expect(app.texts().includes("Table copied")).toBe(true);
  // Native tests can verify success feedback; clipboardItem inspection is headless-only.
  let item;
  try {
    item = app.clipboardItem();
  } catch (error) {
    if (!String(error).includes("the clipboard\'s item is only read in a headless test")) throw error;
    return;
  }
  expect(item?.text).toBe("| Name |\n| --- |\n| acme |");
  expect(item?.html).toBe("<table><tr><th>Name</th></tr><tr><td>acme</td></tr></table>");
});
