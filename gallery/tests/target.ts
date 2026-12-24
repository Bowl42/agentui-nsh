// Whether tests run headless or on a platform's development host (`--target`).
// `modules` stand-ins are headless-only and `platform: "ios"` is rejected on
// desktop targets with ERR_NSH_TEST_UNSUPPORTED, the only target signal
// nsh/test exposes.
import { open } from "nsh/test";

let cached: Promise<boolean> | undefined;
let iosCached: Promise<boolean> | undefined;

export function isHeadless(): Promise<boolean> {
  cached ??= open("./fixtures/scroller-feel.tsx", { width: 100, height: 100, modules: { nsh: { platform: {} } } }).then(
    () => true,
    (error) => {
      if (String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) return false;
      throw error;
    },
  );
  return cached;
}

export function supportsIos(): Promise<boolean> {
  iosCached ??= open("./fixtures/scroller-feel.tsx", { platform: "ios" }).then(
    () => true,
    (error) => {
      if (String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) return false;
      throw error;
    },
  );
  return iosCached;
}
