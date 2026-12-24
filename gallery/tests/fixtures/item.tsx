// Source Item keyboard order and sibling action hit targets with fictional rows.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Item, ItemContent, ItemTitle, Text } from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4" };
mount(() => {
  const result = signal("");
  return (
    <Window id="main" title="Item stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <Item
          href="https://example.com"
          openWith="app"
          onOpen={() => result.set("Link opened")}
          label="Workspace"
          actions={<Button onPress={() => result.set("Action pressed")}>More</Button>}
        >
          <ItemContent>
            <ItemTitle>Workspace</ItemTitle>
          </ItemContent>
        </Item>
        <Item onPress={() => result.set("Row pressed")} label="Inbox">
          <ItemTitle>Inbox</ItemTitle>
        </Item>
        <Item disabled onPress={() => result.set("Disabled pressed")} label="Archive">
          <ItemTitle>Archive</ItemTitle>
        </Item>
        <Item selected testID="current">
          <ItemTitle>Current</ItemTitle>
        </Item>
        <Item testID="idle">
          <ItemTitle>Idle</ItemTitle>
        </Item>
        <Text>{result()}</Text>
      </View>
    </Window>
  );
});
