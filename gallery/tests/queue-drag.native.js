await app.setViewport(900, 700);
await app.press("3 more");
const a = app.layout("id:queue:one"), b = app.layout("id:queue:two");
await app.drag("label:Move message 1", {x:0, y:b.y-a.y+1});
await app.waitFor("Order: two,one,three,four");
await app.setColorScheme("light");
await app.screenshot("out/queue-drag-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/queue-drag-dark.png");
