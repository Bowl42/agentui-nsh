// An opt-in browser bar host keeps the native tabs outside the viewer's content region.
import { mount, signal, View, type JSX } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
const classes = { root: "flex-1", bar: "h-10", content: "flex-1 min-h-0" };
mount(() => {
  const bar = signal<JSX.Element>(null);
  const browser = useBrowser({
    defaultValue: {
      active: "one",
      // The strip belongs to the first occupied pane.
      panes: [
        { id: "empty", active: null },
        { id: "main", active: "one" },
      ],
      tabs: [
        {
          id: "one",
          pane: "main",
          index: 0,
          pages: [{ id: "one", title: "One", content: { type: "code", code: "one", language: "text" } }],
        },
        {
          id: "two",
          pane: "main",
          index: 0,
          pages: [{ id: "two", title: "Two", content: { type: "code", code: "two", language: "text" } }],
        },
      ],
    },
  });
  return (
    <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
      <View class={classes.root}>
        <View class={classes.bar} testID="external-bar">
          {bar()}
        </View>
        <View class={classes.content} testID="browser-body">
          <Browser
            browser={browser}
            renderTabBar={(node) => {
              bar.set(node());
              return null;
            }}
          />
        </View>
      </View>
    </Window>
  );
});
