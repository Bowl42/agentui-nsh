// A caller-owned quote source is opened without submitting the draft.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, composerText, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([
      { type: "quote", text: "The build is green.\nAll 42 tests pass.", source: "Answer" },
      "Why?",
    ]),
    opened = signal("");
  return (
    <Window id="main" title="Quote">
      <View class="p-4 gap-4">
        <Composer
          rich
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          onOpenQuote={(quote) => opened.set(quote.source ?? "")}
        />
        <Text>{composerText(value())}</Text>
        <Text>{`Opened: ${opened()}`}</Text>
        <Text>{`Draft: ${JSON.stringify(value())}`}</Text>
      </View>
    </Window>
  );
});
