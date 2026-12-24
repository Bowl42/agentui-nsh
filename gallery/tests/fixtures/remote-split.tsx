// Two remote pages in one Browser: each page's input and take-over name its own page.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserPage } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", surface: "flex-1 bg-muted" };
const remotePage = (id: string, label: string, agent?: { action: string }): BrowserPage => ({
  id,
  title: label,
  location: `https://${id}.example.com/`,
  content: {
    type: "web",
    url: `https://${id}.example.com/`,
    agent,
    remote: {
      frame: {
        width: 400,
        height: 300,
        ready: true,
        surface: (
          <View class={classes.surface}>
            <Text>{label}</Text>
          </View>
        ),
      },
    },
  },
});
mount(() => {
  const calls = signal<string[]>([]);
  const log = (entry: string) => calls.set([...calls(), entry]);
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        { id: "left", pages: [remotePage("docs", "Docs")], index: 0 },
        { id: "right", pages: [remotePage("app", "App", { action: "Typing" })], index: 0 },
      ],
      active: "left",
    },
  });
  return (
    <Window id="main" title="Remote split">
      <View class={classes.root}>
        <Browser
          browser={browser}
          onRemoteInput={(page, input) => {
            if (input.type === "pointer" && input.action === "down") log(`${page.id}:pointer`);
          }}
          onTakeOver={(page) => log(`${page.id}:takeover`)}
        />
        <Text testID="remote-calls">{calls().join(",")}</Text>
      </View>
    </Window>
  );
});
