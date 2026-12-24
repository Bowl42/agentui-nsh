// Composes the source StepsRunOpened sequence with application-defined web action wording.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Text, Icon } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const parts: AgentTurnPart[] = [
  { type: "content", id: "intro", content: <Text>Read the acme guidance and config, then check the dependency.</Text> },
  { type: "tool", id: "read-a", kind: "read", path: "AGENTS.md", status: "done" },
  { type: "tool", id: "read-b", kind: "read", path: "config.ts", status: "done" },
  { type: "tool", id: "listed", kind: "list", path: "src", status: "done" },
  { type: "tool", id: "command", kind: "command", command: "acme why helper", output: "helper 1.0", status: "done" },
  {
    type: "tool",
    id: "web",
    kind: "web",
    title: "Searched the web for vendor splitting",
    icon: <Icon name="Globe02" />,
    status: "done",
  },
  { type: "content", id: "answer", content: <Text>Replacing the helper reduces the sample bundle.</Text> },
];
mount(() => (
  <Window id="steps" title="Opened run">
    <Scroll class={rootClass}>
      <AgentTurn
        id="turn"
        status="done"
        duration="2m 19s"
        kinds={{ web: () => "searched the web" }}
        parts={parts}
        defaultFolds={{ "turn:work": true, "read-a:run": true, "read-a:look": true }}
      />
    </Scroll>
  </Window>
));
