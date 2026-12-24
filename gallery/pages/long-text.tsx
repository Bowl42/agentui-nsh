// Gallery states for long-text, using made-up sample content.
import { signal } from "nsh";
import { LongText, LongRun } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
function Example() {
  const text = signal("sample".repeat(200));
  return (
    <>
      <Section title="Normal text">
        <LongText>Sample text with spaces is shown as written.</LongText>
      </Section>
      <Section title="Long unbroken run">
        <LongText>{`Sample prefix ${text()} sample suffix.`}</LongText>
        <Button variant="outline" onPress={() => text.set(text() + "sample".repeat(100))}>
          Stream more
        </Button>
      </Section>
      <Section title="Plain preview">
        <LongRun text={"sample".repeat(200)} plain />
      </Section>
    </>
  );
}
export const page: Page = { id: "long-text", title: "Long text", group: "components", render: () => <Example /> };
