// Native WebView identity and pane screenshots supplement the portable state tests.
await app.setViewport(360, 700);
await app.waitFor("text:Web loads: 1");
await app.type("id:note", "kept");
await app.press("role:button[Pane 1/2]");
await app.press("role:menuitemradio[2 Browser]");
await app.setViewport(900, 700);
await app.setColorScheme("light");
await app.screenshot("out/browser-panes-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/browser-panes-dark.png");
await app.setViewport(360, 700);
await app.press("role:button[Pane 2/2]");
await app.press("role:menuitemradio[1 Notes]");
if (app.value("id:note") !== "kept" || app.accessibility("id:loads").name !== "Web loads: 1")
  throw new Error("Pane contents were recreated");
await app.screenshot("out/browser-pane-compact-dark.png");
