// The caller prioritizes approvals; Takeover moves native focus as request identity changes.
import { mount, signal, effect, keymap, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerTakeover, AgentRequest, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const requests = [
  { id: "push", command: "git push origin preview" },
  { id: "publish", command: "npm run publish:preview" },
  { id: "release", command: "npm run release:preview" },
];
mount(() => {
  const index = signal(0),
    value = signal<ComposerValue>(["Retained draft"]),
    decisions = signal<string[]>([]),
    focus = signal("");
  let target: ViewRef | undefined;
  const decide = (allowed: boolean) => {
    decisions.set([...decisions(), `${allowed ? "Allowed" : "Denied"} ${requests[index()]?.command}`]);
    index.set(index() + 1);
  };
  effect(() => {
    if (index() >= 3) return;
    return keymap.bind(
      { enter: () => decide(true), escape: () => decide(false) },
      { when: "always", overFocused: true },
    );
  });
  return (
    <Window id="main" title="Waiting requests">
      <View class="flex-1 p-4 gap-4">
        <Each of={decisions()}>{(d) => <Text>{d()}</Text>}</Each>
        <Text>{`Focus ${focus() ? (requests[index()]?.id ?? "question") : ""}`}</Text>
        <View class="flex-1" />
        <ComposerTakeover
          requestId={requests[index()]?.id ?? "question"}
          initialFocus={() => target}
          status={index() < 2 ? `${3 - index()} waiting` : index() === 2 ? "Needs your approval" : "A question for you"}
          onAsideChange={index() === 3 ? () => {} : undefined}
          request={
            <View focusable ref={(r) => (target = r)} onFocus={() => focus.set(requests[index()]?.id ?? "question")}>
              <AgentRequest
                title={index() < 3 ? "Allow the agent to run this?" : "Where should the release go?"}
                description={requests[index()]?.command ?? "Choose a destination"}
                actions={
                  index() < 3
                    ? [
                        { label: "Allow once", onPress: () => decide(true) },
                        { label: "Deny", onPress: () => decide(false) },
                      ]
                    : undefined
                }
              />
            </View>
          }
        >
          <Composer value={value()} onValueChange={value.set} onSubmit={() => {}} />
        </ComposerTakeover>
      </View>
    </Window>
  );
});
