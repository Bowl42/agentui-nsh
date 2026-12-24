// One-file turn changes preserve source line numbers and custom folding labels.
import { mount, View, Storage } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurnChanges } from "agentui-nsh";
const classes = { root: "flex-1 p-4" };
const moved = "diff --git a/old b/new\nsimilarity index 100%\nrename from old\nrename to new\n";
const patch =
  "--- a/config.ts\n+++ b/config.ts\n@@ -8,4 +8,6 @@\n context eight\n-old nine\n-old ten\n+new nine\n+new ten\n+new eleven\n+new twelve\n context thirteen\n";
const long =
  "--- a/config.ts\n+++ b/config.ts\n@@ -0,0 +1,22 @@\n" +
  Array.from({ length: 22 }, (_, i) => `+added row ${i + 1}`).join("\n") +
  "\n";
Storage.getItem("mode").then((mode) =>
  mount(() => (
    <Window id="main" title="One file changes">
      <View class={classes.root}>
        <AgentTurnChanges
          testID="changes"
          diff={mode === "fold" ? long : mode === "moved" ? moved : patch}
          lines={mode === "fold" ? 12 : undefined}
          numbers={mode === "both" ? "both" : "one"}
          labels={{
            more: "Expand", less: "Reduce", lines: (n) => `${n} rows`, collapse: "Collapse file",
            moved: (from: string, to: string) => `From ${from} to ${to}`,
          }}
        />
      </View>
    </Window>
  )),
);
