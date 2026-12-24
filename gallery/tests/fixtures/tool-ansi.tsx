// The source terminal-output story uses green success marks and dim timing spans.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ToolCallData } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const value = Array.from(
  { length: 20 },
  (_, i) => `\x1b[32m✓\x1b[0m test ${i + 1} passed \x1b[2m(${i * 3}ms)\x1b[0m`,
).join("\n");
mount(() => (
  <Window id="ansi" title="Tool output">
    <View class={rootClass}>
      <ToolCallData value={value} title="Output" language="ansi" />
    </View>
  </Window>
));
