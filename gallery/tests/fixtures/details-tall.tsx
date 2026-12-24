// A bounded conversation pane leaves its tall details card a scrollable viewport.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConversationDetails, ConversationDetailsRow } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const paneClass = "flex-1 min-h-0";
mount(() => (
  <Window id="main" title="Tall details">
    <View class={rootClass} testID="area">
      <ConversationDetails
        pinned
        class={paneClass}
        details={
          <Each of={Array.from({ length: 40 }, (_, i) => i + 1)}>
            {(n) => <ConversationDetailsRow testID={`row-${n()}`}>{`Check references ${n()}`}</ConversationDetailsRow>}
          </Each>
        }
      >
        <Text>Conversation</Text>
      </ConversationDetails>
    </View>
  </Window>
));
