// Native palette evidence: terminal ANSI colors cannot be overridden through the TSX props.
await app.setViewport(900, 500);
await app.press("role:button[Palette]");
await app.setColorScheme("light");
const light = {
  background: app.viewStyle("id:terminal-emulator").backgroundColor,
  red: app.spanStyle("text:red >> nth=0").color,
};
if (!app.spanStyle("text:bold").fontWeight || !app.spanStyle("text:italic").italic)
  throw new Error("Missing ANSI attributes");
await app.screenshot("out/terminal-palette-light.png");
await app.setColorScheme("dark");
const dark = {
  background: app.viewStyle("id:terminal-emulator").backgroundColor,
  red: app.spanStyle("text:red >> nth=0").color,
};
const luminance = (hex) =>
  [1, 3, 5]
    .map((i) => parseInt(hex.slice(i, i + 2), 16) / 255)
    .map((v) => (v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4))
    .reduce((sum, v, i) => sum + v * [0.2126, 0.7152, 0.0722][i], 0);
const ratio = (pair) => {
  const a = luminance(pair.background),
    b = luminance(pair.red);
  return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
};
console.log(JSON.stringify({ light, dark, lightContrast: ratio(light), darkContrast: ratio(dark) }));
if (light.red !== dark.red) throw new Error("Palette changed: re-review contrast gap");
await app.screenshot("out/terminal-palette-dark.png");
