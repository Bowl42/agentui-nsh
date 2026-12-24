// Long controlled drafts exercise native writing, Markdown preview and retained streaming state.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const initial = [
  "## Release notes",
  "",
  "A sample release.",
  "",
  "### Upgrade",
  "",
  "Run the tests.",
  "",
  "- First item",
  "- Second item",
  "",
  "Done.",
].join("\n");
mount(() => {
  const value = signal<ComposerValue>([initial]);
  const stops = signal(0);
  const offset = signal(0);
  return (
    <Window id="main" title="Expanded draft">
      <View class="flex-1 p-4 gap-2">
        <View class="flex-row gap-2">
          <Button onPress={() => value.set([Array(12).fill("帮我把这个函数改一下").join("\n")])}>Chinese draft</Button>
          <Button onPress={() => offset.set(2)}>Nest headings</Button>
        </View>
        <Text>{`Stops: ${stops()}`}</Text>
        <Composer
          value={value()}
          onValueChange={value.set}
          status="running"
          followUps
          onStop={() => stops.set(stops() + 1)}
          onSubmit={() => value.set([])}
          previewProps={{ headingOffset: offset() }}
        />
      </View>
    </Window>
  );
});
