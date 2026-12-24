// Revisioned ComposerFace contracts: Save Secret with held echo, stale
// attachment metadata delivery, and interleaved parent intent.
import { open, test, expect } from "nsh/test";
const start = () => open("./fixtures/composer-revision.tsx", { platform: "macos", width: 900, height: 600 });

test("Save Secret with a held echo keeps typed suffix and rejects delayed pre-save echo", async () => {
  const app = await start();
  await app.waitFor("role:button[Save as $EXAMPLE_KEY]");
  await app.press("Hold echoes");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", " tail");
  await app.press("role:button[Save as $EXAMPLE_KEY]");
  await app.waitFor("Saved: 1");
  await app.press("Flush echoes");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("enter");
  await app.waitFor(
    'text:Sent: ["Use ",{"type":"mention","id":"secret:example","label":"EXAMPLE_KEY","trigger":"$"}," tail"]',
  );
});

test("Stale attachment metadata delivery does not corrupt Open, maxFiles, wordCount, or submit", async () => {
  const app = await start();
  await app.press("Load attachment v1");
  await app.waitFor("spec.txt");
  await app.press("Update attachment v2");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", "!");
  await app.waitFor("text:Counted: hi!");

  // Deliver stale rev-0 update with old v1 detail, extra file hitting maxFiles=2, and "old words".
  await app.press("Deliver stale attachment");
  expect(app.shows("stale.txt")).toBe(false);
  expect(app.texts()).toContain("Counted: hi!");
  expect(app.enabled("label:Attach files")).toBe(true);

  await app.press("label:spec.txt");
  await app.waitFor("text:Opened: a1:v2");

  await app.type("id:composer:editor", "");
  await app.keyboard.press("enter");
  await app.waitFor('text:Sent: [{"type":"attachment","id":"a1","name":"spec.txt","detail":"v2","state":"done"},"hi!"]');
});

test("Interleaved edit between parent intent capture and delivery drops intent and keeps typing", async () => {
  const app = await start();
  await app.press("Load attachment v1");
  await app.waitFor("spec.txt");
  await app.press("Capture rev");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", " more");
  await app.press("Deliver captured intent");
  await app.type("id:composer:editor", "");
  await app.keyboard.press("enter");
  await app.waitFor(
    'text:Sent: [{"type":"attachment","id":"a1","name":"spec.txt","detail":"v1","state":"error"},"hi more"]',
  );
});

test("Automatic submit clear does not restart takeover typing pause", async () => {
  const app = await start();
  await app.type("id:composer:editor", "");
  await app.keyboard.press("mod+end");
  await app.type("id:composer:editor", " hello");
  await app.keyboard.press("enter");
  await app.waitFor('text:Sent: ["Use example-secret-sentinel hello"]');
  // A request arriving right after sending must reveal immediately rather than
  // being held by a restarted 1500 ms typing pause from the automatic submit clear.
  await app.host.send("agent-asks");
  expect(app.shows("A request is waiting · it shows when you pause")).toBe(false);
  expect(app.shows("id:takeover-request")).toBe(true);
});
