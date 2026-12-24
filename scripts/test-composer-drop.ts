// Stage the native-only test for the macOS harness, outside headless discovery.
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync, unlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const gallery = fileURLToPath(new URL("../gallery/", import.meta.url));
const source = join(gallery, "tests/composer-drop-access.native.tsx");
const dir = mkdtempSync(join(tmpdir(), "composer drop "));
const sample = join(dir, "sample.txt");
// A drop grant must never make the paste assertion pass.
const pasted = join(dir, "pasted sample.txt");
const test = `tests/composer-drop-${process.pid}.test.tsx`;
const target = join(gallery, test);
try {
  writeFileSync(sample, "hello!\n", { flag: "wx" });
  writeFileSync(pasted, "hello!\n", { flag: "wx" });
  let body = readFileSync(source, "utf8");
  for (const [marker, path] of [
    ["SAMPLE_FILE_URI", sample],
    ["PASTED_FILE_URI", pasted],
  ] as const) {
    const key = JSON.stringify(marker);
    if (!body.includes(key)) throw new Error("Missing sample file placeholder");
    body = body.replace(key, () => JSON.stringify(pathToFileURL(path).href));
  }
  writeFileSync(target, body, { flag: "wx" });
  try {
    const result = spawnSync(
      fileURLToPath(new URL("./native.sh", import.meta.url)),
      ["nsh", "test", "--target", "macos", test, ...process.argv.slice(2)],
      { cwd: gallery, stdio: "inherit" },
    );
    if (result.error) throw result.error;
    process.exitCode = result.status ?? 1;
  } finally {
    unlinkSync(target);
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}
