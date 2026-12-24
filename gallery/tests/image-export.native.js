// Run from gallery: nsh test --target macos tests/fixtures/image-export.tsx < tests/image-export.native.js
// Native-only: headless nsh has no image decoder or OffscreenCanvas renderer.
await app.setViewport(900, 500);
await app.setColorScheme("light");
await app.press("role:button[Export marks]");
await app.waitFor("text:Mask 400×200; annotated 200×100");
if (!app.texts().includes("Mask 400×200; annotated 200×100")) throw new Error("Wrong exported dimensions");
console.log("EXPORTED_PNG " + app.accessibility("id:png-bytes").name);
await app.screenshot("out/image-export.png");
