// Displays source code/table contracts and bounded prose without external assets.
import { mount, View, Scroll, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const narrowClass = "w-72";
const rootClass = "flex-1 bg-background p-4 gap-4";
const script = Array.from({ length: 40 }, (_, i) => `const step${i + 1} = await run(${i + 1})`).join("\n");
const table =
  "| Chunk | Before | After |\n| :-- | --: | --: |\n| acme.js | 412 KB | 96 KB |\n| vendor.js | — | 141 KB |\n| pricing.css | 38 KB | 6 KB |";
mount(() => {
  const kind = signal("table"),
    opened = signal("");
  return (
    <Window id="blocks" title="Markdown blocks">
      <Scroll class={rootClass}>
        <Each of={["table", "long", "path", "phone", "finished", "inline"]}>
          {(item) => <Button onPress={() => kind.set(item())}>{item()}</Button>}
        </Each>
        <If when={kind() === "table"}>
          <Markdown testID="table">{table}</Markdown>
        </If>
        <If when={kind() === "long"}>
          <Markdown testID="long" onOpenCode={(value) => opened.set(JSON.stringify(value))}>
            {'```ts title="scripts/build.ts"\n' + script + "\n```"}
          </Markdown>
          <Text>{opened()}</Text>
        </If>
        <If when={kind() === "path"}>
          <View class={narrowClass}>
            <Markdown testID="path">{"acme/app/packages/acme-cache/node_modules/".repeat(6)}</Markdown>
          </View>
        </If>
        <If when={kind() === "inline"}>
          <View class={narrowClass}>
            <Markdown testID="inline-code">{"Use `" + "acme/packages/cache/".repeat(12) + "` here."}</Markdown>
          </View>
        </If>
        <If when={kind() === "phone"}>
          <View class={narrowClass}>
            <Markdown testID="phone">{"A paragraph.\n\n### Detail\n\n- first item\n- second item"}</Markdown>
          </View>
        </If>
        <If when={kind() === "finished"}>
          <Markdown testID="finished" mode="static">
            {"Acme checks passed.\n\nThe release is ready."}
          </Markdown>
        </If>
      </Scroll>
    </Window>
  );
});
