// Checkbox stories with controlled callbacks, whole-label content and mixed select-all state.
// agentui's idiom: a Label beside (htmlFor) or around the checkbox gives its text and takes presses.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Checkbox, Label, Text } from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4", row: "flex-row items-center gap-2", label: "gap-1" };
mount(() => {
  const checked = signal(false);
  const calls = signal(0);
  const title = signal(true);
  const rows = signal([true, false]);
  return (
    <Window id="main" title="Checkbox stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          <Checkbox
            testID="check"
            id="notifications"
            accessibilityLabel="Enable notifications"
            focusStyle={{ opacity: 0.75 }}
            checked={checked()}
            onCheckedChange={(e) => {
              checked.set(e.checked);
              calls.set(calls() + 1);
            }}
          />
          <Label htmlFor="notifications">Enable notifications</Label>
        </View>
        <Text>{`Calls: ${calls()}`}</Text>
        <Checkbox disabled accessibilityLabel="Disabled notifications" />
        <Label>
          <Checkbox
            testID="title"
            checked={title()}
            onCheckedChange={(e) => title.set(e.checked)}
            accessibilityLabel="Notifications"
          />
          <View class={classes.label}>
            <Text>Notifications</Text>
            <Text>You can enable or disable notifications.</Text>
          </View>
        </Label>
        <Checkbox
          testID="all"
          accessibilityLabel="Select all runs"
          checked={rows().every(Boolean)}
          indeterminate={rows().some(Boolean) && !rows().every(Boolean)}
          onCheckedChange={(e) => rows.set([e.checked, e.checked])}
        />
        <Checkbox
          testID="first"
          accessibilityLabel="First run"
          checked={rows()[0]}
          onCheckedChange={(e) => rows.set([e.checked, rows()[1]])}
        />
        <Checkbox
          testID="second"
          accessibilityLabel="Second run"
          checked={rows()[1]}
          onCheckedChange={(e) => rows.set([rows()[0], e.checked])}
        />
      </View>
    </Window>
  );
});
