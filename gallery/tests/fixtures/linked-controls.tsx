// Native links retain button/bubble surfaces without wrapping or nesting interactive controls.
// The Bubble's link reports its press (agentui's link form takes no openWith/onOpen).
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ButtonLink, Bubble, BubbleContent, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6 items-start" };
mount(() => {
  const opened = signal(""),
    actions = signal(0);
  return (
    <Window id="main" title="Linked controls" defaultSize={{ width: 600, height: 400 }}>
      <View class={classes.root}>
        <ButtonLink href="/docs" openWith="app" onOpen={(e) => opened.set(e.href)} variant="outline">
          Documentation
        </ButtonLink>
        <Bubble variant="secondary">
          <BubbleContent href="/thread" onPress={() => opened.set("/thread")}>
            Open thread
          </BubbleContent>
        </Bubble>
        <Bubble>
          <BubbleContent onPress={() => actions.set(actions() + 1)}>Continue</BubbleContent>
        </Bubble>
        <Text>{`Opened: ${opened()}`}</Text>
        <Text>{`Actions: ${actions()}`}</Text>
      </View>
    </Window>
  );
});
