// Conversation bubbles exercise constraints, grouped rhythm, reactions and keyboard disclosure.
// agentui's composition (Rust Bubble parts): accessibilityLabel for label, a link's onPress for openWith/onOpen, role for the reactions' image.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  Bubble,
  BubbleGroup,
  BubbleContent,
  BubbleReactions,
  Icon,
  Text,
  Collapsible,
  CollapsibleTrigger,
  CollapsibleContent,
} from "agentui-nsh/ui";
const classes = {
  root: "p-6 gap-4",
  group: "w-96",
  probes: "flex-row gap-1",
  probe: "size-2",
  primary: "bg-primary",
  secondary: "bg-secondary",
  muted: "bg-muted",
  tinted: "bg-tint",
  outline: "bg-background",
  ghost: "",
  destructive: "bg-destructive/10 dark:bg-destructive/20",
  primaryInk: "text-primary-foreground",
  secondaryInk: "text-secondary-foreground",
  errorInk: "text-destructive",
};
mount(() => {
  const expanded = signal(false);
  return (
    <Window id="main" title="Bubble stories" defaultSize={{ width: 700, height: 850 }}>
      <View class={classes.root}>
        <BubbleGroup testID="group" class={classes.group}>
          <Bubble testID="first">
            <BubbleContent>First message</BubbleContent>
          </Bubble>
          <Bubble testID="second">
            <BubbleContent>Second message</BubbleContent>
          </Bubble>
          <Bubble testID="end" align="end" variant="secondary">
            <BubbleContent>
              A longer reply that must wrap inside eighty percent of the available conversation width while preserving
              the trailing edge.
            </BubbleContent>
          </Bubble>
        </BubbleGroup>
        <View class={classes.probes}>
          {(["default", "secondary", "muted", "tinted", "outline", "ghost", "destructive"] as const).map((variant) => (
            <View class="gap-1">
              <Bubble variant={variant}>
                <BubbleContent testID={`surface-${variant}`}>{variant}</BubbleContent>
              </Bubble>
              <View
                testID={`probe-${variant}`}
                class={`${classes.probe} ${variant === "default" ? classes.primary : classes[variant]}`}
              />
            </View>
          ))}
        </View>
        <Text class={classes.primaryInk} tone="inherit">
          Primary ink
        </Text>
        <Text class={classes.secondaryInk} tone="inherit">
          Secondary ink
        </Text>
        <Text class={classes.errorInk} tone="inherit">
          Error ink
        </Text>
        <Text>Normal ink</Text>
        <Bubble variant="muted">
          <BubbleContent>Summary of the run.</BubbleContent>
          <Collapsible open={expanded()} onOpenChange={(e) => expanded.set(e.open)}>
            <CollapsibleTrigger testID="disclosure">{expanded() ? "Show less" : "Show more"}</CollapsibleTrigger>
            <CollapsibleContent>
              <Text>The menu needs its hover state.</Text>
            </CollapsibleContent>
          </Collapsible>
        </Bubble>
        <Bubble variant="muted" testID="reacted">
          <BubbleContent>A message with a reaction.</BubbleContent>
          <BubbleReactions role="image" accessibilityLabel="Reactions: thumbs up" testID="reactions">
            <Icon name="Add01" size="xs" />
          </BubbleReactions>
        </Bubble>
      </View>
    </Window>
  );
});
