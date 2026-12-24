// Uses the same details content in a desktop popover and the phone's native sheet.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppColumn, ConversationDetails, ConversationDetailsSection, ConversationDetailsRow } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { PhoneMetrics } from "./phone-metrics";
const rootClass = "flex-1 bg-background p-4";
function App() {
  const changes = signal(0);
  return (
    <View class={rootClass}>
      <ConversationDetails
        details={
          <>
            <PhoneMetrics />
            <ConversationDetailsSection title="Work">
              <ConversationDetailsRow onPress={() => changes.set(changes() + 1)}>Changes</ConversationDetailsRow>
            </ConversationDetailsSection>
          </>
        }
      >
        <AgentAppColumn>
          <Text>{`Actions: ${changes()}`}</Text>
        </AgentAppColumn>
      </ConversationDetails>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Details popup">
    <App />
  </Window>
));
