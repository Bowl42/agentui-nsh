// Exercises the opt-in TSX code rows, retaining source line numbers beside wrapped and interactive content.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Link } from "nsh/base";
import { CodeBlock, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const activated = signal(false);
const narrowClass = "w-80";
const value = Array.from(
  { length: 40 },
  (_, i) => `line ${i + 1} contains a long made-up acme sample that wraps onto several visual lines`,
).join("\n");
mount(() => (
  <Window id="code-lines" title="Code rows">
    <View class={rootClass}>
      <View class={narrowClass}>
        <CodeBlock testID="wrapped" renderer="lines" value={value} wrap lineNumbers showHeader={false} />
      </View>
      <If when={activated()}>
        <Text>Link activated</Text>
      </If>
      <CodeBlock
        testID="linked"
        renderer="lines"
        value={Array.from({ length: 30 }, (_, i) => `line ${i + 1}`).join("\n")}
        lineNumbers
        showHeader={false}
        renderLine={(line, index) =>
          index === 20 ? (
            <Link href="#read" openWith="app" onOpen={() => activated.set(true)}>
              <Text>Read sample</Text>
            </Link>
          ) : (
            line
          )
        }
      />
    </View>
  </Window>
));
