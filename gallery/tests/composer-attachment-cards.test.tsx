// Source Attachments: 64pt image tiles, 44pt file cards and native accessible upload state.
import { open, test, expect } from "nsh/test";
test("Attachments keeps card geometry progress and disabled-send reason", async () => {
  const app = await open("./fixtures/composer-attachment-cards.tsx", { platform: "macos", width: 760, height: 600 });
  const send = app.accessibility("label:Send")!;
  expect(send.disabled).toBe(true);
  expect(send.description).toBe("Waiting for 1 upload");
  const tray = app.layout("id:composer:attachments")!,
    image = app.layout("id:attachment:upload")!,
    first = app.layout("id:attachment:pasted")!,
    second = app.layout("id:attachment:failed")!;
  expect([image.width, image.height]).toEqual([64, 64]);
  expect(image.y - tray.y).toBe(12);
  expect(first.x - tray.x).toBe(12);
  expect(second.x - first.x - first.width).toBe(8);
  for (const id of ["pasted", "failed"]) {
    const card = app.layout(`id:attachment:${id}`)!,
      tile = app.layout(`id:attachment:${id}:tile`)!,
      name = app.layout(`id:attachment:${id}:name`)!,
      status = app.layout(`id:attachment:${id}:status`)!;
    expect(card.height).toBe(44);
    expect([tile.width, tile.height]).toEqual([32, 32]);
    expect(tile.x - card.x).toBe(5);
    expect(tile.y - card.y).toBe(6);
    expect(name.x - tile.x - tile.width).toBe(8);
    expect(name.y).toBe(tile.y);
    expect(name.height).toBe(16);
    expect(status.height).toBe(16);
    expect(status.y + status.height).toBe(tile.y + tile.height);
  }
  expect(app.accessibility("role:button[checkout.png]")?.description).toBe("Uploading · 64%");
  expect(app.shows("id:attachment:upload:progress")).toBe(true);
  expect(app.shows("214 lines · click to edit")).toBe(true);
  expect(app.shows("64 MB · over the 50 MB limit")).toBe(true);
  for (const name of ["Pasted text", "recording.mov"]) {
    const remove = app.layout("label:Remove " + name)!,
      card = app.layout("id:attachment:" + (name === "Pasted text" ? "pasted" : "failed"))!;
    expect([remove.width, remove.height]).toEqual([20, 20]);
    expect(remove.x + remove.width - card.x - card.width).toBe(7);
    expect(card.y - remove.y).toBe(7);
    expect(app.viewStyle("label:Remove " + name)!.effectiveOpacity).toBe(1);
  }
  expect(app.layout("id:editable-chip:checkout")!.height).toBe(24);
  expect(app.shows("example.com")).toBe(false);
  await app.press("label:Pasted text");
  await app.waitFor("Opened: pasted");
});
