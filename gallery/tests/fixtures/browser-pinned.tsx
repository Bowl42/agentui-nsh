// Caller-owned pinned tabs exercise close guards and context actions without networking.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserTab } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1" };
mount(() => {
  const tabs: BrowserTab[] = ["Code", "Changes", "Terminal"].map((title) => ({
    pinned: title !== "Terminal",
    id: title,
    index: 0,
    pages: [{ id: title, title, content: { type: "custom", element: <Text>{title + " content"}</Text> } }],
  }));
  const browser = useBrowser({ defaultValue: { tabs, active: "Changes" } });
  return (
    <Window id="main" title="Close tabs">
      <View class={classes.root}>
        <Browser browser={browser} />
        <Text testID="tab-order">
          {browser
            .state()
            .tabs.map((tab) => tab.id)
            .join(",")}
        </Text>
      </View>
    </Window>
  );
});
