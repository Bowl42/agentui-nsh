// An isolated pulse has no caret or other animation that could change a capture.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Skeleton } from "agentui-nsh/ui";
const classes = { root: "p-8", bar: "w-48 h-4" };
mount(() => (
  <Window id="main" title="Skeleton pulse" defaultSize={{ width: 320, height: 160 }}>
    <View class={classes.root}>
      <Skeleton testID="pulse" class={classes.bar} />
    </View>
  </Window>
));
