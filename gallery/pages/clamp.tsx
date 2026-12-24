// Gallery states for clamp, using made-up sample content.
import { signal } from "nsh";
import { Clamp, CopyButton } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
const text = Array.from({ length: 14 }, (_, i) => `Line ${i + 1}. Sample text for a longer answer.`).join("\n");
function Example() {
  const open = signal(false);
  return (
    <>
      <Section title="Folded text">
        <Clamp lines={3} actions={<CopyButton value={text} />}>
          {text}
        </Clamp>
      </Section>
      <Section title="Controlled">
        <Button variant="outline" onPress={() => open.set(!open())}>
          Toggle controlled text
        </Button>
        <Clamp lines={2} open={open()} onOpenChange={open.set}>
          {text}
        </Clamp>
      </Section>
      <Section title="Short text">
        <Clamp>A short sample.</Clamp>
      </Section>
    </>
  );
}
export const page: Page = { id: "clamp", title: "Clamp", group: "components", render: () => <Example /> };
