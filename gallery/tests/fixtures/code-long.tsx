// Long source and log fixtures measure search work at the JS/native boundary.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { CodeViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const code = Array.from(
  { length: 1500 },
  (_, i) => `export const value${i}: number = ${i} * 2${i === 1200 ? " // zebra" : ""}`,
).join("\n");
const log = Array.from({ length: 4812 }, (_, i) =>
  [1203, 2405, 3607].includes(i) ? `Error on entry ${i}` : `Entry ${i} completed`,
).join("\n");
mount(() => {
  const logging = signal(false),
    work = signal(0);
  let computations = 0;
  return (
    <Window id="main" title="Long code">
      <View class="flex-1">
        <View class="flex-row">
          <Button onPress={() => logging.set(true)}>Log</Button>
          <Button onPress={() => work.set(computations)}>Read work</Button>
        </View>
        <CodeViewer
          title="long.ts"
          // agentui shows `frame`'s facts and the app's `controls` in a viewer's frame only.
          variant="embedded"
          code={logging() ? log : code}
          language={logging() ? "" : "TS"}
          folding={!logging()}
          lineVariant={() => {
            computations++;
            return undefined;
          }}
          frame={{ name: logging() ? "Pasted text" : "long.ts", details: logging() ? ["212 KB"] : [] }}
          controls={logging() ? <Button>Quote lines</Button> : undefined}
        />
        <Text testID="work">{String(work())}</Text>
      </View>
    </Window>
  );
});
