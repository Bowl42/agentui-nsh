// Gallery states for copy-button, using made-up sample content.
import { signal } from "nsh";
import { CopyButton, type CopyData } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { Row, Section, type Page } from "../page";
const tableData: readonly CopyData[] = [
  { type: "text/plain", data: async () => new Blob(["| Name |\n| --- |\n| acme |"], { type: "text/plain" }) },
  {
    type: "text/html",
    data: async () => new Blob(["<table><tr><th>Name</th></tr><tr><td>acme</td></tr></table>"], { type: "text/html" }),
  },
];
function Example() {
  const value = signal("Sample text to copy.");
  return (
    <>
      <Section title="Icon, label and disabled">
        <Row>
          <CopyButton value="acme" />
          <CopyButton value="acme" showLabel />
          <CopyButton value="acme" disabled />
          <CopyButton
            value="acme"
            showLabel
            labels={{ copy: "Copy source", copied: "Source copied", failed: "Copy failed" }}
          />
        </Row>
      </Section>
      <Section title="Table in two formats">
        <CopyButton
          testID="copy-table"
          value={tableData}
          showLabel
          labels={{ copy: "Copy table", copied: "Table copied" }}
        />
      </Section>
      <Section title="Value changes after copying">
        <Row>
          <CopyButton testID="copy-value" value={value()} showLabel />
          <Button testID="change-value" variant="outline" onPress={() => value.set(value() + " More output.")}>
            Change value
          </Button>
        </Row>
      </Section>
    </>
  );
}
export const page: Page = { id: "copy-button", title: "Copy button", group: "components", render: () => <Example /> };
