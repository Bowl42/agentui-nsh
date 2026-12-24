// Project picker source plays exercise local filtering, disabled places and retained selection labels.
import { test, open, expect } from "nsh/test";
// On the Rust picker: "Add project" and "No project" are options of the list
// (agentui's Combobox items), named "… on <place>" by their labels; an option is named by its name
// then its path, without the TSX library's " · "; the tick's test id is `project-tick:<id>`.
import { isHeadless } from "./target";
const headless = await isHeadless();
async function page() {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press("id:page:project-picker");
  return app;
}
test("ProjectPicker Groups filters place names and disables unavailable destinations", async () => {
  const app = await page();
  await app.press("id:projects");
  expect(app.accessibility("role:option[Add project on linux-box]")?.disabled).toBe(true);
  await app.type("label:Search projects", "linux-box");
  expect(app.count("text:Local")).toBe(0);
  // The offline place's rows, all unavailable (agentui's filter keeps a place's rows by its name).
  for (const name of ["No project on linux-box", "app Offline", "Add project on linux-box"])
    expect(app.accessibility(`role:option[${name}]`)?.disabled).toBe(true);
  expect(app.count("text:linux-box · Offline")).toBe(1);
  expect(app.count("text:docs")).toBe(0);
  await app.keyboard.press("mod+a");
  await app.keyboard.press("backspace");
  await app.type("label:Search projects", "docs");
  expect(app.count("text:linux-box · Offline")).toBe(0);
  await app.press("text:docs");
  expect(app.accessibility("id:projects")?.name).toBe("Project: docs · Local");
  await app.press("id:projects");
  await app.press("role:option[No project on Local]");
  expect(app.accessibility("id:projects")?.name).toBe("Project: No project · Local");
  await app.press("id:projects");
  await app.press("role:option[Add project on Local]");
  expect(app.texts()).toContain("Add:local:");
});
test("ProjectPicker OneGroup opens a flat list and accepts immediate keyboard search", async () => {
  const app = await page();
  await app.press("id:one-project-group");
  expect(app.count("text:Local")).toBe(0);
  expect(app.count("role:option[No project]")).toBe(1);
  expect(app.count("role:button[Add project…]")).toBe(1);
  for (const key of "docs") await app.keyboard.press(key);
  expect(app.value("label:Search projects")).toBe("docs");
  await app.press("text:docs");
  expect(app.accessibility("id:one-project-group")?.name).toBe("Project: docs");
});
test("ProjectPicker Selected names a supplied project outside the result set", async () => {
  const app = await page();
  expect(app.accessibility("id:retained-project")?.name).toBe("Project: far-away");
});

test("ProjectPickerField keeps its label and 288 point field width after selection", async () => {
  const app = await page();
  expect(app.layout("id:project-field")!.width).toBe(288);
  expect(app.accessibility("id:project-field")?.name).toBe("Project");
  await app.press("id:project-field");
  await app.press("text:docs");
  expect(app.count("id:project-field >> text:docs >> nth=0")).toBe(1);
  expect(app.accessibility("id:project-field")?.name).toBe("Project");
  expect(app.count("role:listbox")).toBe(0);
});

test("ProjectPicker ChosenLook emphasizes the chosen name while both paths stay muted", async () => {
  const app = await page();
  await app.press("id:one-project-group");
  expect(app.accessibility("role:option[app ~/code/app]")?.checked).toBe("true");
  if (headless) {
    expect(app.spanStyle("role:option[app ~/code/app] >> text:app >> nth=0").fontWeight).toBeGreaterThan(
      app.spanStyle("role:option[docs ~/code/docs] >> text:docs >> nth=0").fontWeight,
    );
    expect(app.spanStyle("text:~/code/app").color).toBe(app.spanStyle("text:~/code/docs").color);
    expect(app.spanStyle("text:~/code/app").color).not.toBe(
      app.spanStyle("role:option[app ~/code/app] >> text:app >> nth=0").color,
    );
  }
  expect(app.layout("id:project-tick:app")).toBeTruthy();
  await app.keyboard.press("escape");
  expect(app.count("role:listbox")).toBe(0);
});
