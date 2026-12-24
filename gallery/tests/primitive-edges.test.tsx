import { expect, open, test } from "nsh/test";

const controls = () => open("fixtures/primitive-edges.tsx", { platform: "macos" });

test("Button reduces the inset beside an inline start icon", async () => {
  using app = await controls();
  expect(app.layout("id:plain")!.width - app.layout("id:marked")!.width).toBe(4);
});

test("Toggle reduces the inset beside an inline end icon", async () => {
  using app = await controls();
  expect(app.layout("id:normal")!.width - app.layout("id:end")!.width).toBe(4);
});

test("Card places the cover flush and leaves compact spacing above the header border", async () => {
  using app = await controls();
  expect(app.layout("id:cover")!.y).toBe(app.layout("id:card")!.y);
  const header = app.layout("id:header")!, action = app.layout("id:action")!, title = app.layout("id:title")!;
  expect(action.x + action.width).toBe(header.x + header.width - 12);
  expect(header.y + header.height - title.y - title.height).toBeGreaterThanOrEqual(13);
});

test("Accordion separates successive paragraphs by four spacing units", async () => {
  using app = await controls();
  const first = app.layout("text:Notes")!;
  const second = app.layout("text:Details")!;
  expect(second.y - first.y - first.height).toBe(16);
});

test("Accordion underlines links without waiting for hover", async () => {
  using app = await controls();
  expect(app.spanStyle("text:Read more").underline).toBe(true);
});

test("CardHeader keeps the action at the end and pads the description above the border", async () => {
  using app = await controls();
  const header = app.layout("id:full-header")!;
  const title = app.layout("id:full-title")!;
  const description = app.layout("id:description")!;
  const action = app.layout("id:full-action")!;
  expect(action.x + action.width).toBe(header.x + header.width - 16);
  expect(description.x).toBe(title.x);
  expect(description.y - title.y - title.height).toBe(4);
  expect(header.y + header.height - description.y - description.height).toBe(17);
});
