// Native WebView load lifecycle regression: diagnostics do not reload the document.
// Run from gallery: nsh test --target macos App.tsx < tests/browser-web-loading.native.js
await app.setViewport(1100, 800);
await app.press("id:page:browser-web");
await app.waitFor("text:Web loaded");
if (app.count("role:progressbar[Loading]")) throw new Error("Document did not finish loading");
await app.press("role:button[Toggle console data]");
if (app.count("role:progressbar[Loading]")) throw new Error("Diagnostics restarted the loading state");
await app.press("role:button[Console]");
await app.setColorScheme("light");
await app.screenshot("out/browser-network-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/browser-network-dark.png");
