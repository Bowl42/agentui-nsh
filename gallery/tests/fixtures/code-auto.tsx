// Threshold, source copying, measured wrapped gutters and stable scrolling in the automatic code renderer.
import { mount, signal, Storage, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Button, CodeBlock, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-2";
Promise.all([Storage.getItem("count"), Storage.getItem("renderer"), Storage.getItem("wrap")]).then(
  ([count, renderer, wrap]) => {
    mount(() => {
      const value = signal(
        Array.from(
          { length: Number(count ?? 500) },
          (_, i) => `const line${i} = "${i === 2 ? "wrapped sample ".repeat(10) : "quartzneedle"}";`,
        ).join("\n"),
      );
      let region: ViewRef | undefined;
      return (
        <Window id="auto" title="Automatic code">
          <View class={rootClass}>
            <Button onPress={() => value.set(value() + '\nconst appended = "tail";')}>Append line</Button>
            <Button onPress={() => region?.focus()}>Focus code</Button>
            <Text>Outside code</Text>
            <CodeBlock
              testID="code"
              value={value()}
              defaultOpen
              maxHeight={320}
              lineNumbers
              wrap={wrap === "true"}
              language="typescript"
              searchTerms={["quartzneedle"]}
              contentRef={(ref) => {
                region = ref;
              }}
              renderer={renderer === "native" ? "native" : renderer === "chunks" ? "chunks" : undefined}
            />
          </View>
        </Window>
      );
    });
  },
);
