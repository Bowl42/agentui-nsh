// Native inline link capability probe with app-owned routing and a long address.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { UserMessage, UserMessageText, MessageLink } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4 gap-4", icon: "w-3.5 h-3.5 bg-muted-foreground" };
const url = "https://example.com/guide/" + "long-address-without-breaks".repeat(4);
mount(() => {
  const opened = signal("");
  return (
    <Window id="main" title="Message links">
      <View class={classes.root}>
        <UserMessage>
          <UserMessageText testID="bubble">
            Docs:{" "}
            <MessageLink
              testID="link"
              href={url}
              openWith="app"
              onOpen={(e) => opened.set(e.href)}
              icon={<View testID="icon" class={classes.icon} />}
            >
              {url}
            </MessageLink>
          </UserMessageText>
        </UserMessage>
        <Text testID="opened">{opened()}</Text>
      </View>
    </Window>
  );
});
