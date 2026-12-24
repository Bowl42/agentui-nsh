// Runs simulator phone contracts without counting them in headless test discovery.
// The caller chooses Xcode through DEVELOPER_DIR and may pass --device or --filter.
import { copyFileSync, unlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
const gallery = fileURLToPath(new URL("../gallery/", import.meta.url));
const source = new URL("../gallery/tests/ios-pickers.native.tsx", import.meta.url);
const target = new URL("../gallery/tests/ios-pickers-simulator.test.tsx", import.meta.url);
copyFileSync(source, target, 1);
try {
  const suites = [
    ["tests/ios-pickers-simulator.test.tsx"],
    ["tests/dialog-phone.test.tsx"],
    ["tests/field-phone.test.tsx"],
    ["tests/overlay-phone.test.tsx"],
    ["tests/browser-viewers-phone.test.tsx"],
    ["tests/folder-phone.test.tsx", "--filter", "Places reset"],
  ];
  for (const suite of suites) {
    const result = spawnSync(
      fileURLToPath(new URL("./native.sh", import.meta.url)),
      ["nsh", "test", ...suite, "--target", "ios", ...process.argv.slice(2)],
      { cwd: gallery, stdio: "inherit" },
    );
    if (result.status !== 0) process.exitCode = result.status ?? 1;
  }
} finally {
  unlinkSync(target);
}
