// Paragraph decorations preserve Markdown source, line spacing and caret positions across modes.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-markdown.tsx", { platform: "macos", width: 760, height: 800 });
const style = (app: Awaited<ReturnType<typeof start>>, text: string) => {
  try {
    return app.spanStyle(`id:composer:editor >> text:${text}`);
  } catch (error) {
    if (String(error).includes("ERR_NSH_TEST_UNSUPPORTED")) return null;
    throw error;
  }
};
const type = async (app: Awaited<ReturnType<typeof start>>, text: string) => {
  for (const char of text)
    await app.keyboard.press(
      char === " "
        ? "space"
        : char === "#"
          ? "shift+3"
          : char === "@"
            ? "shift+2"
            : /[A-Z]/.test(char)
              ? "shift+" + char.toLowerCase()
              : char,
    );
};
test("Expanded rich source decorates headings markers and fenced code", async () => {
  const app = await start();
  await app.waitFor("label:Expand");
  const initialStyle = style(app, "Release notes");
  if (initialStyle) expect(initialStyle.fontWeight).toBe(400);
  await app.press("label:Expand");
  const heading = style(app, "Release notes");
  if (heading) {
    expect(heading.fontWeight).toBe(600);
    expect(style(app, "npm run build")?.fontFamily).toContain("monospace");
    expect(style(app, "npm run build")?.lineHeight).toBe(20);
    // agentui sets only the code lines in mono (`[data-md=code]`); the fence keeps the text's face.
    expect(style(app, "```sh")?.fontFamily).not.toBe(style(app, "npm run build")?.fontFamily);
  }
  const line = (text: string) => app.layout(`id:composer:editor >> text:${text}`)!;
  expect(line("A sample release.").y - line("## Release notes").y).toBe(36);
  expect(line("- Second item").y - line("- First item").y).toBe(24);
  // agentui's fence is a line of text (24 points); its code lines are 20 (`[data-md=code]:leading-5`).
  expect(line("npm run build").y - line("```sh").y).toBe(24);
  expect(line("npm run build").height).toBe(20);
  await app.keyboard.press("escape");
  await app.waitFor("label:Expand");
  const collapsedStyle = style(app, "Release notes");
  if (collapsedStyle) expect(collapsedStyle.fontWeight).toBe(400);
});
test("expanded typing updates decorations around mentions and Undo preserves the fence", async () => {
  const app = await start();
  await app.waitFor("label:Expand");
  await app.press("label:Expand");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.keyboard.press("shift+enter");
  await app.keyboard.press("shift+enter");
  await type(app, "## Next @app");
  await app.waitFor("role:listbox");
  await app.keyboard.press("enter");
  const nextStyle = style(app, "Next ");
  if (nextStyle) expect(nextStyle.fontWeight).toBe(600);
  await app.paste("id:composer:editor", { text: "\n- `a` item" });
  if (style(app, "`a`")) expect(style(app, "`a`")?.fontFamily).toContain("monospace");
  await app.keyboard.press("shift+enter");
  await type(app, "```");
  await app.keyboard.press("shift+enter");
  await type(app, "npm i");
  await app.keyboard.press("shift+enter");
  await type(app, "- `x` and y");
  if (style(app, "npm i")) expect(style(app, "npm i")?.fontFamily).toContain("monospace");
  for (let i = 0; i < "\nnpm i\n- `x` and y".length; i++) await app.keyboard.press("left");
  for (let i = 0; i < 3; i++) await app.keyboard.press("backspace");
  const plainCode = style(app, "npm i");
  if (plainCode) expect(plainCode.fontFamily ?? "").not.toContain("monospace");
  // agentui's history (Lexical's) keeps a run of deletions as one step: one Undo puts the fence back.
  await app.keyboard.press("mod+z");
  await app.waitUntil(() => app.texts().some((t) => t.startsWith("[") && t.includes("item\\n```\\nnpm i")));
  await app.keyboard.press("escape");
  await app.waitFor("label:Expand");
  const plainStyle = style(app, "Next ");
  if (plainStyle) expect(plainStyle.fontWeight).toBe(400);
  await app.press("label:Send");
  const sent = JSON.parse(
    app
      .texts()
      .find((t) => t.startsWith("Sent: ["))!
      .slice(6),
  );
  expect(sent.some((part: any) => part.type === "mention" && part.id === "app")).toBe(true);
  expect(sent.at(-1)).toBe(" \n- `a` item\n```\nnpm i\n- `x` and y");
});

test("expanded paragraph conversion preserves the caret when returning to plain source", async () => {
  const app = await start();
  await app.waitFor("label:Expand");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  for (let i = 0; i < 5; i++) await app.keyboard.press("left");
  await app.press("label:Expand");
  await app.keyboard.press("x");
  await app.waitUntil(() => app.texts().some((text) => text.startsWith("[") && text.includes("xDone.")));
  await app.keyboard.press("escape");
  await app.waitFor("label:Expand");
  await app.keyboard.press("y");
  await app.waitUntil(() => app.texts().some((text) => text.startsWith("[") && text.includes("xyDone.")));
});
