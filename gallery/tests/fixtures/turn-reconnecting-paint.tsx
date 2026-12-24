// Isolates the source reconnecting status so native paint can distinguish shimmer from static offline ink.
import { mount, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const offline = signal(false);
  return (
    <Window id="reconnecting" title="Connection status">
      <Scroll class={rootClass}>
        <Button onPress={() => offline.set(true)}>Stop retrying</Button>
        <AgentTurn
          id="turn"
          status="running"
          duration="40s"
          connection={offline() ? "offline" : { attempt: 2, attempts: 5 }}
          parts={[]}
        />
      </Scroll>
    </Window>
  );
});
