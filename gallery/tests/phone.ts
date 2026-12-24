// Phone fixtures run headless as iOS. A desktop target cannot honor
// `platform: "ios"` (ERR_NSH_TEST_UNSUPPORTED); there they log and end, and
// iOS itself stays unverified until it runs on a device.
import { open, type App, type OpenOptions } from "nsh/test";

export async function openPhone(entry: string, options: OpenOptions): Promise<App | null> {
  try {
    return await open(entry, { platform: "ios", ...options });
  } catch (error) {
    if (String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) {
      console.log(`skipped on this target: ${entry} needs the iOS platform`);
      return null;
    }
    throw error;
  }
}
