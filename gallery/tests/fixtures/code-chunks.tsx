// Exercises bounded code materialization with source-owned copying and search-driven chunk reveal.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, CodeBlock } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-3";
const source = Array.from({ length: 20000 }, (_, i) => `const item${i} = "sample";`).join("\n");
mount(() => {
  const value = signal(source),
    line = signal<number | undefined>(undefined);
  return (
    <Window id="chunks" title="Bounded code">
      <View class={rootClass}>
        <Button onPress={() => value.set(value() + '\nconst final = "tail";')}>Append</Button>
        <Button onPress={() => line.set(value().slice(0, value().indexOf("const item19968")).split("\n").length - 1)}>
          Find late line
        </Button>
        <Button
          onPress={() => {
            value.set('const replacement = "changed";');
            line.set(0);
          }}
        >
          Replace source
        </Button>
        <CodeBlock
          testID="code"
          renderer="chunks"
          value={value()}
          language="typescript"
          lineNumbers
          maxHeight={360}
          revealLine={line()}
        />
      </View>
    </Window>
  );
});
