// Shows each source tool kind as a standalone step, including a custom web title and retained outcomes.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurnStep, type AgentToolCall } from "agentui-nsh";
import { Icon } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const parts: AgentToolCall[] = [
  { type: "tool", id: "read", kind: "read", path: "src/app.test.tsx", status: "done" },
  { type: "tool", id: "list", kind: "list", path: "src/lib", status: "done" },
  { type: "tool", id: "build", kind: "command", command: "acme build", status: "done" },
  {
    type: "tool",
    id: "web",
    kind: "web",
    title: "Searched the web for vendor splitting",
    icon: <Icon name="Globe02" />,
    status: "done",
  },
  { type: "tool", id: "edit", kind: "edit", path: "src/config.ts", status: "done", added: 4, removed: 2 },
  { type: "tool", id: "failed", kind: "command", command: "acme test", status: "error", exitCode: 1 },
  { type: "tool", id: "search", kind: "search", pattern: "vendor", status: "done" },
  { type: "tool", id: "running", kind: "command", command: "acme test", status: "running" },
];
mount(() => (
  <Window id="kinds" title="Step kinds">
    <Scroll class={rootClass}>
      <Each of={parts} key={(part) => part.id}>
        {(part) => <AgentTurnStep part={part()} />}
      </Each>
    </Scroll>
  </Window>
));
