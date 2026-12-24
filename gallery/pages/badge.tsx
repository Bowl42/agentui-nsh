// Exercises the badge wrapper with agentui-inspired variants and sample states.
import { View } from "nsh";
import { Badge, Icon, Spinner, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "badge",
  title: "Badge",
  group: "ui",
  render: () => (
    <>
      <Section title="Variants">
        <Row>
          {(
            ["default", "secondary", "destructive", "success", "warning", "info", "outline", "ghost", "link"] as const
          ).map((variant) => (
            <Badge variant={variant}>{variant}</Badge>
          ))}
        </Row>
      </Section>
      <Section title="Icons and loading">
        <Row>
          <Badge>
            <Icon name="Add01" size="xs" tone="primary-foreground" />
            New
          </Badge>
          <Badge variant="secondary">
            More
            <Icon name="ArrowDown01" size="xs" tone="secondary-foreground" />
          </Badge>
          <Badge variant="info">
            <Spinner class="size-3" />
            Checking
          </Badge>
          <Badge variant="secondary">
            <View class="size-2 rounded-full bg-success" />8
          </Badge>
        </Row>
      </Section>
      <Section title="Action and long content">
        <Row>
          <Badge onPress={() => {}} accessibilityLabel="Open details">
            Details
          </Badge>
          <Badge disabled onPress={() => {}}>
            Disabled
          </Badge>
          <Badge variant="outline" class="max-w-48">
            A long status description that is truncated
          </Badge>
        </Row>
        <Text tone="muted">Long labels stay on one line.</Text>
      </Section>
    </>
  ),
};
