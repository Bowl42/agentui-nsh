// Native auth shell with app-owned fields; layout stays independent of device idiom.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { AuthPage } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
mount(() => (
  <Window id="main" title="Auth stories">
    <AuthPage
      titlebar
      titlebarHeight={52}
      testID="auth"
      class="flex-1"
      title="Sign in"
      description="Use your work email."
      brand={
        <Text testID="brand" weight="semibold">
          acme
        </Text>
      }
      switchTo={
        <Button testID="switch" variant="link">
          Sign up
        </Button>
      }
      aside={{ title: "Work together", description: "A place for your team's tasks." }}
      terms={<Text>By continuing you agree to the Terms.</Text>}
    >
      <Input accessibilityLabel="Email" placeholder="sam@example.com" />
      <Button>Continue</Button>
    </AuthPage>
  </Window>
));
