// Gallery states for search-highlight, using made-up sample content.
import { SearchHighlight } from "agentui-nsh";
import { Section, type Page } from "../page";
export const page: Page = {
  id: "search-highlight",
  title: "Search highlight",
  group: "components",
  render: () => (
    <>
      <Section title="Matches and current result">
        <SearchHighlight terms={["sample"]} current={1}>
          A sample answer with another Sample and a final SAMPLE.
        </SearchHighlight>
      </Section>
      <Section title="Unicode normalization">
        <SearchHighlight terms={["acme", "café"]}>ＡＣＭＥ and acme; café and café.</SearchHighlight>
      </Section>
      <Section title="Literal punctuation">
        <SearchHighlight terms={["[sample]", "a+b"]}>
          Find [sample] or a+b without interpreting regular expressions.
        </SearchHighlight>
      </Section>
    </>
  ),
};
