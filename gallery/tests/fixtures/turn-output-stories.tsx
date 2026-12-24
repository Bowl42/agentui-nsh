// Composes source output cut/loading states and lazy step loading with exact callback counters.
import { mount, signal, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentToolCall } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
function App() {
  const expanded = signal("none"),
    loads = signal(0),
    retries = signal(0);
  const calls: AgentToolCall[] = [
    {
      type: "tool",
      id: "cut-start",
      status: "done",
      command: "acme check",
      output: "1\n2\n3\n4\n5\n6",
      outputTruncated: "start",
    },
    { type: "tool", id: "cut-end", status: "done", command: "acme check", output: "1\n2", outputTruncated: "end" },
    { type: "tool", id: "empty-done", status: "done", command: "acme test", output: "" },
    { type: "tool", id: "empty-running", status: "running", command: "acme build", output: "" },
    { type: "tool", id: "loading-output", status: "done", outputLoading: true },
    {
      type: "tool",
      id: "actions",
      status: "done",
      command: "acme check --all 2>&1 | head -5",
      output: "Read config\nRead cache\nCheck one\nCheck two\nPASS\ntypecheck",
    },
  ];
  return (
    <Window id="output" title="Turn output">
      <Scroll class={rootClass}>
        {calls.map((part) => (
          <AgentTurn
            id={`${part.id}-turn`}
            status="done"
            parts={[part]}
            defaultFolds={{ [`${part.id}-turn:work`]: true, [part.id]: true }}
            onExpand={part.id === "actions" ? (p) => expanded.set(p.id) : undefined}
          />
        ))}
        <AgentTurn
          id="steps-loading"
          duration="12s"
          status="done"
          parts={[]}
          steps="loading"
          defaultFolds={{ "steps-loading:work": true }}
        />
        <AgentTurn
          id="steps-deferred"
          duration="12s"
          status="done"
          parts={[]}
          steps="deferred"
          defaultFolds={{ "steps-deferred:work": false }}
          onLoadSteps={() => loads.set(loads() + 1)}
        />
        <AgentTurn
          id="steps-failed"
          duration="12s"
          status="done"
          parts={[]}
          steps="error"
          defaultFolds={{ "steps-failed:work": true }}
          onLoadSteps={() => retries.set(retries() + 1)}
        />
        <Text>{`Expanded ${expanded()}; loads ${loads()}; retries ${retries()}`}</Text>
      </Scroll>
    </Window>
  );
}
mount(App);
