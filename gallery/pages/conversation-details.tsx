// Exercises pinned details, popup details, facts and disabled actions.
import { signal } from "nsh";
import { ConversationDetails, ConversationDetailsSection, ConversationDetailsRow } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "conversation-details",
  title: "Conversation Details",
  group: "components",
  render: () => {
    const clicked = signal(0);
    const details = () => (
      <ConversationDetailsSection title="Project">
        <ConversationDetailsRow plain label="Name">
          acme
        </ConversationDetailsRow>
        <ConversationDetailsRow onPress={() => clicked.set(clicked() + 1)} chevron>
          Files
        </ConversationDetailsRow>
        <ConversationDetailsRow disabled onPress={() => clicked.set(99)}>
          Unavailable
        </ConversationDetailsRow>
      </ConversationDetailsSection>
    );
    return (
      <>
        <Section title="Pinned">
          <ConversationDetails pinned details={details()}>
            <Text>Conversation</Text>
          </ConversationDetails>
        </Section>
        <Section title="Popover">
          <ConversationDetails details={details()} />
        </Section>
        <Text testID="details-clicked">{String(clicked())}</Text>
      </>
    );
  },
};
