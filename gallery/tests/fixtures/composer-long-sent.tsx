// Sent-message integration bounds a large pasted run before it reaches native text layout.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerMessage, UserMessage, UserMessageText } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = { measure: "Measure layout", title: "Sent long text", prefix: "Why does this fail to decode? " };
mount(() => {
  let root: ViewRef | undefined;
  const elapsed = signal(0);
  return (
    <Window id="main" title={labels.title}>
      <View class="p-4 gap-4">
        <View
          ref={(value) => {
            root = value;
          }}
          style={{ width: 384 }}
          testID="sent-lane"
        >
          <UserMessage>
            <UserMessageText block lines={100}>
              <ComposerMessage value={[labels.prefix + "YWJjZGVm".repeat(32768)]} testID="sent-long" />
            </UserMessageText>
          </UserMessage>
        </View>
        <Button
          onPress={async () => {
            const start = performance.now();
            await root?.measure();
            elapsed.set(performance.now() - start);
          }}
        >
          {labels.measure}
        </Button>
        <Text>{`Layout: ${elapsed()}`}</Text>
      </View>
    </Window>
  );
});
