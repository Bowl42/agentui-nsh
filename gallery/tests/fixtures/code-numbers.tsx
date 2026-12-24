// Source-line gutters grow for the last number without changing copied code.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4 w-128" };
mount(() => (
  <Window id="main" title="Numbered code" defaultSize={{ width: 700, height: 600 }}>
    <View class={classes.root}>
      <CodeBlock testID="normal" lineNumbers value={"one\ntwo\nthree"} />
      <CodeBlock testID="offset" lineNumbers startLine={42} value={"one\ntwo\nthree"} />
      <CodeBlock testID="long" lineNumbers startLine={9998} value={"one\ntwo\nthree"} />
      <CodeBlock testID="small" size="sm" lineNumbers startLine={9998} value={"one\ntwo\nthree"} />
    </View>
  </Window>
));
