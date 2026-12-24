// Exercises the avatar wrapper with agentui-inspired variants and sample states.
import { Avatar, AvatarBadge, AvatarFallback, AvatarGroup, AvatarGroupCount } from "agentui-nsh/ui";
import { Row, Section, type Page } from "../page";
export const page: Page = {
  id: "avatar",
  title: "Avatar",
  group: "ui",
  render: () => (
    <>
      <Section title="Sizes and fallback">
        <Row>
          {(["sm", "default", "lg"] as const).map((size) => (
            <Avatar name="sam" size={size} />
          ))}
          <Avatar name="acme" fallback={<AvatarFallback>AC</AvatarFallback>} />
          <Avatar
            name="Unavailable image"
            src="data:image/png;base64,invalid"
            fallback={<AvatarFallback>AC</AvatarFallback>}
          />
        </Row>
      </Section>
      <Section title="Status">
        <Row>
          {(["default", "success", "warning", "info", "destructive"] as const).map((variant) => (
            <Avatar name="sam" size="lg" accessibilityLabel={`sam, ${variant}`}>
              <AvatarBadge variant={variant} />
            </Avatar>
          ))}
        </Row>
      </Section>
      <Section title="Groups">
        {(["sm", "default", "lg"] as const).map((size) => (
          <AvatarGroup
            limit={3}
            total={6}
            accessibilityLabel="Team members"
            overflow={
              <AvatarGroupCount size={size} label="3 more members">
                +3
              </AvatarGroupCount>
            }
          >
            <Avatar size={size} name="sam" />
            <Avatar size={size} name="acme" />
            <Avatar size={size} name="example" />
          </AvatarGroup>
        ))}
      </Section>
    </>
  ),
};
