// Exercises isolated Markdown reading and native modal focus return.
import { signal } from "nsh";
import { MessageReader, CopyButton } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { type Page } from "../page";
const source =
  "# Summary\n\nacme has a small plan.\n\n## Details\n\nThe acme result keeps its source.\n\n```text\n# This is code, not an outline heading\n```\n\n## Next steps\n\nReview the result.";
export const page: Page = {
  id: "message-reader",
  title: "Message Reader",
  group: "components",
  render: () => {
    const open = signal(false);
    return (
      <>
        <Button onPress={() => open.set(true)}>Read answer</Button>
        <MessageReader
          open={open()}
          onOpenChange={open.set}
          title="Answer"
          description="Assistant · review"
          actions={<CopyButton value={source} />}
        >
          {source}
        </MessageReader>
      </>
    );
  },
};
