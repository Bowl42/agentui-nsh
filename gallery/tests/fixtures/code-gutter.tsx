// Digit boundaries use the entire source count even while only its preview is mounted.
import { mount, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { CodeBlock } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
Promise.all([
  Storage.getItem("count"),
  Storage.getItem("wrap"),
  Storage.getItem("renderer"),
  Storage.getItem("inset"),
]).then(([count, wrap, renderer, inset]) => {
  const n = Number(count ?? 5000);
  mount(() => (
    <Window id="gutter" title="Code gutter">
      <View class={rootClass}>
        <CodeBlock
          testID="code"
          value={Array.from({ length: n }, (_, i) => `const line${i} = "sample";`).join("\n")}
          lineNumbers
          minCodeInset={inset ? Number(inset) : undefined}
          wrap={wrap === "true"}
          lines={Math.min(12, n - 1)}
          maxHeight={300}
          renderer={renderer === "chunks" ? "chunks" : undefined}
        />
      </View>
    </Window>
  ));
});
