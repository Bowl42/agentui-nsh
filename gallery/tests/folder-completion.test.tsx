// Source path completion uses selected suffixes, Tab descent, per-level filtering and Escape rollback.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/folder-columns.tsx";
async function replace(app: Awaited<ReturnType<typeof open>>, value: string) {
  await app.type("id:folder-path", "");
  await app.keyboard.press("mod+a");
  await app.type("id:folder-path", value);
}
for (const platform of ["macos"] as const)
  test(`FolderPicker ${"TypePath"}: complete cycle accept and discard path suffixes`, async () => {
    using app = await open(fixture, { platform, width: 1100, height: 850 });
    await app.press("role:button[Finish loading]");
    await app.press("role:button[Choose folder]");
    await replace(app, "~/co");
    expect(app.value("id:folder-path")).toBe("~/code");
    expect(app.accessibility("role:option[code]")!.selected).toBe(true);
    await app.keyboard.press("tab");
    expect(app.value("id:folder-path")).toBe("~/code/");
    expect(app.count("role:listbox[code]")).toBe(1);
    await app.keyboard.press("a");
    expect(app.value("id:folder-path")).toBe("~/code/app");
    await replace(app, "~/code/s");
    expect(app.value("id:folder-path")).toBe("~/code/samples");
    expect(app.texts()).toContain("1 of 2 items");
    expect(app.count("role:option[app]")).toBe(0);
    await app.keyboard.press("backspace");
    expect(app.value("id:folder-path")).toBe("~/code/s");
    await app.keyboard.press("backspace");
    expect(app.count("role:option[app]")).toBe(1);
    await app.keyboard.press("s");
    await app.keyboard.press("tab");
    expect(app.value("id:folder-path")).toBe("~/code/samples/");
    await app.waitFor("role:option[examples]");
    // agentui completes a typed name by the folder's name (the typed text, then the rest of the
    // name): "~/D" is "~/Documents", though its id is "~/docs".
    await replace(app, "~/D");
    expect(app.value("id:folder-path")).toBe("~/Documents");
    await app.keyboard.press("down");
    expect(app.value("id:folder-path")).toBe("~/Downloads");
    await app.keyboard.press("up");
    expect(app.value("id:folder-path")).toBe("~/Documents");
    await app.wait(50);
    await app.keyboard.press("backspace");
    expect(app.value("id:folder-path")).toBe("~/D");
    await app.keyboard.press("o");
    expect(app.value("id:folder-path")).toBe("~/Documents");
    await app.keyboard.press("escape");
    expect(app.value("id:folder-path")).toBe("~/Do");
    // Back to the picked folder's path (`pathOf`, its id).
    await app.keyboard.press("escape");
    expect(app.value("id:folder-path")).toBe("~/docs");
    expect(app.count("role:dialog[Choose a folder]")).toBe(1);
    await replace(app, "~/code/zz");
    expect(app.texts()).toContain("No matches");
    expect(app.enabled("role:button[Choose]")).toBe(false);
  });
