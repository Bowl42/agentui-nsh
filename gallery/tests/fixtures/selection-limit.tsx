// Native selection length boundary, without reconstructing rich document markup.
import { mount, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { SelectionActions, SelectionQuote } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  let region: ViewRef | undefined;
  return (
    <Window id="main" title="Selection length">
      <Button onPress={() => region?.selectAll()}>Select example</Button>
      <SelectionActions
        ref={(ref) => {
          region = ref;
        }}
        maxLength={20}
        actions={
          <SelectionQuote
            onQuote={() => {
              throw new Error("Oversized selection must not be quoted");
            }}
          />
        }
      >
        <Text>This example paragraph is longer than twenty characters.</Text>
      </SelectionActions>
    </Window>
  );
});
