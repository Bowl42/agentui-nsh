// Native split/reorder operations update caller-owned browser state without recreating panel contents.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const page = (id: string, title: string): BrowserPage => ({
    id,
    title,
    content: { type: "custom", element: <Text>{title} content</Text> },
  });
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        { id: "code", index: 0, pages: [page("code", "Code")] },
        { id: "diff", index: 0, pages: [page("diff", "Changes")] },
        { id: "terminal", index: 0, pages: [page("terminal", "Terminal")] },
      ],
      active: "code",
    },
  });
  return (
    <Window id="main" title="Native panes">
      <View class="flex-1">
        <Button onPress={() => browser.open(page("web", "Browser"))}>Open the preview</Button>
        <Browser docking browser={browser} actions={<Button>Panel menu</Button>} />
        <Text class="h-5 truncate" testID="layout">
          {JSON.stringify(browser.state())}
        </Text>
      </View>
    </Window>
  );
});
