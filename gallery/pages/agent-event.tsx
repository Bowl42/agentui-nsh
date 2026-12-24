// Shows event kinds, outcomes, report disclosure and caller-owned labels.
import { signal } from "nsh";
import { AgentEvent } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
const classes = { narrow: "w-80" };
function Examples() {
  const changes = signal(0);
  return (
    <>
      <Section title="Kinds">
        <AgentEvent kind="monitor" title="The example check finished" time="14:32" />
        <AgentEvent kind="wake" title="Review the next step" time="15:00" />
        <AgentEvent
          kind="task"
          title="The example task was stopped"
          status="stopped"
          meta="4 steps · 22s"
          time="14:44"
        />
      </Section>
      <Section title="Report">
        <AgentEvent
          testID="event:report"
          kind="task"
          title="Example task finished"
          details={<Text>The example report is ready.</Text>}
          meta="12 steps · 2m"
          onOpenChange={() => changes.set(changes() + 1)}
        />
        <Text>{`Changes ${changes()}`}</Text>
      </Section>
      <Section title="Failed and custom labels">
        <AgentEvent
          kind="task"
          title="The check stopped"
          status="failed"
          details={<Text>Review the example configuration.</Text>}
        />
        <AgentEvent
          kind="task"
          source="Example task"
          title="No result"
          status="failed"
          labels={{ failed: "Needs review" }}
        />
      </Section>
      <Section title="Long line">
        <AgentEvent
          class={classes.narrow}
          kind="monitor"
          title="This is a deliberately long event line that is truncated while the timestamp remains visible"
          time="14:33"
        />
      </Section>
    </>
  );
}
export const page: Page = { id: "agent-event", title: "Agent event", group: "components", render: () => <Examples /> };
