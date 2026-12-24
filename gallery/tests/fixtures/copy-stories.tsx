// Wraps CopyButton with streamed values and rejected representation loading.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CopyButton } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4 items-start";
function App() {
  const value = signal("Acme first value");
  const refused = {
    type: "text/plain",
    data: async (): Promise<Blob> => {
      throw new Error("Sample refusal");
    },
  };
  return (
    <View class={rootClass}>
      <CopyButton testID="labelled" value="Acme labelled value" showLabel variant="outline" />
      <CopyButton testID="streamed" value={value()} />
      <Button onPress={() => value.set("Acme second value")}>Replace value</Button>
      <CopyButton
        testID="custom"
        value="Acme custom value"
        labels={{ copy: "Copy answer", copied: "Answer copied", failed: "Answer unavailable" }}
      />
      <CopyButton
        testID="refused"
        value={refused}
        labels={{ copy: "Try copying", copied: "Unexpected success", failed: "Cannot copy answer" }}
      />
    </View>
  );
}
mount(() => (
  <Window id="main" title="Copy stories">
    <App />
  </Window>
));
