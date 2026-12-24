// Exercises the accordion wrapper with agentui-inspired variants and sample states.
import { Accordion, AccordionItem, AccordionTrigger, AccordionContent, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Example(props: { multiple?: boolean; bordered?: boolean; defaultValue?: string[] }) {
  return (
    <Accordion
      multiple={props.multiple}
      defaultValue={props.defaultValue}
      class={`w-96 ${props.bordered ? "gap-2" : ""}`}
    >
      <AccordionItem value="overview" bordered={props.bordered}>
        <AccordionTrigger testID={!props.multiple && !props.bordered ? "accordion-overview" : undefined}>
          <Text weight="medium">Overview</Text>
        </AccordionTrigger>
        <AccordionContent accessibilityLabel="Overview">
          <Text>Reusable patterns for acme.</Text>
        </AccordionContent>
      </AccordionItem>
      <AccordionItem value="details" bordered={props.bordered}>
        <AccordionTrigger testID={!props.multiple && !props.bordered ? "accordion-details" : undefined}>
          <Text weight="medium">Details</Text>
        </AccordionTrigger>
        <AccordionContent accessibilityLabel="Details">
          <Text>Content remains readable when the section expands.</Text>
        </AccordionContent>
      </AccordionItem>
      <AccordionItem value="disabled" disabled last bordered={props.bordered}>
        <AccordionTrigger>
          <Text weight="medium">Unavailable section</Text>
        </AccordionTrigger>
        <AccordionContent>
          <Text>This section is disabled.</Text>
        </AccordionContent>
      </AccordionItem>
    </Accordion>
  );
}
export const page: Page = {
  id: "accordion",
  title: "Accordion",
  group: "ui",
  render: () => (
    <>
      <Section title="Single expansion">
        <Example />
      </Section>
      <Section title="Multiple, initially open">
        <Example multiple defaultValue={["overview", "details"]} />
      </Section>
      <Section title="Bordered">
        <Example bordered />
      </Section>
    </>
  ),
};
