// Measures nine- and ten-column bubbles against the actual available message column.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { UserMessage, UserMessageText } from "agentui-nsh";
const classes = { root: "flex-1 p-4 gap-4" };
const line = "Review the acme dependency graph and keep the public API stable while updating the cache configuration.";
mount(() => (
  <Window id="main" title="Message grid">
    <View class={classes.root}>
      <UserMessage testID="short-column">
        <UserMessageText testID="short">{line}</UserMessageText>
      </UserMessage>
      <UserMessage testID="long-column">
        <UserMessageText testID="long">{Array.from({ length: 9 }, () => `${line} ${line}`).join("\n")}</UserMessageText>
      </UserMessage>
    </View>
  </Window>
));
