// Controlled: two docked remote pages: a pane's address, back and forward change only that pane's tab.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserPage, type BrowserState } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", surface: "flex-1 bg-muted" };
const remotePage = (id: string): BrowserPage => ({
  id,
  title: id,
  location: `https://${id}/`,
  content: {
    type: "web",
    url: `https://${id}/`,
    remote: {
      frame: {
        width: 400,
        height: 300,
        ready: true,
        surface: (
          <View class={classes.surface}>
            <Text>{id}</Text>
          </View>
        ),
      },
    },
  },
});
mount(() => {
  const model = signal<BrowserState>({
      tabs: [
        { id: "left", pages: [remotePage("docs.example.com")], index: 0, pane: "one" },
        { id: "right", pages: [remotePage("app.example.com"), remotePage("app.example.com/settings")], index: 1, pane: "two" },
      ],
      active: "left",
      panes: [
        { id: "one", active: "left" },
        { id: "two", active: "right" },
      ],
  });
  // Controlled as an app would: every read rebuilds the pages from its own model.
  const browser = useBrowser({
    value: () => ({ ...model(), tabs: model().tabs.map((tab) => ({ ...tab, pages: tab.pages.map((p) => remotePage(p.id)) })) }),
    onValueChange: (next) => model.set(next),
  });
  const summary = () =>
    browser
      .state()
      .tabs.map((tab) => `${tab.id}=${tab.pages[tab.index]?.id}`)
      .join(",");
  return (
    <Window id="main" title="Remote split navigation">
      <View class={classes.root}>
        <Browser
          browser={browser}
          docking
          resolveAddress={(address) => remotePage(address.replace(/^https?:\/\//, "").replace(/\/$/, ""))}
        />
        <Text testID="tabs">{summary()}</Text>
      </View>
    </Window>
  );
});
