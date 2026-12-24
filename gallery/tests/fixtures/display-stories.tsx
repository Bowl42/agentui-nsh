// Source chip sizes and bubble reaction/disclosure actions using fictional content.
// agentui's composition (Rust Bubble parts): accessibilityLabel for label, a link's onPress for openWith/onOpen, role for the reactions' image.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Chip } from "agentui-nsh";
import {
  Bubble,
  BubbleContent,
  BubbleReactions,
  Button,
  Text,
  Collapsible,
  CollapsibleTrigger,
  CollapsibleContent,
} from "agentui-nsh/ui";
const classes = { root: "gap-6 p-4", row: "flex-row items-start gap-2" };
mount(() => {
  const calls = signal(0);
  return (
    <Window id="main" title="Display stories" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <View class={classes.row}>
          {(["muted", "raised", "outline"] as const).map((variant) => (
            <View testID={`chip:${variant}`}>
              <Chip variant={variant}>example.ts</Chip>
            </View>
          ))}
          <View testID="chip:medium">
            <Chip size="md">example.com</Chip>
          </View>
        </View>
        <Bubble>
          <BubbleContent>Summary of the run.</BubbleContent>
          <Collapsible>
            <CollapsibleTrigger testID="more">Show more</CollapsibleTrigger>
            <CollapsibleContent>
              <Text>The menu needs its hover state.</Text>
            </CollapsibleContent>
          </Collapsible>
        </Bubble>
        <Bubble variant="muted">
          <BubbleContent>Sample response.</BubbleContent>
          <BubbleReactions accessibilityLabel="Reactions: thumbs up">
            <Button onPress={() => calls.set(calls() + 1)}>Thumbs up</Button>
          </BubbleReactions>
        </Bubble>
        <Bubble variant="secondary">
          <BubbleContent accessibilityLabel="Quick reply" onPress={() => calls.set(calls() + 1)}>
            Quick reply
          </BubbleContent>
        </Bubble>
        <Text>{`Actions: ${calls()}`}</Text>
      </View>
    </Window>
  );
});
