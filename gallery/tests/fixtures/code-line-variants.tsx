// Explicit line variants follow agentui's grayscale diff semantics.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-160" };
mount(() => (
  <Window id="main" title="Code line variants" defaultSize={{ width: 800, height: 600 }}>
    <View class={classes.root}>
      <CodeBlock
        testID="variants"
        value={'const line = "default"\nconst line = "added"\nconst line = "removed"\nconst line = "highlighted"'}
        lineNumbers
        lineVariants={["default", "added", "removed", "highlighted"]}
      />
      <CodeBlock
        testID="highlight"
        value={"first\nsecond\nthird\nfourth"}
        lineVariants={["default", "highlighted", "highlighted", "default"]}
      />
      <Text tone="subtle">Subtle ink</Text>
      <Text>Normal ink</Text>
    </View>
  </Window>
));
