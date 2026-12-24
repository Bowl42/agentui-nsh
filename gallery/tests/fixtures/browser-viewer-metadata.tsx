// Embedded viewers forward caller facts, document pages, transcript cues, and downloads without file IO.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserContent } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { playbackSource } from "./playback-source";
import { comparisonPicture } from "../../pages/image-comparison";
mount(() => {
  const event = signal("");
  const entries: [string, BrowserContent][] = [
    [
      "assets",
      {
        type: "files",
        view: "grid",
        path: [{ label: "acme" }, { label: "public" }],
        files: [
          { id: "hero.png", name: "hero.png" },
          { id: "demo.mp4", name: "demo.mp4" },
          { id: "narration.mp3", name: "narration.mp3" },
        ],
      },
    ],
    [
      "hero.png",
      {
        type: "image",
        src: comparisonPicture(1600, 1067),
        width: 1600,
        height: 1067,
        details: ["PNG", "412 KB"],
        download: () => event.set("download:hero"),
      },
    ],
    ["demo.mp4", { type: "video", src: playbackSource, details: ["MP4"] }],
    [
      "narration.mp3",
      {
        type: "audio",
        src: playbackSource,
        duration: 48,
        peaks: [0.2, 0.6, 0.4],
        transcript: [
          { start: 0, text: "Release notes, read aloud" },
          { start: 9, text: "The composer now queues a message while a turn runs." },
        ],
      },
    ],
    [
      "release-notes.pdf",
      {
        type: "pdf",
        pages: [
          { width: 595, height: 842, text: "Release v0.1.9 · 1" },
          { width: 595, height: 842, text: "Release v0.1.9 · 2" },
        ],
      },
    ],
    [
      "plans.csv",
      {
        type: "table",
        columns: ["plan", "seats", "price", "enabled"],
        rows: [
          ["Free", "1", "0", "true"],
          ["Team", "8", "20", "true"],
          ["Pro", "20", "40", "true"],
          ["Scale", "50", "80", "true"],
          ["Max", "100", "120", "true"],
        ],
        details: ["CSV"],
      },
    ],
    [
      "pnpm dev",
      {
        type: "terminal",
        output: "Ready",
        live: true,
        status: "12m",
        sessions: [{ id: "shell", title: "zsh", output: "Done", running: false }],
      },
    ],
  ];
  const browser = useBrowser({
    defaultValue: {
      tabs: entries.map(([title, content]) => ({ id: title, index: 0, pages: [{ id: title, title, content }] })),
      active: "assets",
    },
  });
  return (
    <Window id="main" title="Viewer metadata">
      <View class="flex-1">
        <Browser browser={browser} onAddToChat={(page) => event.set(`chat:${page.id}`)} />
        <Text testID="metadata-event">{event()}</Text>
      </View>
    </Window>
  );
});
