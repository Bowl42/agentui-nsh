// Keeps the floating action above a conversation surface and counts native activations.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FloatingButton } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-8";
const surfaceClass = "w-96 h-48 border border-border rounded-(--radius-xl) p-4 items-center justify-between";
mount(() => {
  const count = signal(0);
  return (
    <Window id="floating" title="Floating action">
      <View class={rootClass}>
        <View class={surfaceClass}>
          <Text>The acme cache keeps each image until its content changes.</Text>
          <FloatingButton icon="ArrowDown02" onPress={() => count.set(count() + 1)}>
            Jump to end
          </FloatingButton>
        </View>
        <Text>{`Presses: ${count()}`}</Text>
      </View>
    </Window>
  );
});
