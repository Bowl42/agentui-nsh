// Shell source scenarios; browser navigation is adapted to caller-owned native activation.
import { test, open, expect } from "nsh/test";
// On the Rust picker: "Add project" and "No project" are options of the list
// (agentui's Combobox items), named "… on <place>" by their labels; an option is named by its name
// then its path, without the TSX library's " · ".
async function page(id: string) {
  const app = await open("../App.tsx", { platform: "macos", width: 1100, height: 800 });
  await app.press(`id:page:${id}`);
  await app.wait(250);
  return app;
}
test("ProjectPicker Selected names a project outside results", async () => {
  const app = await page("project-picker");
  expect(app.accessibility("id:retained-project")?.name).toBe("Project: far-away");
});
test("ProjectPicker OneGroup omits place heading and returns its ID", async () => {
  const app = await page("project-picker");
  await app.press("id:one-project-group");
  await app.wait(200);
  expect(app.count("text:Local")).toBe(0);
  expect(app.count("role:option[No project]")).toBe(1);
  await app.press("text:docs");
  await app.wait(200);
  expect(app.accessibility("id:one-project-group")?.name).toBe("Project: docs");
});
test("ProjectPicker Groups chooses project and none with the place", async () => {
  const app = await page("project-picker");
  await app.press("id:projects");
  await app.wait(200);
  expect(app.count("text:linux-box · Offline")).toBe(1);
  await app.press("text:docs");
  await app.wait(200);
  expect(app.count("text:docs:local")).toBe(1);
  await app.press("id:projects");
  await app.wait(200);
  await app.press("role:option[No project on Local]");
  await app.wait(200);
  expect(app.count("text:none:local")).toBe(1);
  await app.press("id:projects");
  await app.wait(200);
  await app.press("role:option[Add project on Local]");
  expect(app.count("text:Add:local:")).toBe(1);
});
test("ProjectPicker Footer invokes the caller action", async () => {
  const app = await page("project-picker");
  await app.press("id:projects");
  await app.wait(200);
  await app.press("role:button[Browse folders…]");
  expect(app.count("text:Browse requested")).toBe(1);
});
test("Sidebar GroupMode folds groups and passes the add destination", async () => {
  const app = await page("agent-app-sidebar");
  expect(app.count("text:Nothing here yet")).toBe(1);
  expect(app.count("role:button[New conversation in docs]")).toBe(0);
  await app.press("role:button[linux-box]");
  expect(app.count("role:button[An unassigned example]")).toBe(0);
  await app.press("role:button[linux-box]");
  expect(app.count("role:button[An unassigned example]")).toBe(1);
  await app.press("role:button[Add project in linux-box]");
  expect(app.count("text:Add in remote")).toBe(1);
});
test("Sidebar ProjectMode switches back from place groups", async () => {
  const app = await page("agent-app-sidebar");
  await app.press("role:tab[Projects]");
  expect(app.count("role:button[linux-box]")).toBe(0);
  await app.press("role:tab[Locations]");
  expect(app.count("role:button[linux-box]")).toBe(1);
});
// On the Rust shell: agentui's names, "Hide the conversation under …" for one
// child, a row named by its text and its mark's name, a project's folding button by its name.
test("Sidebar tree descendants fold separately from parent navigation", async () => {
  const app = await page("agent-app-sidebar");
  await app.press("role:button[Hide the conversation under Review the example]");
  expect(app.count("role:button[Check the example Needs you]")).toBe(0);
  await app.press("role:button[Show the conversation under Review the example]");
  expect(app.count("role:button[Check the example Needs you]")).toBe(1);
  await app.press("role:button[Check the example Needs you]");
  expect(app.texts().some((t) => t.includes('"conversation":"check"'))).toBe(true);
});
test("Sidebar OpensWhereTheReaderArrives reopens a collapsed project", async () => {
  const app = await page("agent-app-sidebar");
  await app.press("role:button[app] >> nth=0");
  expect(app.count("role:button[Plan the example]")).toBe(0);
  await app.press("role:button[Go to child]");
  expect(app.count("role:button[Plan the example]")).toBe(1);
});
test("Rail Toggle changes pressed state without changing the area", async () => {
  const app = await page("agent-app-rail");
  await app.press("role:button[Dark theme]");
  expect(app.accessibility("role:button[Dark theme]")?.pressed).toBe("true");
  expect(app.accessibility("role:button[Chat]")?.selected).toBe(true);
  await app.press("role:button[Files]");
  expect(app.count("role:button[Documents]")).toBe(1);
});
test("AgentApp Titlebar invokes history and refuses disabled forward", async () => {
  const app = await page("agent-app");
  await app.press("role:button[Back]");
  expect(app.count("text:Back selected")).toBe(1);
  expect(app.accessibility("role:button[Forward]")?.disabled).toBe(true);
});
test("AgentApp Panel opens expands restores and closes", async () => {
  const app = await page("agent-app");
  await app.press("role:button[Preview]");
  await app.wait(600);
  expect(app.count("text:Example preview")).toBe(1);
  // agentui's panel names: Expand, Collapse (the demo puts AgentAppPanelExpand in the bar); under
  // the titlebar the bar's close button is the panel's trigger in its place, named by its title.
  await app.press("role:button[Expand]");
  await app.press("role:button[Collapse]");
  await app.press("role:button[Preview]");
  await app.wait(200);
  expect(app.count("text:Example preview")).toBe(0);
});
test("Conversation status exposes all four named marks", async () => {
  const app = await page("conversation-status");
  for (const name of ["Needs you", "Failed", "Running", "Unread"]) expect(app.count(`role:image[${name}]`)).toBe(1);
});
test("Project EmptyProjectAlone exposes one start action with its project", async () => {
  const app = await page("agent-app-project");
  expect(app.count("id:empty-project >> role:button[New conversation]")).toBe(1);
  expect(app.count("id:empty-project >> text:No conversations yet")).toBe(1);
  await app.press("id:empty-project >> role:button[New conversation]");
  expect(app.count("text:Started empty")).toBe(1);
});
test("Project UnavailableProject names the reason and offers no start", async () => {
  const app = await page("agent-app-project");
  expect(app.count("id:unavailable-project >> role:alert")).toBe(1);
  expect(app.count("id:unavailable-project >> text:Directory unavailable")).toBe(1);
  expect(app.count("id:unavailable-project >> role:button[New conversation]")).toBe(0);
});
test("Project ProjectRowActions separates pin from row activation", async () => {
  const app = await page("agent-app-project");
  await app.press("id:action-rows >> role:button[Example conversation]");
  expect(app.count("text:Selected example")).toBe(1);
  await app.press("role:button[Pin example]");
  expect(app.count("text:Pinned example")).toBe(1);
});
test("Project RowsWithoutLinks leaves passive rows without controls", async () => {
  const app = await page("agent-app-project");
  expect(app.count("id:passive-rows >> text:Read-only example")).toBe(1);
  expect(app.count("id:passive-rows >> role:button")).toBe(0);
  expect(app.count("id:passive-rows >> role:link")).toBe(0);
});

test("Sidebar search shortcut invokes the caller without focused navigation", async () => {
  const app = await page("agent-app-sidebar");
  await app.keyboard.press("mod+k");
  expect(app.count("text:Search requested")).toBe(1);
});
