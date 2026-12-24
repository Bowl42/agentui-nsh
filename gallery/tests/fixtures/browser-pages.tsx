// Seven native page kinds share browser chrome and retain their own viewer controls and facts.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import type { TerminalRef } from "nsh/base";
import { Browser, useBrowser, type BrowserContent } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
import { playbackSource } from "./playback-source";
mount(() => {
  let terminal: TerminalRef | undefined;
  const output = signal("");
  const entries: [string, BrowserContent][] = [
    ["Browser", { type: "web", url: "https://example.com/", html: "<html><body>acme</body></html>" }],
    ["images.ts", { type: "code", language: "ts", code: "function digest() {\n  return hash;\n}" }],
    [
      "Changes",
      {
        type: "diff",
        diff: "diff --git a/src/images.ts b/src/images.ts\n--- a/src/images.ts\n+++ b/src/images.ts\n@@ -1 +1 @@\n-image.path\n+hash(image)",
      },
    ],
    ["pnpm build", { type: "terminal", output: "\u001b[32mbuilt in 41s\u001b[0m\n" }],
    ["Sign-in page", { type: "image", src: comparisonPicture(800, 480), alt: "Sign-in page" }],
    ["Voice note", { type: "audio", src: playbackSource, duration: 48 }],
    [
      "Files",
      {
        type: "files",
        files: [{ id: "src", name: "src", directory: true, children: [{ id: "src/deploy.ts", name: "deploy.ts" }] }],
      },
    ],
  ];
  const browser = useBrowser({
    defaultValue: {
      tabs: entries.map(([title, content]) => ({
        id: title,
        index: 0,
        pages: [
          {
            id: title,
            title,
            location: content.type === "web" ? content.url : title === "images.ts" ? "src/images.ts" : undefined,
            content,
          },
        ],
      })),
      active: "Browser",
    },
  });
  return (
    <Window id="main" title="Browser pages">
      <View class="flex-1">
        <Button
          onPress={() => {
            void terminal?.text().then(output.set);
          }}
        >
          Inspect terminal
        </Button>
        <Browser browser={browser} terminalRef={(_, ref) => (terminal = ref)} />
        <Text class="h-5 truncate" testID="terminal-output">
          {output()}
        </Text>
      </View>
    </Window>
  );
});
