// The surrounding column widens once visual code lines fold, exercising stable layout feedback.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock, Text, Button } from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-4 gap-4", narrow: "w-75", wide: "w-85" };
const source = [
  ...Array.from({ length: 11 }, (_, i) => `step ${i + 1}`),
  "ship the build when every check passes now.",
].join("\n");
mount(() => {
  const folded = signal(false),
    changes = signal(0),
    short = signal(false);
  return (
    <Window id="steady" title="Steady code fold">
      <View class={classes.root}>
        <View testID="column" class={folded() ? classes.wide : classes.narrow}>
          <CodeBlock
            renderer="lines"
            testID="steady"
            value={short() ? "short" : source}
            wrap
            showHeader={false}
            onFoldChange={(next) => {
              if (next !== folded()) {
                folded.set(next);
                changes.set(changes() + 1);
              }
            }}
          />
        </View>
        <Text>{`Fold changes ${changes()}`}</Text>
        <Button onPress={() => short.set(true)}>Replace with short code</Button>
      </View>
    </Window>
  );
});
