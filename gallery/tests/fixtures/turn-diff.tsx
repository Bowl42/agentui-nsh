// Exercises the shared DiffFile contract in change summaries and individual tool details.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, AgentTurnChanges, parseUnifiedDiff } from "agentui-nsh";
const classes = { root: "flex-1 p-4 gap-4 bg-background" };
const patch = "--- a/src/app.ts\n+++ b/src/app.ts\n@@ -1 +1 @@\n-const ready = false;\n+const ready = true;\n";
mount(() => (
  <Window id="main" title="Parsed turn changes" defaultSize={{ width: 720, height: 900 }}>
    <View class={classes.root}>
      <AgentTurnChanges diff={parseUnifiedDiff(patch)} testID="parsed-summary" />
      <AgentTurn
        id="diff-turn"
        status="done"
        parts={[
          {
            type: "tool",
            id: "parsed-edit",
            kind: "edit",
            status: "done",
            path: "src/app.ts",
            diff: parseUnifiedDiff(patch),
          },
        ]}
      />
    </View>
  </Window>
));
