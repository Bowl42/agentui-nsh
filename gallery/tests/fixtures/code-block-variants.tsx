// Code source stories: copying is value-scoped; actions, compact output and folding remain native.
import { mount, signal, View, Clipboard } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock, Button, Toggle, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", modes: "flex-row flex-wrap gap-2", stack: "gap-4", narrow: "w-72" };
const source = "build acme\nFinished.";
const many = Array.from({ length: 30 }, (_, i) => `line ${i + 1}`).join("\n");
mount(() => {
  const mode = signal("Header"),
    value = signal(source),
    wrap = signal(false),
    count = signal(500);
  const originalWrite = Clipboard.writeText;
  let finish: () => void = () => {};
  const choose = (next: string) => {
    Clipboard.writeText = originalWrite;
    if (next === "Refused") Clipboard.writeText = async () => "failed";
    if (next === "Unavailable") Clipboard.writeText = undefined as unknown as typeof originalWrite;
    if (next === "Late")
      Clipboard.writeText = () =>
        new Promise((resolve) => {
          finish = () => resolve("written");
        });
    mode.set(next);
  };
  return (
    <Window id="main" title="Code block variants" defaultSize={{ width: 750, height: 850 }}>
      <View class={classes.root}>
        <If when={["Header", "Copy words", "Changed", "Refused", "Unavailable", "Late"].includes(mode())}>
          <CodeBlock
            testID="sample"
            title="Terminal"
            value={value()}
            copyLabels={
              mode() === "Copy words"
                ? { copy: "Copy output", copied: "Output copied", failed: "Copy failed" }
                : undefined
            }
          />
          <If when={mode() === "Changed" || mode() === "Late"}>
            <Button onPress={() => value.set(value() + "\nMore output.")}>More output</Button>
          </If>
          <If when={mode() === "Late"}>
            <Button onPress={() => finish()}>Finish copy</Button>
          </If>
        </If>
        <If when={mode() === "Small" || mode() === "Destructive"}>
          <View class={classes.stack}>
            <CodeBlock
              testID="normal"
              size={mode() === "Small" ? "sm" : undefined}
              value="Normal output"
              title="Normal"
            />
            <CodeBlock
              testID="error"
              size={mode() === "Small" ? "sm" : undefined}
              value="Failed output"
              title="Failure"
              variant="destructive"
            />
          </View>
        </If>
        <If when={mode() === "Empty"}>
          <CodeBlock testID="empty" value="" />
        </If>
        <If when={mode() === "Actions"}>
          <CodeBlock
            testID="actions"
            class={classes.narrow}
            title="example.ts"
            value={"const result = " + "sample ".repeat(35)}
            wrap={wrap()}
            actions={
              <Toggle
                size="sm"
                accessibilityLabel="Wrap lines"
                focusStyle={{ opacity: 0.75 }}
                pressed={wrap()}
                onPressedChange={(e) => wrap.set(e.pressed)}
              >
                Wrap
              </Toggle>
            }
          />
        </If>
        <If when={mode() === "Fold words"}>
          <CodeBlock
            testID="fold"
            value={many}
            lines={12}
            labels={{
              more: "Expand output",
              less: "Fold output",
              lines: (n) => `${n} rows`,
              collapse: "Collapse output",
            }}
          />
        </If>
        <If when={mode() === "Short"}>
          <CodeBlock
            testID="short"
            value={Array.from({ length: 12 }, (_, i) => `short ${i + 1}`).join("\n")}
            lines={12}
          />
        </If>
        <If when={mode() === "Streaming"}>
          <View class={classes.stack}>
            <Button onPress={() => count.set(count() + 1)}>Add a line</Button>
            <CodeBlock
              testID="stream"
              value={Array.from({ length: count() }, (_, i) => `stream ${i + 1}`).join("\n")}
              lines={12}
            />
          </View>
        </If>
        <View class={classes.modes}>
          {[
            "Header",
            "Copy words",
            "Changed",
            "Refused",
            "Unavailable",
            "Late",
            "Small",
            "Destructive",
            "Empty",
            "Actions",
            "Fold words",
            "Short",
            "Streaming",
          ].map((name) => (
            <Button size="sm" variant="outline" onPress={() => choose(name)}>
              {name}
            </Button>
          ))}
        </View>
        <Text>End of examples</Text>
      </View>
    </Window>
  );
});
