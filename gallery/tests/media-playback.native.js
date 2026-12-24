// Run from gallery: nsh test --target macos tests/fixtures/media-playback.tsx < tests/media-playback.native.js
// Generated local video checks decoded metadata, caller ref/event composition and real decoder failures.
await app.setViewport(1000,700);
await app.waitFor("text:48");
await app.press("role:button[Go to 0:24]");
await app.press("role:button[Play]");
await app.waitUntil(()=>app.texts().some(text=>/^0:24 of/.test(text)));
await app.press("role:button[Pause]");
await app.setColorScheme("light");await app.screenshot("out/media-playback-light.png");
await app.setColorScheme("dark");await app.screenshot("out/media-playback-dark.png");
await app.press("role:button[failed]");
await app.waitFor("text:This recording cannot be played");
if(app.count("role:button[Loop]") || app.count("role:button[Copy transcript]")) throw new Error("Failed media kept playback actions");
await app.press("role:button[labels]");
await app.waitFor("text:Image unavailable");
