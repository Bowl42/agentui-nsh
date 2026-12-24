import { Button, ButtonLink, Icon, IconButton, Spinner } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";

const variants = ["default", "outline", "secondary", "ghost", "destructive", "link"] as const;
const sizes = ["xs", "sm", "default", "lg"] as const;

export const page: Page = {
  id: "button",
  title: "Button",
  group: "ui",
  render: () => (
    <>
      <Section title="Navigation">
        <ButtonLink href="/docs" openWith="app" variant="outline">
          Documentation
        </ButtonLink>
      </Section>
      {variants.map((variant) => (
        <Section title={variant}>
          <Row>
            {sizes.map((size) => (
              <Button variant={variant} size={size}>
                {`Size ${size}`}
              </Button>
            ))}
            <Button variant={variant}>
              <Icon name="Add01" />
              New chat
            </Button>
            <Button variant={variant}>
              Model
              <Icon name="ArrowDown01" />
            </Button>
            <Button variant={variant} disabled>
              Disabled
            </Button>
            <Button variant={variant} disabled>
              <Spinner />
              Saving
            </Button>
            {sizes.map((size) => (
              <IconButton variant={variant} size={size} icon="Copy01" label="Copy" />
            ))}
          </Row>
        </Section>
      ))}
    </>
  ),
};
