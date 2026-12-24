// Nested native selection regions reject selections owned by their outside parent.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { SelectionActions, SelectionQuote } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const selectingParent = signal(false);
  let outside: ViewRef | undefined, parent: ViewRef | undefined, inside: ViewRef | undefined;
  return (
    <Window id="main" title="Selection boundaries">
      <View class="p-4 gap-4">
        <Button onPress={() => outside?.selectAll()}>Select outside</Button>
        <Button
          onPress={() => {
            selectingParent.set(true);
            requestAnimationFrame(() => parent?.selectAll());
          }}
        >
          Select across boundary
        </Button>
        <Button
          onPress={() => {
            parent?.clearSelection();
            selectingParent.set(false);
            requestAnimationFrame(() => inside?.selectAll());
          }}
        >
          Select inside
        </Button>
        <View selectable={selectingParent()} ref={(ref) => (parent = ref)}>
          <SelectionActions ref={(ref) => (inside = ref)} actions={<SelectionQuote onQuote={() => {}} />}>
            <Text>A registered paragraph.</Text>
          </SelectionActions>
          <View selectable ref={(ref) => (outside = ref)}>
            <Text>Outside the registered paragraph.</Text>
          </View>
        </View>
      </View>
    </Window>
  );
});
