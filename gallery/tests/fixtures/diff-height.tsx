// Short and large patches: short fits its rows, long folds via `lines` per agentui diff-block.tsx (af666c4).
import { mount, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { DiffBlock } from "agentui-nsh";
const patch = (count: number) =>
  `--- a/app.ts\n+++ b/app.ts\n@@ -0,0 +1,${count} @@\n` +
  Array.from({ length: count }, (_, i) => `+const row${i + 1} = ${i + 1};`).join("\n") +
  "\n";
const classes = { root: "flex-1 gap-4 p-4" };
mount(() => (
  <Window id="main" title="Diff height">
    <Scroll class="flex-1">
      <View class={classes.root}>
        <DiffBlock testID="short" diff={patch(3)} />
        <DiffBlock testID="long" diff={patch(100)} lines={12} />
      </View>
    </Scroll>
  </Window>
));
