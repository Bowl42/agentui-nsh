// Gallery states for the textarea port; samples are fictional.
import { signal } from "nsh";
import { Textarea, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "textarea",
  title: "Textarea",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="Composer">
          <Textarea
            testID="composer"
            accessibilityLabel="Message"
            placeholder="Write a message"
            submitBehavior="submit"
            onSubmit={() => submits.set(submits() + 1)}
            onChange={(e) => value.set(e.value)}
          />
          <Text>{`Submits: ${submits()}`}</Text>
          <Text>{`Characters: ${value().length}`}</Text>
        </Section>
        <Section title="States">
          <Textarea accessibilityLabel="Notes" placeholder="Return inserts a new line" />
          <Textarea invalid accessibilityLabel="Invalid notes" defaultValue="Add a description" />
          <Textarea disabled accessibilityLabel="Disabled notes" placeholder="Unavailable" />
        </Section>
      </>
    );
  },
};
