// Gallery states for message-scroller-load-earlier, using made-up sample content.
import { MessageScrollerLoadEarlier } from "agentui-nsh";
import { Row, Section, type Page } from "../page";
export const page: Page = {
  id: "message-scroller-load-earlier",
  title: "Load earlier messages",
  group: "components",
  render: () => (
    <>
      <Section title="At start">
        <Row>
          <MessageScrollerLoadEarlier atStart />
        </Row>
      </Section>
      <Section title="Loading prevents another request">
        <Row>
          <MessageScrollerLoadEarlier atStart loading />
        </Row>
      </Section>
      <Section title="Hidden while away from start">
        <MessageScrollerLoadEarlier atStart={false} testID="hidden-history" />
      </Section>
    </>
  ),
};
