// Source compact input aligns with the matching toolbar button.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Input, Button } from "agentui-nsh/ui";
const classes = { root: "p-6 flex-row items-center gap-2", email: "w-64", code: "w-24" };
mount(() => (
  <Window id="main" title="Compact input" defaultSize={{ width: 600, height: 180 }}>
    <View class={classes.root}>
      <Input size="sm" testID="email" accessibilityLabel="Email" class={classes.email} />
      <Button size="sm" variant="outline" testID="go">
        Go
      </Button>
      <Input testID="code" accessibilityLabel="Code" class={classes.code} />
    </View>
  </Window>
));
