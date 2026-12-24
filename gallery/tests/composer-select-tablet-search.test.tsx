// Touch-first search stays unfocused until the reader chooses it.
import { test, open, expect } from "nsh/test";
import { isHeadless } from "./target";
// Native targets reject `platform: "ios"` with fixed viewport size (nsh-testing 0.8.1).
const headlessTest = (await isHeadless()) ? test : test.skip;
headlessTest("TouchTablet keeps searchable choices in a full width sheet without editing first", async () => {
  const app = await open("./fixtures/composer-select-details.tsx", { platform: "ios", width: 820, height: 1180 });
  await app.press("id:mode");
  expect(app.shows("label:Search")).toBe(true);
  expect(app.layout("role:dialog[Mode]")!.width).toBe(820);
  expect(app.value("label:Search")).toBe("");
  // agentui: a key typed on the focused item goes on to the search.
  await app.keyboard.press("x");
  expect(app.value("label:Search")).toBe("x");
  await app.clear("label:Search");
  await app.press("role:option[Mode 2]");
  expect(app.shows("role:listbox[Mode]")).toBe(false);
});
