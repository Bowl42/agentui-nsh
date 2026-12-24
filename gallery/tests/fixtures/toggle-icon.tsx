// Source icon-only and labelled bookmark toggles retain independent native pressed state.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Icon, Toggle, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 flex-row gap-2 items-start" };
mount(() => (
  <Window id="main" title="Icon toggles" defaultSize={{ width: 500, height: 300 }}>
    <View class={classes.root}>
      <Toggle testID="icon" accessibilityLabel="Bookmark" defaultPressed>
        <Icon name="Bookmark02" />
      </Toggle>
      <Toggle testID="labelled" variant="outline">
        <Icon name="Bookmark02" />
        Bookmark
      </Toggle>
      <Text testID="outside">Outside</Text>
    </View>
  </Window>
));
