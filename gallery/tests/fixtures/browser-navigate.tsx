// Caller-owned file opening chooses in-tab history or a new adjacent tab from the pointer intent.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const web: BrowserPage = { id: "web", title: "Browser", content: { type: "custom", element: <Text>Preview</Text> } };
  const files: BrowserPage = {
    id: "files",
    title: "Files",
    content: {
      type: "files",
      files: [
        { id: "src", name: "src", directory: true, children: [{ id: "src/deploy.ts", name: "deploy.ts" }] },
        { id: "package.json", name: "package.json" },
      ],
    },
  };
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        { id: "files", pages: [files], index: 0 },
        { id: "web", pages: [web], index: 0 },
      ],
      active: "files",
    },
  });
  return (
    <Window id="main" title="Navigation">
      <View class="flex-1">
        <Button onPress={() => browser.open(web)}>Open the preview</Button>
        <Browser
          browser={browser}
          onOpenFile={(file, options) => {
            const page: BrowserPage = {
              id: file.id,
              title: file.name,
              content: { type: "code", code: "const ready = true;" },
            };
            if (options.newTab) browser.open(page);
            else browser.navigate(page);
          }}
        />
      </View>
    </Window>
  );
});
