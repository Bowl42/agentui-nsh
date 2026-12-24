// Run on macOS, then validate this log with qr-pixels.swift for exact module and plate checks.
await app.setViewport(700, 800);
for (const scheme of ["light", "dark"]) {
  await app.setColorScheme(scheme);
  const path = `out/qr-${scheme}.png`;
  await app.screenshot(path);
  console.log(
    "QR_GEOMETRY " +
      JSON.stringify({
        path,
        width: 700,
        matrices: JSON.parse(app.accessibility("id:qr-matrices").name),
        boxes: ["qr-default", "qr-high", "qr-low"].map((id) => app.layout(`id:${id}`)),
      }),
  );
}
