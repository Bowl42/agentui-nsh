// Long folded source, incremental append and owned two-axis code scrolling.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, CodeBlock } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-3";
const source = (count: number) =>
  Array.from({ length: count }, (_, i) => `[${i + 1}] compiled module ${i + 1}`).join("\n");
mount(() => {
  const mode = signal("long"),
    count = signal(5000);
  return (
    <Window id="rest" title="Long code stories">
      <View class={rootClass}>
        <Button
          onPress={() => {
            mode.set("stream");
            count.set(500);
          }}
        >
          Streaming
        </Button>
        <Button onPress={() => count.set(count() + 1)}>Append</Button>
        <Button onPress={() => mode.set("edges")}>Edges</Button>
        <Button onPress={() => mode.set("fold")}>Fold</Button>
        <If
          when={mode() === "edges" || mode() === "fold"}
          else={<CodeBlock testID="long" value={source(count())} lineNumbers maxHeight={300} />}
        >
          <CodeBlock
            testID="edges"
            renderer="lines"
            value={source(30).replaceAll("compiled", "compiled ".repeat(25))}
            maxHeight={mode() === "edges" ? 180 : undefined}
          />
        </If>
      </View>
    </Window>
  );
});
