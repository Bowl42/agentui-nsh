// Disabled labels mirror explicit native control state without DOM label activation.
// agentui's idiom: a Label names its input by id and dims with it (peer-disabled:).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Input, Label, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-3 w-72" };
mount(() => {
  const changes = signal(0);
  return (
    <Window id="main" title="Disabled label" defaultSize={{ width: 500, height: 300 }}>
      <View class={classes.root}>
        <Label htmlFor="disabled">Disabled name</Label>
        <Input testID="disabled" id="disabled" disabled value="sam" onValueChange={() => changes.set(changes() + 1)} />
        <Label htmlFor="enabled">Enabled name</Label>
        <Input testID="enabled" id="enabled" />
        <Text>Changes: {changes()}</Text>
      </View>
    </Window>
  );
});
