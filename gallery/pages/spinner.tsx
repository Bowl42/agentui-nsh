// Loading states at standalone, control, field and empty-state scales.
import {
  Spinner,
  Button,
  Badge,
  InputGroup,
  InputGroupInput,
  InputGroupAddon,
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "agentui-nsh/ui";
import { type Page, Section, Row } from "../page";
export const page: Page = {
  id: "spinner",
  title: "Spinner",
  group: "ui",
  render: () => (
    <>
      <Section title="Sizes">
        <Row>
          <Spinner />
          <Spinner class="size-6" accessibilityLabel="Loading files" />
          <Spinner class="size-8" accessibilityLabel="Loading chats" />
        </Row>
      </Section>
      <Section title="Buttons">
        <Row>
          <Button>
            <Spinner />
            Submit
          </Button>
          <Button disabled>
            <Spinner />
            Disabled
          </Button>
          <Button variant="outline" disabled>
            <Spinner />
            Outline
          </Button>
        </Row>
      </Section>
      <Section title="Badges">
        <Row>
          {(["default", "secondary", "destructive", "outline"] as const).map((variant) => (
            <Badge variant={variant}>
              <Spinner class="size-3" />
              Running
            </Badge>
          ))}
        </Row>
      </Section>
      <Section title="Search">
        <InputGroup>
          <InputGroupInput accessibilityLabel="Search tools" />
          <InputGroupAddon align="inline-end">
            <Spinner accessibilityLabel="Searching" />
          </InputGroupAddon>
        </InputGroup>
      </Section>
      <Section title="Empty">
        <Empty class="border border-border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Spinner accessibilityLabel="Processing" />
            </EmptyMedia>
            <EmptyTitle>Processing your request</EmptyTitle>
          </EmptyHeader>
          <Button variant="outline" size="sm">
            Cancel
          </Button>
        </Empty>
      </Section>
    </>
  ),
};
