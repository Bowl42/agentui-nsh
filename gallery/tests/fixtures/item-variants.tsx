// Passive item variants keep their actions in the normal keyboard order.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Item,
  ItemMedia,
  ItemContent,
  ItemTitle,
  ItemDescription,
  ItemActions,
  Button,
  Icon,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", probe: "size-2 bg-muted/50" };
mount(() => {
  const calls = signal("");
  return (
    <Window id="main" title="Item variants" defaultSize={{ width: 650, height: 650 }}>
      <View class={classes.root}>
        {(["default", "outline", "muted", "sm", "xs"] as const).map((kind) => (
          <Item
            testID={`item-${kind}`}
            variant={kind === "sm" || kind === "xs" ? "outline" : kind}
            size={kind === "sm" || kind === "xs" ? kind : "default"}
          >
            <ItemMedia variant="icon">
              <Icon name="Search01" />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>{`Title ${kind}`}</ItemTitle>
              <ItemDescription>{`Description ${kind}`}</ItemDescription>
            </ItemContent>
            <ItemActions>
              <Button
                testID={`action-${kind}`}
                focusStyle={{ opacity: 0.75 }}
                size="sm"
                onPress={() => calls.set(kind)}
              >{`Action ${kind}`}</Button>
            </ItemActions>
          </Item>
        ))}
        <View testID="muted-probe" class={classes.probe} />
        <Text>Action: {calls()}</Text>
      </View>
    </Window>
  );
});
