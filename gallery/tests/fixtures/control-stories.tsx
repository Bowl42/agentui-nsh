// Native keyboard stories for switch, toggle and input without gallery navigation in the tab order.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Label, Switch, Toggle, Input, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4" };
mount(() => {
  const checked = signal(false);
  const pressed = signal(false);
  return (
    <Window id="main" title="Control stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <View class="flex-row items-center gap-2">
          <Switch
            testID="switch"
            id="notifications"
            accessibilityLabel="Notifications"
            checked={checked()}
            onCheckedChange={(e) => checked.set(e.checked)}
          />
          <Label htmlFor="notifications">Notifications</Label>
        </View>
        <Toggle testID="toggle" pressed={pressed()} onPressedChange={(e) => pressed.set(e.pressed)}>
          Pin
        </Toggle>
        <Input focusStyle={{ opacity: 0.75 }} testID="input" accessibilityLabel="Name" placeholder="Name" />
        <Switch testID="disabled-switch" disabled accessibilityLabel="Disabled notifications" />
        <Toggle testID="disabled-toggle" disabled>
          Unavailable pin
        </Toggle>
        <Input testID="disabled-input" disabled accessibilityLabel="Disabled name" />
      </View>
    </Window>
  );
});
