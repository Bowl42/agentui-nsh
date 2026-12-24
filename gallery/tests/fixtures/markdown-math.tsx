// Uses native formula rendering with readable fallback for malformed and unfinished TeX.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const done = signal(false);
  return (
    <Window id="math" title="Formula rendering">
      <View class={rootClass}>
        <Markdown testID="inline" math>
          Energy is $E = mc^2$.
        </Markdown>
        <Markdown testID="block" math>
          {"$$\n\\int_0^1 \\frac{x^2}{2}\\,dx\n$$"}
        </Markdown>
        <Markdown testID="failed" math>
          {"Formula:\n\n$$\n\\frac{1}{\n$$"}
        </Markdown>
        <Button onPress={() => done.set(true)}>Complete formula</Button>
        <Markdown testID="streamed" math streaming>
          {"Area:\n\n$$\n\\int_0^1 x^2" + (done() ? "\n$$" : "")}
        </Markdown>
      </View>
    </Window>
  );
});
