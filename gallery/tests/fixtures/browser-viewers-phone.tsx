// Every embedded viewer has a preceding page so phone navigation targets can be checked.
import { PhoneMetrics } from "./phone-metrics";
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserPage, type BrowserContent } from "agentui-nsh";
import { comparisonPicture } from "../../pages/image-comparison";
const entries: [string, BrowserContent][] = [
  ["assets", { type: "files", files: [{ id: "hero.png", name: "hero.png" }] }],
  ["hero.png", { type: "image", src: comparisonPicture(1600, 900) }],
  ["demo.mp4", { type: "video", src: "" }],
  ["narration.mp3", { type: "audio", src: "" }],
  ["release-notes.pdf", { type: "pdf", src: "" }],
  ["plans.csv", { type: "table", columns: ["Name", "Seats"], rows: [["acme", "8"]] }],
  ["pnpm dev", { type: "terminal", output: "Ready", live: true }],
];
mount(() => {
  const previous: BrowserPage = {
    id: "code",
    title: "app.ts",
    content: { type: "code", code: "const ready = true;", language: "typescript" },
  };
  const browser = useBrowser({
    defaultValue: {
      tabs: entries.map(([name, content]) => ({
        id: name,
        index: 1,
        pages: [previous, { id: name, title: name, content }],
      })),
      active: "assets",
    },
  });
  return (
    <Window id="main" title="Phone viewers">
      <PhoneMetrics />
      <View class="flex-1 bg-background">
        <Browser browser={browser} onAddToChat={() => {}} />
      </View>
    </Window>
  );
});
