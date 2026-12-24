// Native DockArea keeps browser panels mounted across tab moves and compact presentation.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
mount(() => {
  const loaded = signal(0);
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        {
          id: 'file:a"b.txt',
          pane: "left",
          index: 0,
          pages: [
            {
              id: "notes",
              title: "Notes",
              content: { type: "custom", element: <Input accessibilityLabel="Note" testID="note" /> },
            },
          ],
        },
        {
          id: "file:c\\d'].ts",
          pane: "left",
          index: 0,
          pages: [{ id: "changes", title: "Changes", content: { type: "custom", element: <Text>Changes</Text> } }],
        },
        {
          id: "web",
          pane: "right",
          index: 0,
          pages: [
            {
              id: "web",
              title: "Browser",
              content: { type: "web", url: "https://example.com/", html: "<html><body>acme</body></html>" },
            },
          ],
        },
      ],
      active: 'file:a"b.txt',
      panes: [
        { id: "left", active: 'file:a"b.txt' },
        { id: "right", active: "web" },
      ],
    },
  });
  return (
    <Window id="main" title="Browser panes">
      <View class="flex-1">
        <Browser
          docking
          browser={browser}
          web={{ onLoaded: () => loaded.set(loaded() + 1) }}
          actions={<Button>Panel menu</Button>}
        />
        <Text testID="layout" class="h-5 truncate">
          {JSON.stringify(browser.state())}
        </Text>
        <Text testID="loads">{`Web loads: ${loaded()}`}</Text>
      </View>
    </Window>
  );
});
