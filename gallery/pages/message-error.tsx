// Shows every agentui error status, passive countdown, overridden labels and wrapping actions.
import { signal } from "nsh";
import { MessageError } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
const classes = { narrow: "w-80" };
function Examples() {
  const retries = signal(0);
  const actions = signal(0);
  const at = Date.now() + 1000;
  return (
    <>
      <Section title="Passive countdown">
        <MessageError
          title="Rate limited"
          retry={{ at, attempt: 2, attempts: 5 }}
          onRetry={() => retries.set(retries() + 1)}
        />
        <Text>{`Retries ${retries()}`}</Text>
      </Section>
      <Section title="Six statuses">
        <MessageError status="waiting" title="Waiting" retry={{ at: at + 60000, attempt: 2, attempts: 5 }} />
        <MessageError status="retrying" title="Retrying" retry={{ attempt: 3, attempts: 5 }} />
        <MessageError
          status="exhausted"
          title="No attempts left"
          retry={{ attempts: 5 }}
          description="Try again later."
        />
        <MessageError status="failed" title="The model is not available" description="Choose another model." />
        <MessageError status="cancelled" title="Stopped before an answer" />
        <MessageError status="unknown" title="The request timed out" />
      </Section>
      <Section title="Narrow actions">
        <MessageError
          testID="error:narrow"
          class={classes.narrow}
          status="unknown"
          title="The request timed out"
          onRetry={() => retries.set(retries() + 1)}
          action={
            <>
              <Button testID="error:check" size="sm" variant="outline" onPress={() => actions.set(actions() + 1)}>
                Check status
              </Button>
              <Button size="sm" variant="outline" onPress={() => actions.set(actions() + 1)}>
                Send again
              </Button>
            </>
          }
        />
        <Text>{`Actions ${actions()}`}</Text>
      </Section>
      <Section title="Custom labels">
        <MessageError
          status="exhausted"
          title="No result"
          retry={{ attempts: 1 }}
          labels={{ exhausted: (n) => `Stopped after ${n} try`, retryNow: "Try once more" }}
          onRetry={() => retries.set(retries() + 1)}
        />
      </Section>
    </>
  );
}
export const page: Page = {
  id: "message-error",
  title: "Message error",
  group: "components",
  render: () => <Examples />,
};
