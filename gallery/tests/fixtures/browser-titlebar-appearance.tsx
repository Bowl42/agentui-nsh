// Opt-in titlebar cards fill their caller-owned 52-point host; defaults use the separate line-tab fixture.
import { mount, signal, View, type JSX } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
const classes = { root: "flex-1", bar: "h-13", content: "flex-1 min-h-0" };
mount(() => {
  const bar = signal<JSX.Element>(null);
  const browser = useBrowser({
    defaultValue: {
      active: "one",
      tabs: [
        {
          id: "one",
          index: 0,
          pages: [{ id: "one", title: "One", content: { type: "code", code: "one", language: "text" } }],
        },
        {
          id: "two",
          index: 0,
          pages: [{ id: "two", title: "Two", content: { type: "code", code: "two", language: "text" } }],
        },
        {
          id: "three",
          index: 0,
          pages: [{ id: "three", title: "Three", content: { type: "code", code: "three", language: "text" } }],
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
            tabAppearance="titlebar"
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
