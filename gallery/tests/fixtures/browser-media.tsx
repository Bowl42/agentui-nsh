// Browser image editing and live terminals are caller-fed; no transport or process is started.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import type { TerminalRef } from "nsh/base";
import { Browser, useBrowser, type BrowserPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
mount(() => {
  const result = signal(""),
    output = signal("");
  let terminal: TerminalRef | undefined;
  const picture: BrowserPage = {
    id: "screenshot",
    title: "Sign-in page",
    content: { type: "image", src: comparisonPicture(1600, 900), alt: "Sign-in page", markable: true },
  };
  const browser = useBrowser({
    defaultValue: { tabs: [{ id: "image", index: 0, pages: [picture] }], active: "image" },
  });
  return (
    <Window id="main" title="Browser media">
      <View class="flex-1">
        <View class="flex-row gap-2">
          <Button
            onPress={() =>
              browser.update({
                ...picture,
                content: { ...picture.content, type: "image", src: comparisonPicture(1600, 900), markable: false },
              })
            }
          >
            View only
          </Button>
          <Button
            onPress={() =>
              browser.open({
                id: "terminal",
                title: "Tests",
                content: { type: "terminal", output: "$ test\n", live: true },
              })
            }
          >
            Terminal
          </Button>
          <Button
            onPress={() => {
              const tab = browser.state().tabs.find((t) => t.id === browser.state().active);
              const p = tab?.pages[tab.index];
              if (p?.content.type === "terminal")
                browser.update({
                  ...p,
                  content: { ...p.content, output: p.content.output + `test ${p.content.output.split("\n").length}\n` },
                });
            }}
          >
            More output
          </Button>
          <Button
            onPress={() => {
              void terminal?.text().then((value) => output.set(value));
            }}
          >
            Inspect output
          </Button>
        </View>
        <Browser
          browser={browser}
          onMarkImage={(page, marks, size) => result.set(JSON.stringify({ page: page.id, marks, size }))}
          terminalRef={(_, ref) => {
            terminal = ref;
          }}
        />
        <Text testID="marked" class="h-8 overflow-hidden">
          {result()}
        </Text>
        <Text testID="terminal-output" class="h-8 overflow-hidden">
          {output()}
        </Text>
      </View>
    </Window>
  );
});
