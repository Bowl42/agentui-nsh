// Standalone folded code keeps its keyboard sequence independent of fixture controls.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock } from "agentui-nsh/ui";
const classes = { root: "p-4" };
mount(() => (
  <Window id="main" title="Code disclosure" defaultSize={{ width: 700, height: 850 }}>
    <View class={classes.root}>
      <CodeBlock testID="fold" value={Array.from({ length: 30 }, (_, i) => `line ${i + 1}`).join("\n")} lines={12} />
    </View>
  </Window>
));
