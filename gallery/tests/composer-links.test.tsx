// Native paste transactions preserve the draft and leave metadata resolution to the caller.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-links.tsx", { platform: "macos", width: 680, height: 480 });
const url = "https://example.com/guide";
// Native JSON serialization can reorder object keys; wait for the value rather than its encoding.
const hasValue = (app: Awaited<ReturnType<typeof start>>, value: unknown) =>
  app.texts().some((text) => {
    if (!text.startsWith("[")) return false;
    try {
      expect(JSON.parse(text)).toEqual(value);
      return true;
    } catch {
      return false;
    }
  });
const typeAtCaret = async (app: Awaited<ReturnType<typeof start>>, text: string) => {
  for (const char of text) await app.keyboard.press(char === " " ? "space" : char);
};
test("PasteLink resolves metadata and switches plain link and preview before sending", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Read ");
  await app.paste("id:composer:editor", { text: url });
  await app.waitFor("role:group[Paste as]");
  await app.waitFor("role:progressbar[Resolving link]");
  // agentui's options are toggles (`aria-pressed`): a toggle's pressed state (crate::press).
  await app.waitUntil(() => app.accessibility("role:button[Link]")?.pressed === "true");
  expect(app.accessibility("role:button[Link]")?.pressed).toBe("true");
  // agentui's flow: the choices are made while the bar shows, and the app's answer comes after
  // (a press elsewhere, the fixture's Resolve, puts agentui's bar away).
  await app.press("Plain text");
  await app.waitUntil(() => hasValue(app, ["Read " + url]));
  expect(app.texts().join(" ")).toContain(url);
  await app.press("Link");
  await app.press("Preview");
  expect(app.accessibility("role:button[Preview]")?.pressed).toBe("true");
  await app.press("Resolve");
  await app.waitFor("role:progressbar[Resolving link]", { state: "gone" });
  await app.waitFor("example.com");
  await app.waitUntil(() => app.texts().some((text) => text.includes("Build guide")));
  await app.waitUntil(() => hasValue(app, ["Read ", { type: "link", url, title: "Build guide", preview: true }]));
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:group[Paste as]"));
  // The fixture's button took the press: writing goes on in the text, as a user clicks back in.
  await app.type("id:composer:editor", " now");
  await app.keyboard.press("enter");
  await app.waitUntil(() => hasValue(app, []));
  await app.waitUntil(() =>
    hasValue(app, ["Read ", { type: "link", url, title: "Build guide", preview: true }, " now"]),
  );
  expect(
    JSON.parse(
      app
        .texts()
        .filter((text) => text.startsWith("["))
        .at(-1)!,
    ),
  ).toEqual(["Read ", { type: "link", url, title: "Build guide", preview: true }, " now"]);
});
test("PasteLinkFails restores the address and does not resolve mixed prose", async () => {
  const app = await start();
  await app.paste("id:composer:editor", { text: url });
  await app.waitFor("role:group[Paste as]");
  await app.press("Reject");
  await app.waitUntil(() => !app.shows("role:group[Paste as]"));
  // The fixture's button took the press (agentui's bar went with it): back in the text.
  await app.type("id:composer:editor", " ok");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain(JSON.stringify([url + " ok"]));
  // agentui asks once per address (a failed one stays its address): another address.
  const other = "https://example.com/notes";
  await app.paste("id:composer:editor", { text: other });
  await app.waitFor("role:group[Paste as]");
  await app.press("Resolve");
  await app.waitUntil(() => app.texts().some((text) => text.includes("Build guide")));
  await app.type("id:composer:editor", " ok");
  await app.waitUntil(() => !app.shows("role:group[Paste as]"));
  await app.paste("id:composer:editor", { text: " see https://example.com" });
  expect(app.shows("Resolutions: 2")).toBe(true);
  await app.keyboard.press("enter");
  expect(
    JSON.parse(
      app
        .texts()
        .filter((text) => text.startsWith("["))
        .at(-1)!,
    ),
  ).toEqual([{ type: "link", url: other, title: "Build guide" }, " ok see https://example.com"]);
});
test("PasteAsBar floats above the editor and Escape returns to the draft", async () => {
  const app = await start();
  await app.paste("id:composer:editor", { text: url });
  await app.waitFor("role:group[Paste as]");
  const bar = app.layout("role:group[Paste as]")!,
    editor = app.layout("id:composer:editor")!;
  // agentui's bar stands over the composer's top edge, 4 points into it (`bottom-full -mb-1`).
  expect(bar.y + bar.height).toBeLessThanOrEqual(editor.y + 4);
  await app.keyboard.press("escape");
  await app.waitUntil(() => !app.shows("role:group[Paste as]"));
});
test("typing dismisses paste choices while the retained link still resolves", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Read ");
  await app.paste("id:composer:editor", { text: url });
  await app.waitFor("role:group[Paste as]");
  await typeAtCaret(app, " and apply it");
  await app.waitUntil(() => !app.shows("role:group[Paste as]"));
  await app.press("Resolve");
  await app.waitUntil(() => app.texts().some((text) => text.includes("Build guide")));
  await app.press("label:Send");
  expect(
    JSON.parse(
      app
        .texts()
        .filter((text) => text.startsWith("["))
        .at(-1)!,
    ),
  ).toEqual(["Read ", { type: "link", url, title: "Build guide" }, " and apply it"]);
});
test("FencePaste keeps URLs long code and mention triggers as text", async () => {
  const app = await start();
  await app.press("Code paste policy");
  await app.type("id:composer:editor", "```");
  await app.keyboard.press("enter");
  await app.paste("id:composer:editor", { text: url });
  await app.keyboard.press("enter");
  await app.paste("id:composer:editor", { text: "a long line of plain code text" });
  await app.keyboard.press("enter");
  await app.paste("id:composer:editor", { text: "@app" });
  expect(app.shows("Resolutions: 0")).toBe(true);
  expect(app.shows("Files: 0")).toBe(true);
  await app.keyboard.press("enter");
  await app.type("id:composer:editor", "```");
  await app.keyboard.press("enter");
  await app.type("id:composer:editor", "done");
  await app.keyboard.press("enter");
  expect(app.texts()).toContain(JSON.stringify(["```\n" + url + "\na long line of plain code text\n@app\n```\ndone"]));
  await app.paste("id:composer:editor", { text: url });
  await app.waitFor("role:group[Paste as]");
  expect(app.shows("Resolutions: 1")).toBe(true);
});

test("PasteLinkResolving retains an inline spinner while surrounding text grows", async () => {
  const app = await start();
  await app.type("id:composer:editor", "Read ");
  await app.paste("id:composer:editor", { text: url });
  await app.waitFor("role:progressbar[Resolving link]");
  await typeAtCaret(app, " and apply it to our config");
  await app.waitFor("role:group[Paste as]", { state: "gone" });
  expect(app.shows("role:progressbar[Resolving link]")).toBe(true);
  expect(JSON.parse(app.texts().find((text) => text.startsWith("["))!)).toEqual([
    "Read ",
    { type: "link", url, title: "example.com/guide", state: "resolving" },
    " and apply it to our config",
  ]);
});
