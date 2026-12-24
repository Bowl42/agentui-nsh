await app.setViewport(640,640);
await app.press("id:boundary-choice");
await app.waitFor("role:option[Agent]");
await app.setColorScheme("light");
await app.screenshot("out/composer-clearance-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/composer-clearance-dark.png");
