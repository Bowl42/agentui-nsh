// Source Labels checks the custom accessible name and the message handed to native announcement.
import { open, test, expect } from "nsh/test";
import { isHeadless } from "./target";
test("Labels sends the custom copied word to native announcement", async () => {
  if (!(await isHeadless())) {
    console.log(
      "SKIP: announce stand-ins are headless-only; native custom labels are exercised in copy-button-stories.",
    );
    return;
  }
  const announcements: string[] = [];
  using app = await open("./fixtures/copy-stories.tsx", {
    platform: "macos",
    width: 600,
    height: 480,
    modules: {
      nsh: {
        announce: (message: string) => {
          announcements.push(message);
        },
      },
    },
  });
  await app.press("role:button[Copy answer]");
  await app.waitFor("role:button[Answer copied]");
  expect(app.clipboard()).toBe("Acme custom value");
  expect(announcements).toEqual(["Answer copied"]);
});

test("Fails announces native clipboard refusal and resets without success", async () => {
  if (!(await isHeadless())) {
    console.log(
      "SKIP: clipboard module refusal injection is headless-only; rejected loader appearance is checked on macOS.",
    );
    return;
  }
  const announcements: string[] = [];
  const writes: string[] = [];
  using app = await open("./fixtures/copy-stories.tsx", {
    width: 600,
    height: 480,
    clock: { time: 1000 },
    modules: {
      nsh: {
        announce: (message: string) => {
          announcements.push(message);
        },
        "Clipboard.writeText": async (value: string) => {
          writes.push(value);
          throw new Error("Sample refusal");
        },
      },
    },
  });
  await app.press("id:streamed");
  await app.waitFor("role:button[Could not copy]");
  expect(writes).toEqual(["Acme first value"]);
  expect(announcements).toEqual(["Could not copy"]);
  expect(app.accessibility("id:streamed")!.name).toBe("Could not copy");
  await app.clock!.runFor(2100);
  expect(app.accessibility("id:streamed")!.name).toBe("Copy");
});
