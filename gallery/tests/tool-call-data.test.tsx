// Verifies raw JSON switches without changing the copied source and recognizes MCP tool names.
import { test, open, expect } from "nsh/test";
import { mcpToolName } from "../../src/components/tool-call-data";
test("tool data switches fields and raw while copying original JSON", async () => {
  using app = await open("../App.tsx", { width: 1100, height: 1000 });
  await app.press("id:page:tool-call-data");
  expect(app.texts()).toContain("Empty");
  expect(app.texts()).toContain("null");
  await app.press("id:tool-input >> role:button[Copy]");
  const source = app.clipboard();
  expect(source).toContain('"timeout":120');
  await app.press("id:tool-input >> role:button[Raw JSON]");
  expect(app.texts()).toContain("Raw mode: true");
  await app.press("id:tool-input >> role:button[Raw JSON]");
  expect(app.texts()).toContain("Raw mode: false");
  expect(app.clipboard()).toBe(source);
});
test("MCP tool names retain server and nested tool suffix", () => {
  expect(mcpToolName("mcp__acme__read_file")).toEqual({ server: "acme", tool: "read_file" });
  expect(mcpToolName("mcp__example_server__send__now")).toEqual({ server: "example_server", tool: "send__now" });
  expect(mcpToolName("Shell")).toBe(undefined);
  expect(mcpToolName("mcp__acme")).toBe(undefined);
});

const stories = () => open("./fixtures/tool-data-stories.tsx", { platform: "macos", width: 520, height: 1100 });
test("Input preserves multiline fields nested JSON and raw switching", async () => {
  using app = await stories();
  const field = app.layout("id:data:value:message")!;
  const root = app.layout("id:data")!;
  // agentui `src/components/tool-call-data.tsx:113` (af666c4) uses `text-xs/5` (12/20):
  // two explicit lines are 40pt in proportional SF Pro on macOS (60pt when headless wraps line 1).
  expect(field.height).toBeGreaterThanOrEqual(40);
  expect(field.x + field.width).toBeLessThan(root.x + root.width + 1);
  expect(app.texts().join("\n")).toContain("Check the second line too.");
  expect(app.texts()).toContain("120");
  expect(app.texts()).toContain("true");
  expect(app.texts().join("\n")).toContain('"files"');
  await app.press("Raw JSON");
  expect(app.count("id:data:fields")).toBe(0);
  expect(app.texts().join("\n")).toContain('"timeout": 120');
  await app.press("Raw JSON");
  expect(app.count("id:data:fields")).toBe(1);
});
test("Output parses nested JSON text and names empty and null values", async () => {
  using app = await stories();
  await app.press("Output");
  expect(app.texts()).toContain("acme");
  expect(app.texts().join("\n")).toContain('"input": 1204');
  expect(app.texts()).toContain("Empty");
  expect(app.texts()).toContain("null");
});
test("Value renders an object supplied without serialization", async () => {
  using app = await stories();
  await app.press("Value");
  expect(app.count("id:data:fields")).toBe(1);
  expect(app.texts()).toContain("src/app.tsx");
  expect(app.texts()).toContain("12");
});
test("LongValue expands past three times its folded field height", async () => {
  using app = await stories();
  await app.press("LongValue");
  const closed = app.layout("id:data:value:prompt")!.height;
  await app.press("Show all");
  expect(app.layout("id:data:value:prompt")!.height).toBeGreaterThan(closed * 3);
});
test("Array renders formatted JSON without object fields or raw toggle", async () => {
  using app = await stories();
  await app.press("Array");
  expect(app.count("id:data:fields")).toBe(0);
  expect(app.count("role:button[Raw JSON]")).toBe(0);
  expect(app.texts().join("\n")).toContain('"id": 1');
});
