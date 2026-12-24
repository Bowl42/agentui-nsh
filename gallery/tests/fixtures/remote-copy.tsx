// Browser and WebView wrappers retain remote page identity and synchronous copy/cut requests.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserPage } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", surface: "flex-1 bg-muted" };
mount(() => {
  const calls = signal("");
  const page: BrowserPage = {
    id: "browser",
    title: "Browser",
    location: "https://example.com/",
    content: {
      type: "web",
      url: "https://example.com/",
      remote: {
        frame: {
          width: 800,
          height: 480,
          ready: true,
          surface: (
            <View class={classes.surface}>
              <Text>Pro plan</Text>
            </View>
          ),
        },
      },
    },
  };
  const browser = useBrowser({ defaultValue: { tabs: [{ id: "tab", pages: [page], index: 0 }], active: "tab" } });
  return (
    <Window id="main" title="Remote clipboard">
      <View class={classes.root}>
        <Browser
          browser={browser}
          copyRemoteSelection={(selected, action) => {
            calls.set(`${selected.id}:${action}`);
            if (action === "cut") return {
              text: Promise.resolve("Sample image"),
              formats: Promise.resolve({ image: new Blob([new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1, 8, 4, 0, 0, 0, 181, 28, 12, 2, 0, 0, 0, 11, 73, 68, 65, 84, 120, 218, 99, 100, 248, 15, 0, 1, 5, 1, 1, 39, 24, 227, 102, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66, 96, 130])], { type: "image/png" }) }),
            };
            return { text: Promise.resolve("Pro plan"), formats: Promise.resolve({ html: "<b>Pro</b> plan" }) };
          }}
        />
        <Text testID="copy-page">{calls()}</Text>
      </View>
    </Window>
  );
});
