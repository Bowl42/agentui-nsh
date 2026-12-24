// Source collapsible keyboard, nested tree, editable settings and growing-content stories.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Collapsible, CollapsibleTrigger, CollapsibleContent, Button, Text, Input } from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4", content: "gap-2" };
function Growing(props: { name: string; initial?: boolean; controlled?: boolean }) {
  const opened = signal(props.initial ?? false);
  const count = signal(2);
  return (
    <Collapsible open={props.controlled ? opened() : undefined} defaultOpen={props.initial} onOpenChange={(e) => opened.set(e.open)}>
      <CollapsibleTrigger testID={props.name}>{props.name}</CollapsibleTrigger>
      <CollapsibleContent>
        <View class={classes.content}>
          <Each of={Array.from({ length: count() }, (_, i) => i)}>
            {(i) => <Text>{`${props.name} session ${i() + 1}`}</Text>}
          </Each>
          <Button testID={`${props.name}:grow`} onPress={() => count.set(8)}>
            Show all 8
          </Button>
        </View>
      </CollapsibleContent>
    </Collapsible>
  );
}
mount(() => (
  <Window id="main" title="Collapsible stories" defaultSize={{ width: 640, height: 1200 }}>
    <View class={classes.root}>
      <Collapsible>
        <CollapsibleTrigger testID="basic" focusStyle={{ opacity: 0.75 }}>
          Show tool calls
        </CollapsibleTrigger>
        <CollapsibleContent>
          <Text>web_search</Text>
        </CollapsibleContent>
      </Collapsible>
      <Collapsible>
        <CollapsibleTrigger>agents</CollapsibleTrigger>
        <CollapsibleContent>
          <Collapsible>
            <CollapsibleTrigger>tools</CollapsibleTrigger>
            <CollapsibleContent>
              <Text>search.ts</Text>
            </CollapsibleContent>
          </Collapsible>
        </CollapsibleContent>
      </Collapsible>
      <Collapsible>
        <CollapsibleTrigger>Set each corner</CollapsibleTrigger>
        <CollapsibleContent>
          <Input accessibilityLabel="Bottom start" defaultValue="0" />
        </CollapsibleContent>
      </Collapsible>
      <Growing name="growing" />
      <Growing name="initial" initial />
      <Growing name="controlled" initial controlled />
    </View>
  </Window>
));
