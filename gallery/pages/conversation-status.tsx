// Every conversation status uses a named grayscale mark.
// agentui's ConversationStatusMark takes its label from the caller (`statusLabels` its default words).
import { ConversationStatusMark, pressing, statusLabels } from "agentui-nsh";
import { type Page, Row } from "../page";
export const page: Page = {
  id: "conversation-status",
  title: "Conversation Status",
  group: "components",
  render: () => (
    <Row>
      <Each of={pressing}>{(status) => <ConversationStatusMark status={status()} label={statusLabels[status()]} />}</Each>
    </Row>
  ),
};
