// Real native decoder: pending video mounts invisibly, then takes over without an empty frame.
await app.setViewport(900, 700);
await app.press("role:button[Video]");
if (app.count("role:progressbar[Connecting]") !== 1) throw new Error("Pending stream lost spinner");
await app.waitUntil(() => Number(app.accessibility("id:time").name) > 0, { timeout: 10000 });
if (app.viewStyle("id:remote-surface").opacity !== 0) throw new Error("Video revealed before caller readiness");
await app.press("role:button[Release frame]");
if (app.count("role:progressbar[Connecting]") !== 0) throw new Error("Ready stream kept spinner");
const root = app.layout("id:browser-remote"),
  surface = app.layout("id:remote-surface");
if (Math.abs(root.width - surface.width) > 1 || Math.abs(surface.height - (surface.width * 480) / 800) > 1)
  throw new Error("Wrong video aspect");
await app.press("id:browser-remote", { position: { x: 100, y: 130 } });
const down = JSON.parse(app.accessibility("id:events").name).find((e) => e.type === "pointer" && e.action === "down");
if (Math.abs(down.x - (100 * 800) / root.width) > 1 || Math.abs(down.y - (130 * 800) / root.width) > 1)
  throw new Error("Wrong stream pointer coordinates");
await app.press("role:button[Picture]");
await app.waitFor("id:remote-picture");
await app.press("role:button[Video]");
if (app.count("id:remote-picture") !== 1 || app.count("role:progressbar[Connecting]"))
  throw new Error("Pending video discarded old picture");
await app.press("role:button[Release frame]");
await app.waitFor("id:remote-picture", { state: "gone" });
if (app.viewStyle("id:remote-surface").opacity !== 1) throw new Error("Ready video remains hidden");
await app.setColorScheme("light");
await app.screenshot("out/remote-video-light.png");
await app.setColorScheme("dark");
await app.screenshot("out/remote-video-dark.png");
