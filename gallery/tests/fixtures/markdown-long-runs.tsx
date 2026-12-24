// LongText source scenarios through native Markdown with synthetic tokens and addresses.
import { mount, View, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const laneClass = "min-w-0";
const token = "a".repeat(256 * 1024);
const base64 = "YWJjZGVm".repeat(32 * 1024);
const address = "https://example.com/" + "segment".repeat(9362);
mount(() => {
  const mode = signal("answer");
  const chunks = signal(0);
  const width = signal(384);
  const layoutMs = signal(-1);
  const layouts = signal(0);
  let started = 0;
  const resize = () => {
    started = performance.now();
    width.set(width() === 384 ? 382 : 384);
  };
  return (
    <Window id="long-runs" title="Long runs">
      <View class={rootClass}>
        <View>
          <Each of={["answer", "base64", "link", "stream"]}>
            {(name) => <Button onPress={() => mode.set(name())}>{name()}</Button>}
          </Each>
          <Button onPress={resize}>Measure layout</Button>
          <Text>{`Layout: ${layouts()} ${layoutMs()}`}</Text>
          <Button onPress={() => chunks.set(Math.min(16, chunks() + 1))}>Next chunk</Button>
        </View>
        <Scroll>
          <View
            class={laneClass}
            style={{ width: width() }}
            onLayout={() => {
              if (started) {
                layoutMs.set(performance.now() - started);
                layouts.set(layouts() + 1);
                started = 0;
              }
            }}
          >
            <Markdown testID="answer" links="report" streaming={mode() === "stream"}>
              {mode() === "answer"
                ? `The token it printed:\n\n${token}\n\nand nothing after it.`
                : mode() === "base64"
                  ? `An image as data: \`${base64}\`.\n\nAnd again: ${base64}`
                  : mode() === "link"
                    ? `See [${address}](${address}) for it.`
                    : `Hash: ${token.slice(0, chunks() * 8192)}`}
            </Markdown>
          </View>
        </Scroll>
      </View>
    </Window>
  );
});
