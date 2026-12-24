// Caller selection exercises horizontal tab reveal with no network or viewer loading.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserTab } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const root = "flex-1",
  actions = "flex-row";
mount(() => {
  const tabs: BrowserTab[] = Array.from({ length: 9 }, (_, i) => ({
    id: String(i),
    index: 0,
    pages: [
      { id: String(i), title: `Document ${i + 1}`, content: { type: "custom", element: <Text>Page content</Text> } },
    ],
  }));
  const browser = useBrowser({ defaultValue: { tabs, active: "4" } });
  return (
    <Window id="main" title="Many tabs">
      <View class={root}>
        <View class={actions}>
          <Button onPress={() => browser.select("0")}>First</Button>
          <Button onPress={() => browser.select("8")}>Last</Button>
          <Button onPress={() => browser.select("4")}>Middle</Button>
        </View>
        <Browser browser={browser} />
      </View>
    </Window>
  );
});
