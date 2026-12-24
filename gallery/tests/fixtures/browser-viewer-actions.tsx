// Browser forwards selected viewer parts and terminal actions to the caller without business logic.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, type BrowserTab } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const root = "flex-1";
mount(() => {
  const event = signal("");
  const tabs: BrowserTab[] = [
    {
      id: "table",
      index: 0,
      pages: [
        {
          id: "plans",
          title: "plans.csv",
          content: {
            type: "table",
            columns: ["name", "seats"],
            rows: [
              ["acme", "8"],
              ["example", "12"],
            ],
          },
        },
      ],
    },
    {
      id: "terminal",
      index: 0,
      pages: [{ id: "dev", title: "pnpm dev", content: { type: "terminal", output: "Ready\n", live: true } }],
    },
    {
      id: "files",
      index: 0,
      pages: [
        {
          id: "assets",
          title: "assets",
          content: { type: "files", view: "grid", files: [{ id: "data/plans.csv", name: "plans.csv" }] },
        },
      ],
    },
  ];
  const browser = useBrowser({ defaultValue: { tabs, active: "table" } });
  return (
    <Window id="main" title="Viewer actions">
      <View class={root}>
        <Browser
          browser={browser}
          onAddToChat={(page, part) => event.set(JSON.stringify({ page: page.id, ...part }))}
          onStopTerminal={(page, session) => event.set(`stop:${page.id}:${session.id}`)}
          onClearTerminal={(page, session) => event.set(`clear:${page.id}:${session.id}`)}
          onNewTerminal={(page) => event.set(`new:${page.id}`)}
        />
        <Text testID="viewer-action">{event()}</Text>
      </View>
    </Window>
  );
});
