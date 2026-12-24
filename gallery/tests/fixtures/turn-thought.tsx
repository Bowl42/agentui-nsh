// Composes completed reasoning with native disclosures, preserving source paragraph geometry.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentReasoning } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-10";
const thought = (id: string): AgentReasoning => ({
  type: "reasoning",
  id,
  status: "done",
  duration: "12s",
  text: "The acme config combines the bundles.\n\nSam can split the cache helpers.",
});
mount(() => (
  <Window id="thought" title="Completed thought">
    <Scroll class={rootClass}>
      <AgentTurn id="closed" status="done" duration="12s" parts={[thought("thought-closed")]} />
      <AgentTurn
        id="opened"
        status="done"
        duration="12s"
        parts={[thought("thought-opened")]}
        defaultFolds={{ "thought-opened": true }}
      />
    </Scroll>
  </Window>
));
