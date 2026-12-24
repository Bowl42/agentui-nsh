// Isolates the source superseded-attempt focus sequence over native disclosure buttons.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="superseded" title="Superseded attempt">
    <View class={rootClass}>
      <AgentTurn
        id="replaced"
        status="done"
        defaultFolds={{ "replaced:work": true }}
        parts={[
          {
            type: "superseded",
            id: "old-attempt",
            parts: [
              { type: "tool", id: "old-read", kind: "read", path: "src/app.ts", status: "done" },
              { type: "content", id: "old-answer", content: <Text testID="old-answer">Earlier answer</Text> },
            ],
          },
          { type: "steer", id: "replacement-steer", content: "Use the helper", duration: "12s" },
          { type: "content", id: "answer", content: <Text>Current answer</Text> },
        ]}
      />
    </View>
  </Window>
));
