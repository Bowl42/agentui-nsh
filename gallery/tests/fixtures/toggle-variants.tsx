// Outline toggles, sizes and adjacent buttons share the control-height scale.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Toggle, Button } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", row: "flex-row items-center gap-2" };
mount(() => (
  <Window id="main" title="Toggle variants" defaultSize={{ width: 600, height: 360 }}>
    <View class={classes.root}>
      <View class={classes.row}>
        <Toggle testID="italic" variant="outline">
          Italic
        </Toggle>
        <Toggle testID="bold" variant="outline">
          Bold
        </Toggle>
      </View>
      {(["sm", "default", "lg"] as const).map((size) => (
        <View class={classes.row}>
          <Button testID={`button-${size}`} size={size} variant="outline">
            Button
          </Button>
          <Toggle testID={`toggle-${size}`} size={size} variant="outline">
            Toggle
          </Toggle>
        </View>
      ))}
    </View>
  </Window>
));
