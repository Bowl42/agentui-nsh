// Collapsing from the sticky header returns the start of the code to the reading viewport.
import { mount, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock, Text } from "agentui-nsh/ui";
const classes = {
  canvas: "flex-1 bg-background",
  scroll: "h-96 w-full max-w-160 border border-border",
  root: "p-4 gap-4",
};
mount(() => (
  <Window id="main" title="Scrolled code" defaultSize={{ width: 800, height: 700 }}>
    <View class={classes.canvas}>
      <Scroll testID="scroller" class={classes.scroll}>
        <View class={classes.root}>
          <Text>The script builds acme.</Text>
          <CodeBlock
            testID="fold"
            defaultOpen
            value={Array.from({ length: 30 }, (_, i) => `line ${i + 1}`).join("\n")}
          />
          <Text>Run it after editing.</Text>
        </View>
      </Scroll>
    </View>
  </Window>
));
