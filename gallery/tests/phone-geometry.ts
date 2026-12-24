// Runs the same phone geometry assertions headlessly and on native iOS, without silent skips.
import { open, type App, type OpenOptions } from "nsh/test";
export async function openPhoneGeometry(entry: string, geometry: Pick<OpenOptions, "width" | "height" | "safeArea">) {
  try {
    return await open(entry, { platform: "ios", ...geometry });
  } catch (error) {
    if (!String((error as { code?: string }).code ?? error).includes("ERR_NSH_TEST_UNSUPPORTED")) throw error;
    // Native iOS rejects synthetic geometry. Keep the platform constraint so a
    // desktop target rejects rather than accidentally testing desktop behavior.
    return open(entry, { platform: "ios" });
  }
}
export function phoneMetrics(app: App): {
  window: { width: number; height: number };
  safe: { top: number; right: number; bottom: number; left: number };
  keyboard: { height: number; duration: number };
} {
  return JSON.parse(app.accessibility("id:phone-metrics")!.label!);
}
