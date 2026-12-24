// A constrained native parent tests whole-group folding independently of the window width.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", picker: "w-full" };
mount(() => {
  const narrow = signal(false);
  return (
    <Window id="main" title="Model trigger">
      <View class={classes.root}>
        <Button onPress={() => narrow.set(!narrow())}>Resize</Button>
        <View style={{ width: narrow() ? 192 : 480 }}>
          <ModelPicker
            testID="picker"
            class={classes.picker}
            showGroup
            value="large"
            onValueChange={() => {}}
            groups={[{ id: "acme", label: "Acme language models", models: [{ id: "large", label: "Large 5.5" }] }]}
          />
        </View>
      </View>
    </Window>
  );
});
