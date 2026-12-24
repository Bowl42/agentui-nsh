// Native selection and roving action focus are exercised without DOM selection APIs.
import { mount, signal, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { SelectionActions, SelectionAction } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  let region: ViewRef | undefined;
  const focus = signal("");
  return (
    <Window id="main" title="Selection escape">
      <View class="p-12 gap-4">
        <Button
          onPress={() => {
            region?.clearSelection();
            region?.selectAll();
          }}
        >
          Select paragraph
        </Button>
        <SelectionActions
          ref={(ref) => {
            region = ref;
          }}
          actions={
            <>
              <SelectionAction onAction={() => focus.set("Quote")}>Quote</SelectionAction>
              <SelectionAction onAction={() => focus.set("Explain")}>Explain</SelectionAction>
            </>
          }
        >
          <Text>A paragraph to select again.</Text>
        </SelectionActions>
        <Text>{`Focus: ${focus()}`}</Text>
      </View>
    </Window>
  );
});
