// Small and default switches retain independent state and fixed native track sizes.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Switch } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6 items-start" };
mount(() => {
  const small = signal(false),
    normal = signal(false);
  return (
    <Window id="main" title="Switch sizes" defaultSize={{ width: 400, height: 250 }}>
      <View class={classes.root}>
        <Switch
          testID="small"
          size="sm"
          accessibilityLabel="Small"
          checked={small()}
          onCheckedChange={(e) => small.set(e.checked)}
        />
        <Switch
          testID="normal"
          accessibilityLabel="Default"
          checked={normal()}
          onCheckedChange={(e) => normal.set(e.checked)}
        />
      </View>
    </Window>
  );
});
