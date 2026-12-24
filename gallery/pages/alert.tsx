// Exercises the alert wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { Alert, AlertTitle, AlertDescription, AlertAction, Button } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
function Alerts() {
  const saved = signal(false);
  return (
    <>
      <Section title="Basic">
        <Alert>
          <AlertTitle>Changes saved</AlertTitle>
        </Alert>
        <Alert>
          <AlertDescription>There are no pending changes.</AlertDescription>
        </Alert>
      </Section>
      <Section title="Status">
        {(["default", "destructive", "warning", "success", "info"] as const).map((variant) => (
          <Alert
            variant={variant}
            icon={
              variant === "success" ? "CheckmarkCircle02" : variant === "info" ? "InformationCircle" : "AlertCircle"
            }
          >
            <AlertTitle>{variant}</AlertTitle>
            <AlertDescription>Review the details before continuing.</AlertDescription>
          </Alert>
        ))}
      </Section>
      <Section title="Action">
        <Alert
          role="status"
          variant="warning"
          icon="AlertCircle"
          action={
            <AlertAction>
              <Button size="xs" testID="alert:save" onPress={() => saved.set(true)}>
                Save
              </Button>
            </AlertAction>
          }
        >
          <AlertTitle>{saved() ? "Changes saved" : "Unsaved changes"}</AlertTitle>
          <AlertDescription>Your edits are kept until you save or discard them.</AlertDescription>
        </Alert>
      </Section>
      <Section title="Narrow and long content">
        <Alert
          class="w-64"
          stacked
          icon="InformationCircle"
          action={
            <AlertAction>
              <Button size="sm" disabled>
                Save changes
              </Button>
            </AlertAction>
          }
        >
          <AlertTitle>A longer title wraps without overlapping the actions</AlertTitle>
          <AlertDescription>The action is below the words in this deliberately narrow example.</AlertDescription>
        </Alert>
      </Section>
    </>
  );
}
export const page: Page = { id: "alert", title: "Alert", group: "ui", render: () => <Alerts /> };
