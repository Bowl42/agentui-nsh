// Compares the delayed placeholder with the real one-line user bubble.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationSkeleton, UserMessage, UserMessageText } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-6";
mount(() => (
  <Window id="skeleton-message" title="Conversation placeholder">
    <View class={rootClass}>
      <UserMessage>
        <UserMessageText testID="message">Make the acme build faster.</UserMessageText>
      </UserMessage>
      <ConversationSkeleton testID="skeleton" />
    </View>
  </Window>
));
