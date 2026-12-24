// Unknown progress suppresses a numeric value until the task reports its extent.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Progress, ProgressLabel, ProgressValue, Button } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-96" };
mount(() => {
  const value = signal<number | null>(null);
  return (
    <Window id="main" title="Connecting" defaultSize={{ width: 500, height: 250 }}>
      <View class={classes.root}>
        <Progress value={value()}>
          <ProgressLabel>Connecting</ProgressLabel>
          <ProgressValue />
        </Progress>
        <Button onPress={() => value.set(value() === null ? 50 : null)}>Toggle extent</Button>
      </View>
    </Window>
  );
});
