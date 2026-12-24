// Composes repeated file edits across commands and an independently streamed live edit.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const edit = (id: string, line: number): AgentTurnPart => {
  const count = line === 10 ? 3 : line === 40 ? 2 : 23;
  const rows = [
    `-before${line}`,
    `+after${line}`,
    ...Array.from({ length: count - 2 }, (_, index) => `+extra${line}${index ? `_${index}` : ""}`),
  ];
  return {
    type: "tool",
    id,
    kind: "edit",
    path: "src/app.ts",
    status: "done",
    added: count - 1,
    removed: 1,
    diff: `--- a/src/app.ts\n+++ b/src/app.ts\n@@ -${line},1 +${line},${count - 1} @@ sample${line}\n${rows.join("\n")}\n`,
  };
};
mount(() => (
  <Window id="edits" title="Merged edits">
    <View class={rootClass}>
      <AgentTurn
        id="edits"
        status="done"
        defaultFolds={{ "edits:work": true, "edit-a:run": true }}
        parts={[
          edit("edit-a", 40),
          { type: "tool", id: "check", kind: "command", status: "done", command: "acme check" },
          edit("edit-b", 10),
          edit("edit-c", 80),
          edit("edit-d", 60),
          { type: "content", id: "answer", content: <Text>The sample is ready.</Text> },
        ]}
      />
    </View>
  </Window>
));
