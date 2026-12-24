// DragFiles subset: the parser preserves file identity and rejects unrelated/malformed payloads.
import { test, expect } from "nsh/test";
import { browserFileFrom, browserFileType } from "../../src/components/browser";
test("Browser DragFiles transport reader validates names paths and directory flags", () => {
  const values = new Map<string, string>(),
    data = { getData: (type: string) => values.get(type) ?? "" };
  values.set("text/plain", "src");
  expect(browserFileFrom(data)).toBe(undefined);
  values.set(browserFileType, JSON.stringify({ name: 1 }));
  expect(browserFileFrom(data)).toBe(undefined);
  values.set(browserFileType, JSON.stringify({ name: "src", path: "src", directory: true }));
  expect(browserFileFrom(data)).toEqual({ name: "src", path: "src", directory: true });
  values.set(browserFileType, JSON.stringify({ name: "package.json", path: "package.json", directory: false }));
  expect(browserFileFrom(data)).toEqual({ name: "package.json", path: "package.json", directory: false });
  values.set(browserFileType, "invalid");
  expect(browserFileFrom(data)).toBe(undefined);
});
