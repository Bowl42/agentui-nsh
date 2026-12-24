// Horizontal, vertical, menu and list separators use real layout rules.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Separator, Text } from "agentui-nsh/ui";
const classes = {
  root: "p-6 gap-6",
  column: "w-80 gap-4",
  row: "flex-row h-5 gap-4",
  menu: "flex-row gap-4",
  stack: "gap-1",
  list: "w-64 gap-2",
  entry: "flex-row justify-between",
};
mount(() => (
  <Window id="main" title="Separator stories" defaultSize={{ width: 700, height: 450 }}>
    <View class={classes.root}>
      <View testID="horizontal" class={classes.column}>
        <Text>Components</Text>
        <Separator testID="rule" />
        <Text>For agent workspaces</Text>
      </View>
      <View testID="vertical" class={classes.row}>
        <Text>Chats</Text>
        <Separator testID="v1" orientation="vertical" />
        <Text>Agents</Text>
        <Separator testID="v2" orientation="vertical" />
        <Text>Tools</Text>
      </View>
      <View testID="menu" class={classes.menu}>
        <View class={classes.stack}>
          <Text>Settings</Text>
          <Text size="xs">Manage preferences</Text>
        </View>
        <Separator testID="menu-rule" orientation="vertical" />
        <View class={classes.stack}>
          <Text>Account</Text>
          <Text size="xs">Profile and security</Text>
        </View>
      </View>
      <View testID="list" class={classes.list}>
        <View class={classes.entry}>
          <Text>Model</Text>
          <Text>example</Text>
        </View>
        <Separator testID="list-rule-1" />
        <View class={classes.entry}>
          <Text>Runs</Text>
          <Text>12</Text>
        </View>
        <Separator testID="list-rule-2" />
        <View class={classes.entry}>
          <Text>Tools enabled</Text>
          <Text>4</Text>
        </View>
      </View>
    </View>
  </Window>
));
