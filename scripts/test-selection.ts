// Runs the native-only selection contract without including it in headless discovery.
// Headless selectAll does not emit selection events; the temporary file is always removed.
import { copyFileSync, unlinkSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
const gallery = fileURLToPath(new URL("../gallery/", import.meta.url));
const source = new URL("../gallery/tests/selection.native.tsx", import.meta.url);
const target = new URL("../gallery/tests/selection-native.test.tsx", import.meta.url);
copyFileSync(source, target, 1);
try {
  const result = spawnSync(
    fileURLToPath(new URL("./native.sh", import.meta.url)),
    ["nsh", "test", "--target", "macos", "tests/selection-native.test.tsx", ...process.argv.slice(2)],
    {
      cwd: gallery,
      stdio: "inherit",
    },
  );
  process.exitCode = result.status ?? 1;
} finally {
  unlinkSync(target);
}
