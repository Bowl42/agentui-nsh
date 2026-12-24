// Native search and checkbox colors, spacing and chip feedback in both appearances.
await app.setViewport(650, 700);
for (const scheme of ["light", "dark"]) {
  await app.setColorScheme(scheme);
  await app.screenshot(`out/combobox-inline-${scheme}.png`);
  await app.press("role:combobox[Tool]");
  await app.screenshot(`out/combobox-popup-${scheme}.png`);
  await app.keyboard.press("escape");
}
