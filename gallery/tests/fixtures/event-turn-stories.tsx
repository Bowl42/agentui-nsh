// Composes native event pills with live and completed turns, retaining source order and inherited labels.
import { mount, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentEvent, AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-6 gap-6";
const narrowClass = "w-96";
const parts = (prefix: string): AgentTurnPart[] => [
  { type: "tool", id: `${prefix}-read`, kind: "read", path: "src/app.ts", status: "done" },
  { type: "event", id: `${prefix}-one`, kind: "monitor", title: "Acme first update", time: "14:32" },
  { type: "event", id: `${prefix}-two`, kind: "monitor", title: "Acme second update", time: "14:33" },
  { type: "content", id: `${prefix}-said`, content: <Text>Inspect the sample table.</Text> },
  { type: "tool", id: `${prefix}-check`, kind: "command", command: "acme check", status: "done" },
  {
    type: "event",
    id: `${prefix}-task`,
    kind: "task",
    title: "Migrate sample",
    status: "failed",
    details: <Text>Sample relation missing</Text>,
  },
  { type: "content", id: `${prefix}-answer`, content: <Text>The sample migration failed.</Text> },
];
mount(() => (
  <Window id="events" title="Events in turns">
    <Scroll class={rootClass}>
      <View testID="monitor-column">
        <AgentEvent testID="monitor" kind="monitor" title="Acme progress" time="14:32" />
      </View>
      <View class={narrowClass} testID="narrow">
        <AgentEvent testID="long-event" kind="monitor" title={"Acme progress ".repeat(20)} time="14:33" />
      </View>
      <AgentTurn id="live-events" status="running" parts={parts("live")} />
      <AgentTurn id="done-events" status="done" parts={parts("done")} />
      <AgentTurn
        id="label-events"
        status="done"
        labels={{ event: { task: "Sample job", failed: "Needs review" } }}
        parts={[
          { type: "event", id: "label-failed", kind: "task", status: "failed", title: "Check sample", time: "14:41" },
          {
            type: "event",
            id: "label-stopped",
            kind: "task",
            status: "stopped",
            title: "Reindex sample",
            time: "14:44",
            labels: { stopped: "Paused" },
          },
        ]}
      />
    </Scroll>
  </Window>
));
