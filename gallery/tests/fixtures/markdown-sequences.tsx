// Compares kept and freshly mounted streams and exposes heading semantics.
import { mount, signal, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Text, Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const columnsClass = "flex-row gap-4";
const columnClass = "flex-1 min-w-0";
const source =
  "Acme first paragraph.\n\nA reference[^note].\n\n- first\n- second\n\n```ts\nconst acme = 1\n```\n\n[^note]: Sample source.";
mount(() => {
  const at = signal(0),
    edited = signal(false);
  const value = () => (edited() ? "Replaced acme answer." : source.slice(0, at()));
  return (
    <Window id="sequence" title="Markdown sequence">
      <Scroll class={rootClass}>
        <Markdown testID="headings" headingOffset={2}>
          {"# Title\n\n## Section\n\n### Part\n\n#### Deep\n\n##### Deeper"}
        </Markdown>
        <Button onPress={() => at.set(Math.min(source.length, at() + 9))}>Chunk</Button>
        <Button onPress={() => edited.set(true)}>Replace</Button>
        <Text>{"Length " + at() + "/" + source.length}</Text>
        <View class={columnsClass}>
          <View class={columnClass}>
            <Text>Kept start</Text>
            <Markdown streaming>{value()}</Markdown>
            <Text>Kept end</Text>
          </View>
          <View class={columnClass}>
            <Text>Fresh start</Text>
            <Each of={[value()]} key={(text) => text}>
              {(text) => <Markdown streaming>{text()}</Markdown>}
            </Each>
            <Text>Fresh end</Text>
          </View>
        </View>
      </Scroll>
    </Window>
  );
});
