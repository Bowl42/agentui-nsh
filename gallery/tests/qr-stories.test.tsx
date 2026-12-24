// Source QR naming, sizing, options and copy plays; native pixel checks cover Modules and Plate.
import { test, open, expect } from "nsh/test";
const fixture = "./fixtures/qr-stories.tsx";
test("QrCode Default: generic name and square dimensions never expose the payload", async () => {
  using app = await open(fixture, { width: 700, height: 800, platform: "macos" });
  // The plate is the image (agentui's svg); the test id names its root, which holds the caption too.
  expect(app.accessibility("role:image[QR code]")!.name).toBe("QR code");
  expect(app.layout("role:image[QR code]")!.width).toBe(240);
  expect(app.layout("role:image[QR code]")!.height).toBe(240);
});
test("QrCode Options: localized and explicit labels accompany distinct correction matrices", async () => {
  using app = await open(fixture, { platform: "macos" });
  expect(app.count("role:image[Localized code]")).toBe(1);
  expect(app.count("role:image[Pairing code]")).toBe(1);
  expect(app.texts()).toContain("Scan this code");
  // ECC H vs L matrix density is verified directly against Rust QrCode's SVG viewBox
  // in crates/agentui/tests/ui_primitives.rs::qr_code_high_ecc_uses_larger_matrix_than_low.
  // The plates (a row stretches the roots to its tallest, a captioned one).
  expect(app.layout("role:image[Localized code]")!.width).toBe(128);
  expect(app.layout("role:image[Pairing code]")!.height).toBe(128);
});
test("QrCode WithCopyButton: copy writes exactly the encoded link and announces success", async () => {
  using app = await open(fixture, { platform: "macos" });
  await app.press("role:button[Copy link]");
  await app.waitFor("role:button[Copied]");
  expect(app.clipboard()).toBe(`https://example.com/#pair=${"a1".repeat(32)}.${"b2".repeat(32)}.${"c3".repeat(32)}`);
});
