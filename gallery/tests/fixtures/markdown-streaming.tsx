// Exercises native Markdown reparsing with late footnotes and edits before completed blocks.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "agentui-nsh/ui";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const initial = "Acme first paragraph.\n\nSam second paragraph.\n\nA reference[^sample].\n\nTail";
function App() {
  const text = signal(initial);
  return (
    <View class={rootClass}>
      <Button onPress={() => text.set(text() + " grows.")}>Append</Button>
      <Button onPress={() => text.set(text() + "\n\n[^sample]: Acme footnote.")}>Footnote</Button>
      <Button
        onPress={() =>
          text.set(
            text()
              .replace("Acme first paragraph.", "Revised first paragraph.")
              .replace("Acme footnote.", "Revised footnote."),
          )
        }
      >
        Edit earlier
      </Button>
      <Button onPress={() => text.set("Replacement only.")}>Replace</Button>
      <Markdown streaming testID="markdown">
        {text()}
      </Markdown>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Markdown updates">
    <App />
  </Window>
));
