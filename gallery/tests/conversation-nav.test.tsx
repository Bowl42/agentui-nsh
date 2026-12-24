// Native navigation contracts: table formats, data search, modal reading and explicit state controls.
import { expect, open, test } from "nsh/test";

test("table Default and Formats copy and export", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:table-preview");
  await app.press("role:button[Copy as text] >> nth=0");
  expect(app.count("role:button[Copied]")).toBe(1);
  // agentui shows Download on every table (without onDownload it saves a file), the empty one's too.
  await app.press("role:button[Download] >> nth=0");
  await app.press("role:menuitem[CSV]");
  expect(app.texts().includes("table.csv")).toBe(true);
  await app.press("role:button[Download] >> nth=0");
  await app.press("role:menuitem[Markdown]");
  expect(app.texts().includes("table.md")).toBe(true);
});
test("table FullScreen closes and Empty stays visible", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:table-preview");
  await app.press("role:button[Full screen] >> nth=0");
  expect(app.count("role:dialog[Inventory]")).toBe(1);
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:dialog[Inventory]")).toBe(0);
  expect(app.texts().includes("No data")).toBe(true);
});
test("find Default wraps and streaming does not select a new message", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:conversation-find");
  await app.press("role:button[Find in conversation]");
  await app.type("id:conversation-find-input", "acme");
  // agentui's labels: "1 of 2", "Close find", "No results" (its ConversationFind's defaults).
  expect(app.texts().includes("1 of 3")).toBe(true);
  expect(app.texts().includes("message-0")).toBe(true);
  await app.press("role:button[Previous match]");
  expect(app.texts().includes("3 of 3")).toBe(true);
  await app.wait(150);
  const viewport = app.layout("id:find-viewport")!;
  const target = app.layout("id:find-row:message-20")!;
  expect(target).toBeTruthy();
  expect(Math.abs(target.y - viewport.y)).toBeLessThan(2);
  expect(app.texts().includes("message-20")).toBe(true);
  await app.press("id:stream-search");
  expect(app.texts().includes("3 of 4")).toBe(true);
  await app.press("id:prepend-search");
  expect(app.texts().includes("4 of 5")).toBe(true);
  expect(app.texts().includes("message-20")).toBe(true);
  await app.press("role:button[Next match]");
  expect(app.texts().includes("streamed")).toBe(true);
});
test("find Escape clears search and returns control", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:conversation-find");
  await app.press("role:button[Find in conversation]");
  await app.type("id:conversation-find-input", "missing");
  // agentui's labels: "1 of 2", "Close find", "No results" (its ConversationFind's defaults).
  expect(app.texts().includes("No results")).toBe(true);
  await app.keyboard.press("escape");
  expect(app.count("role:button[Find in conversation]")).toBe(1);
  expect(app.texts().includes("1")).toBe(true);
});
test("outline Beside jumps and Short hides navigation", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:message-outline");
  expect(app.count("id:outline-explicit >> role:button[Summary]")).toBe(1);
  expect(app.count("id:outline-short >> role:button[Summary]")).toBe(0);
  await app.press("id:outline-explicit >> role:button[Next section]");
  expect(app.texts().includes("details")).toBe(true);
  await app.press("role:button[Jump to end · 2 screens]");
  expect(app.texts().includes("end")).toBe(true);
});
test("outline Narrow opens and closes its native popup", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:message-outline");
  await app.press("role:button[On this answer: Summary 1 / 3]");
  await app.wait(200);
  await app.press("role:button[Next steps] >> nth=1");
  await app.wait(200);
  expect(app.texts().includes("next")).toBe(true);
});
test("reader Default searches its own text and Escape closes", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:message-reader");
  await app.press("role:button[Read answer]");
  await app.wait(200);
  expect(app.count("role:dialog[Answer]")).toBe(1);
  // agentui's desktop reader has its search field in the header from the start: no button opens it.
  await app.type("id:conversation-find-input", "acme");
  expect(app.texts().includes("1 of 2")).toBe(true);
  await app.press("role:button[Next match]");
  expect(app.texts().includes("2 of 2")).toBe(true);
  await app.keyboard.press("escape");
  await app.keyboard.press("escape");
  await app.wait(200);
  expect(app.count("role:dialog[Answer]")).toBe(0);
});
test("details Pinned Facts and disabled controls", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:conversation-details");
  expect(app.count("role:button[Name, acme]")).toBe(0);
  await app.press("role:button[Files]");
  expect(app.texts().includes("1")).toBe(true);
  let blocked = false;
  try {
    await app.press("role:button[Unavailable]");
  } catch {
    blocked = true;
  }
  expect(blocked).toBe(true);
  expect(app.texts().includes("99")).toBe(false);
});
test("minimap Keyboard focuses without selecting then Enter jumps", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:conversation-minimap");
  await app.press("role:button[First question]");
  await app.keyboard.press("down");
  expect(app.texts().includes("one")).toBe(true);
  await app.keyboard.press("enter");
  expect(app.texts().includes("one:0")).toBe(true);
  expect(app.accessibility("role:button[Summary]")?.selected).toBe(true);
  await app.keyboard.press("down");
  await app.keyboard.press("down");
  await app.keyboard.press("enter");
  expect(app.texts().includes("two")).toBe(true);
  await app.press("role:button[Details]");
  expect(app.texts().includes("one:1")).toBe(true);
});
test("media Many opens filtered images and wraps", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:media-gallery");
  await app.press("role:button[First sample]");
  await app.wait(200);
  expect(app.texts().includes("1 of 3")).toBe(true);
  await app.press("role:button[Previous image]");
  expect(app.texts().includes("3 of 3")).toBe(true);
  await app.press("role:button[Next image]");
  expect(app.texts().includes("1 of 3")).toBe(true);
  await app.keyboard.press("escape");
});
test("media DeferredLoad requests once and transcript toggles", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:media-gallery");
  await app.press("role:button[Load image]");
  expect(app.count("role:button[Deferred sample]")).toBe(1);
  expect(app.count("role:button[Load image]")).toBe(0);
  await app.press("role:button[Transcript]");
  expect(app.texts().includes("An invented transcript.")).toBe(true);
  await app.press("role:button[Transcript]");
  expect(app.texts().includes("An invented transcript.")).toBe(false);
});

test("Markdown table copies Markdown and HTML together", async () => {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 900 });
  await app.press("id:page:table-preview");
  await app.press("id:markdown-table >> role:button[Copy table]");
  expect(app.count("id:markdown-table >> role:button[Copied]")).toBe(1);
  let item;
  try {
    item = app.clipboardItem();
  } catch (error) {
    if (!String(error).includes("only read in a headless test")) throw error;
    return;
  }
  expect(item?.text).toBe("| Name | Count |\n| --- | --- |\n| acme | 12 |\n| sam | 4 |");
  expect(item?.html).toBe(
    "<table><thead><tr><th>Name</th><th>Count</th></tr></thead><tbody><tr><td>acme</td><td>12</td></tr><tr><td>sam</td><td>4</td></tr></tbody></table>",
  );
});
