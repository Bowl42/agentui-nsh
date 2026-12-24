// Shows delayed conversation placeholders and separately sized text-line skeletons.
import { ConversationSkeleton, SkeletonLines } from "agentui-nsh";
import { Section, type Page } from "../page";
export const page: Page = {
  id: "conversation-skeleton",
  title: "Conversation skeleton",
  group: "components",
  render: () => (
    <>
      <Section title="Loading conversation">
        <ConversationSkeleton testID="conversation:loading" />
      </Section>
      <Section title="Body lines">
        <SkeletonLines testID="conversation:lines" />
      </Section>
      <Section title="Small lines">
        <SkeletonLines testID="conversation:small" size="sm" widths={["w-1/3", "w-2/3", "w-1/2", "w-1/4"]} />
      </Section>
    </>
  ),
};
