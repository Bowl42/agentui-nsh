// Native text selection demonstration; the app receives plain text and its native offsets.
import { signal, type ViewRef } from "nsh";
import { SelectionActions, SelectionQuote, SelectionAction } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Demo() {
  let region: ViewRef | undefined;
  const result = signal("No selection used");
  return (
    <Section title="Select text to quote or explain">
      <Button onPress={() => region?.selectAll()}>Select example</Button>
      <SelectionActions
        ref={(ref) => (region = ref)}
        testID="selection-region"
        actions={
          <>
            <SelectionQuote onQuote={(selection) => result.set(`Quote: ${selection.text}`)} />
            <SelectionAction onAction={(selection) => result.set(`Explain: ${selection.text}`)}>
              Explain
            </SelectionAction>
          </>
        }
      >
        <Text>Select a few words from this example paragraph.</Text>
        <Text>A second paragraph belongs to the same region.</Text>
      </SelectionActions>
      <Text>{result()}</Text>
      <SelectionActions maxLength={8} actions={<SelectionQuote onQuote={(selection) => result.set(selection.text)} />}>
        <Text>Select this longer example to see the length limit.</Text>
      </SelectionActions>
    </Section>
  );
}
export const page: Page = { id: "selection-actions", title: "Selection Actions", group: "components", render: Demo };
