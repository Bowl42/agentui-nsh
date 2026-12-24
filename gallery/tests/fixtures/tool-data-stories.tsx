// Wraps ToolCallData with synthetic source-story values for field, raw and fold assertions.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ToolCallData } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { signal } from "nsh";
const rootClass = "flex-1 bg-background p-4";
const input = {
  message: "Inspect the acme example and keep its original lines.\nCheck the second line too.",
  timeout: 120,
  wait: true,
  context: { files: ["src/app.tsx"] },
};
const values: Record<string, unknown> = {
  Input: JSON.stringify(input),
  Output: JSON.stringify({ agent: "acme", usage: '{"input":1204,"output":88}', note: "", error: null }),
  Value: { path: "src/app.tsx", line: 12 },
  LongValue: { prompt: Array.from({ length: 30 }, (_, i) => `Line ${i + 1} of the prompt.`).join("\n") },
  Array: '[{"id":1},{"id":2}]',
};
function App() {
  const kind = signal("Input");
  return (
    <View class={rootClass}>
      <Each of={Object.keys(values)}>{(name) => <Button onPress={() => kind.set(name())}>{name()}</Button>}</Each>
      <ToolCallData testID="data" title={kind()} value={values[kind()]} />
    </View>
  );
}
mount(() => (
  <Window id="main" title="Tool data stories">
    <App />
  </Window>
));
