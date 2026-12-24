// Native IME commit contract; headless compose does not commit marked text on blur.
// Run from gallery: nsh test --target macos tests/fixtures/remote-input.tsx < tests/remote-composition.native.js
const events = () => JSON.parse(app.accessibility("id:events").name);
await app.compose("id:remote-input", "に");
await app.compose("id:remote-input", "日本");
await app.type("id:outside-input", "x");
const phases = events().filter((event) => event.type === "composition");
if (phases[0]?.action !== "start" || phases[0]?.text !== "") throw new Error("Missing composition start");
if (!phases.some((event) => event.action === "update" && event.text === "に")) throw new Error("Missing kana update");
const ends = phases.filter((event) => event.action === "end");
if (ends.length !== 1 || ends[0].text !== "日本") throw new Error("Candidate must commit exactly once");
if (events().some((event) => event.type === "text" || event.type === "key"))
  throw new Error("Composition must not duplicate text or keys");
if (app.value("id:remote-input") !== "") throw new Error("Committed text must clear from local field");
await app.paste("id:remote-input", { text: "hello@example.com" });
const pastes = events().filter((event) => event.type === "paste");
if (pastes.length !== 1 || pastes[0].text !== "hello@example.com")
  throw new Error("Paste must stay separate from composition");
await app.compose("id:remote-input", "次");
await app.type("id:outside-input", "y");
const commits = events().filter((event) => event.type === "composition" && event.action === "end");
if (commits.length !== 2 || commits[1].text !== "次")
  throw new Error("Next composition must not retain the previous candidate");
if (app.value("id:remote-input") !== "") throw new Error("Second commit must clear the local field");
await app.setColorScheme("light");
await app.screenshot("out/remote-composition-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/remote-composition-dark.png");
console.log("PASS BrowserRemote Composition: native candidate commit and paste");
