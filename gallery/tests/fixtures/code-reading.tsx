// Plain and constrained code are keyboard reachable; folded source keeps copy complete.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock, Button, Text, Message, MessageContent } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", modes: "flex-row gap-2", narrow: "w-80" };
const lines = Array.from({ length: 30 }, (_, i) => `line ${i + 1}`).join("\n");
mount(() => {
  const mode = signal("Plain"),
    focused = signal(false);
  return (
    <Window id="main" title="Code reading" defaultSize={{ width: 700, height: 850 }}>
      <View class={classes.root}>
        <View onFocusIn={() => focused.set(true)} onFocusOut={() => focused.set(false)}>
          <If when={mode() === "Plain"}>
            <CodeBlock testID="plain" showHeader={false} value={"build acme\nFinished."} />
          </If>
          <If when={mode() === "Fold"}>
            <CodeBlock testID="fold" value={lines} lines={12} />
          </If>
          <If when={mode() === "Height"}>
            <CodeBlock testID="height" value={lines} defaultOpen maxHeight={160} />
          </If>
          <If when={mode() === "Message"}>
            <View class={classes.narrow}>
              <Message>
                <MessageContent class={classes.narrow}>
                  <Text>Create a route handler:</Text>
                  <CodeBlock testID="message-code" value={"const response = " + "sample ".repeat(35)} wrap />
                  <Text>The client reads the stream.</Text>
                </MessageContent>
              </Message>
            </View>
          </If>
        </View>
        <Text>{focused() ? "Content focused" : "Content unfocused"}</Text>
        <View class={classes.modes}>
          {["Plain", "Fold", "Height", "Message"].map((name) => (
            <Button onPress={() => mode.set(name)}>{name}</Button>
          ))}
        </View>
      </View>
    </Window>
  );
});
