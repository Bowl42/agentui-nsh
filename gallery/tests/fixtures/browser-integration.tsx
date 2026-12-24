// Isolated browser stories keep fake addresses offline and native/custom histories independent.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  Browser,
  BrowserToolbar,
  BrowserToolbarButton,
  useBrowser,
  resolveWebAddress,
  type BrowserPage,
} from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", controls: "flex-row gap-2" };
const files: BrowserPage = {
  id: "files",
  title: "Files",
  content: { type: "files", files: [{ id: "package", name: "package.json" }] },
};
function OwnPage() {
  const location = signal("https://example.com/docs");
  return (
    <View class={classes.root}>
      <BrowserToolbar>
        <BrowserToolbarButton icon="ArrowLeft01" label="Back" onPress={() => location.set("https://example.com/")} />
        <Input testID="own-address" accessibilityLabel="Address" value={location()} />
      </BrowserToolbar>
    </View>
  );
}
mount(() => {
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        {
          id: "web",
          index: 0,
          pages: [
            {
              id: "web",
              title: "Browser",
              location: "https://example.com/",
              content: { type: "web", url: "https://example.com/", running: false },
            },
          ],
        },
      ],
      active: "web",
    },
  });
  return (
    <Window id="main" title="Browser integrations">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button
            onPress={() => {
              browser.open(files);
            }}
          >
            Files only
          </Button>
          <Button
            onPress={() =>
              browser.open({
                id: "own",
                title: "Own view",
                toolbar: false,
                content: { type: "custom", element: <OwnPage /> },
              })
            }
          >
            Own view
          </Button>
        </View>
        <Browser
          browser={browser}
          start={{}}
          resolveAddress={(address) => {
            const page = resolveWebAddress(address);
            return page && { ...page, content: { type: "web", url: "https://example.com/", running: false } };
          }}
        />
        <Text>{`Tabs ${browser.state().tabs.length}`}</Text>
      </View>
    </Window>
  );
});
