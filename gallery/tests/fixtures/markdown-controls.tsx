// Exercises native Markdown streaming controls and per-fence wrapping with synthetic source.
import { mount, signal, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
const wide = 'const sample = "' + "A long acme line to wrap. ".repeat(12) + '"';
mount(() => {
  const kind = signal("wrap"),
    running = signal(true);
  return (
    <Window id="markdown-controls" title="Markdown controls">
      <Scroll class={rootClass}>
        <View>
          <Each of={["wrap", "default", "short", "default-short", "streaming", "caret", "rows", "math"]}>
            {(item) => <Button onPress={() => kind.set(item())}>{item()}</Button>}
          </Each>
        </View>
        <Button onPress={() => running.set(false)}>Finish</Button>
        <If when={kind() === "wrap"}>
          <Markdown>{"```ts\n" + wide + "\n```"}</Markdown>
        </If>
        <If when={kind() === "default"}>
          <Markdown codeWrap labels={{ wrap: "Wrap source" }}>
            {"```ts\n" + wide + "\n```"}
          </Markdown>
        </If>
        <If when={kind() === "short"}>
          <Markdown>{"```sh\necho acme\n```\n\n```ts\n" + wide + "\n```"}</Markdown>
        </If>
        <If when={kind() === "default-short"}>
          <Markdown codeWrap>{"```ts\n" + wide + "\n```\n\n```sh\nls\n```"}</Markdown>
        </If>
        <If when={kind() === "streaming"}>
          <Markdown streaming>{"Steps:\n\n- read the file\n- run the tes"}</Markdown>
        </If>
        <If when={kind() === "caret"}>
          <Markdown mode="streaming" isAnimating={running()} caret="block">
            Acme checks passed.
          </Markdown>
        </If>
        <If when={kind() === "rows"}>
          <Markdown streaming>{"Compare them.\n\n| Tier | Pick |\n| --"}</Markdown>
          <Markdown streaming>{"| Tier | Pick |\n| --- | --- |\n| Basic | Yes |\n| Dedicated (many"}</Markdown>
          <Markdown streaming>{"```text\n| a | b |\n| c"}</Markdown>
        </If>
        <If when={kind() === "math"}>
          <Markdown math>{"Energy is $E = mc^2$.\n\n$$\nE = mc^2\n$$\n\nBad:\n\n$$\n\\frac{1}{\n$$"}</Markdown>
        </If>
      </Scroll>
    </Window>
  );
});
