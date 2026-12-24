// Search reveal must clear the code header in the enclosing reading viewport.
import { mount, Scroll, signal, Storage, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, CodeBlock } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background";
Promise.all([Storage.getItem("wrap"), Storage.getItem("size")]).then(([wrap, size]) =>
  mount(() => {
    const target = signal<number | undefined>(undefined);
    return (
      <Window id="reveal" title="Code reveal inset">
        <View class={rootClass}>
          <Button onPress={() => target.set(2999)}>Find line 3000</Button>
          <Scroll testID="reader" class="flex-1">
            <CodeBlock
              testID="code"
              value={Array.from({ length: 5000 }, (_, i) => `const item${i} = "sample";`).join("\n")}
              lineNumbers
              wrap={wrap === "true"}
              size={size === "sm" ? "sm" : "default"}
              revealLine={target()}
            />
          </Scroll>
        </View>
      </Window>
    );
  }),
);
