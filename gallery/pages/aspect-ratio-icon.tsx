// Exercises the aspect-ratio-icon wrapper with agentui-inspired variants and sample states.
import { AspectRatioIcon } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "aspect-ratio-icon",
  title: "Aspect ratio icon",
  group: "components",
  render: () => (
    <Section title="Ratios and fallback">
      {["1:1", "16:9", "9/16", "3x2", "auto", 1.78, 0].map((ratio) => (
        <Row>
          <AspectRatioIcon ratio={ratio} />
          <Text>{String(ratio)}</Text>
        </Row>
      ))}
    </Section>
  ),
};
