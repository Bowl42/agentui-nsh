// Exercises native table exports, empty state and Markdown table actions.
import { signal } from "nsh";
import { TablePreview, Markdown, SearchHighlight } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "table-preview",
  title: "Table Preview",
  group: "components",
  render: () => {
    const saved = signal("");
    return (
      <>
        <Section title="Table actions">
          <TablePreview
            title="Inventory"
            columns={["Name", "Count"]}
            rows={[
              ["acme", "1,204"],
              ["sam", "9%"],
              ["—", "—"],
            ]}
            onDownload={(file) => saved.set(file.name)}
            renderCell={(v) => <SearchHighlight terms={["acme"]}>{v}</SearchHighlight>}
          />
          <Text testID="saved-table">{saved()}</Text>
        </Section>
        <Section title="Markdown table">
          <Markdown testID="markdown-table">{"| Name | Count |\n| --- | --- |\n| acme | 12 |\n| sam | 4 |"}</Markdown>
        </Section>
        <Section title="Empty">
          <TablePreview columns={["Name"]} rows={[]} />
        </Section>
      </>
    );
  },
};
