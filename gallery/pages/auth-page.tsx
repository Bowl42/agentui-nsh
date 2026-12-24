// Auth shell fixture leaves validation and submission with the caller.
import { signal } from "nsh";
import { AuthPage } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import { type Page } from "../page";
function Demo() {
  const failed = signal(false);
  return (
    <AuthPage
      title="Sign in"
      description="Use your work email."
      brand={<Text weight="semibold">acme</Text>}
      switchTo={<Button variant="link">Sign up</Button>}
      aside={{ title: "Work together", description: "A place for your team's tasks." }}
      terms={
        <Text size="xs" tone="muted">
          By continuing you agree to the Terms.
        </Text>
      }
    >
      <If when={failed()}>
        <Text role="alert" tone="destructive">
          Check the details and try again.
        </Text>
      </If>
      <Input accessibilityLabel="Email" placeholder="sam@example.com" />
      <Button onPress={() => failed.set(true)}>Continue</Button>
    </AuthPage>
  );
}
export const page: Page = { id: "auth-page", title: "Auth Page", group: "components", render: Demo };
