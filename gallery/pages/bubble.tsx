// Exercises the bubble wrapper with agentui-inspired variants and sample states.
// agentui's composition (Rust Bubble parts): accessibilityLabel for label, a link's onPress for openWith/onOpen, role for the reactions' image.
import { Bubble, BubbleContent, BubbleGroup, BubbleReactions, Button, Icon } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "bubble",
  title: "Bubble",
  group: "ui",
  render: () => (
    <>
      <Section title="Variants">
        <BubbleGroup>
          {(["default", "secondary", "muted", "tinted", "outline", "destructive", "ghost"] as const).map((variant) => (
            <Bubble variant={variant}>
              <BubbleContent>{`The ${variant} bubble.`}</BubbleContent>
            </Bubble>
          ))}
        </BubbleGroup>
      </Section>
      <Section title="Interactive surfaces">
        <BubbleGroup>
          {(["secondary", "muted", "tinted"] as const).map((variant) => (
            <Bubble variant={variant}>
              <BubbleContent onPress={() => {}} accessibilityLabel={`Open ${variant} bubble`}>
                {`Open ${variant} bubble`}
              </BubbleContent>
            </Bubble>
          ))}
        </BubbleGroup>
      </Section>
      <Section title="Alignment and reactions">
        <BubbleGroup>
          <Bubble variant="muted">
            <BubbleContent>A message aligned to the start.</BubbleContent>
            <BubbleReactions role="image" accessibilityLabel="One reaction">
              <Icon name="Add01" size="xs" />
            </BubbleReactions>
          </Bubble>
          <Bubble variant="secondary" align="end">
            <BubbleContent>A longer reply aligned to the end, wrapping naturally as its content grows.</BubbleContent>
          </Bubble>
        </BubbleGroup>
      </Section>
      <Section title="Actions">
        <Bubble variant="secondary">
          <BubbleContent href="/thread" onPress={() => {}}>
            Open thread
          </BubbleContent>
        </Bubble>
        <Bubble variant="outline">
          <BubbleContent onPress={() => {}} accessibilityLabel="Show example">
            Show example
          </BubbleContent>
          <BubbleReactions>
            <Button size="xs" variant="ghost">
              Reply
            </Button>
          </BubbleReactions>
        </Bubble>
      </Section>
    </>
  ),
};
