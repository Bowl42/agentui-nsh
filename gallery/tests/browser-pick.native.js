// Real WKWebView inspection uses DOM hit testing and reports its selector, with no server.
await app.setViewport(800, 700);
await app.waitFor("text:Loaded");
await app.press("role:button[Native inspection]");
await app.press("role:button[Point at an element]");
await app.press("id:browser-pick-layer", { position: { x: 50, y: 18 } });
await app.waitFor("role:group[button.cta-primary]");
await app.type("id:browser-pick-request", "Make this taller");
await app.setColorScheme("light");
await app.screenshot("out/browser-pick-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/browser-pick-dark.png");
await app.keyboard.press("enter");
const result = JSON.parse(app.accessibility("id:picked-result").name);
if (result.selector !== "button.cta-primary" || result.request !== "Make this taller")
  throw new Error("Wrong inspected element");
