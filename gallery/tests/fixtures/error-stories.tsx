// Wraps MessageError with the source countdown and a caller-owned continuation action.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MessageError } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-3";
function App() {
  const retries = signal(0),
    continues = signal(0),
    at = Date.now() + 8000;
  return (
    <View class={rootClass}>
      <MessageError
        title="Rate limited"
        retry={{ at, attempt: 2, attempts: 5 }}
        onRetry={() => retries.set(retries() + 1)}
      />
      <MessageError
        testID="dropped"
        title="The connection dropped"
        description="The answer above is incomplete. No steps were lost."
        action={<Button onPress={() => continues.set(continues() + 1)}>Continue</Button>}
      />
      <Text>{`Retries ${retries()}; continues ${continues()}`}</Text>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Error stories">
    <App />
  </Window>
));
