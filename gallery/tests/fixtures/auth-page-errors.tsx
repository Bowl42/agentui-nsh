// AuthPage with caller-owned validation; a native window replaces the source onboarding portal.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AuthPage } from "agentui-nsh";
import { Button, Field, FieldLabel, FieldError, Input, Text, Label } from "agentui-nsh/ui";
const classes = { page: "flex-1", fields: "gap-6" };
const labels = {
  title: "Auth validation",
  signup: "Create your account",
  signin: "Sign in",
  switch: "Have an account? Sign in",
  email: "Email",
  password: "Password",
  emailError: "Enter an email address.",
  passwordError: "Wrong password",
  aside: "Work together",
  offer: "Max",
  brand: "acme",
};
mount(() => {
  const signup = signal(true),
    email = signal(""),
    password = signal(""),
    error = signal("");
  return (
    <Window id="main" title={labels.title}>
      <AuthPage
        testID="auth"
        class={classes.page}
        title={signup() ? labels.signup : labels.signin}
        brand={<Text>{labels.brand}</Text>}
        switchTo={
          <Button variant="link" onPress={() => signup.set(false)}>
            {labels.switch}
          </Button>
        }
        aside={{ title: labels.aside, children: <Text>{labels.offer}</Text> }}
      >
        <If when={error() === labels.passwordError}>
          <FieldError>{error()}</FieldError>
        </If>
        <View testID="fields" class={classes.fields}>
          <Field>
            <Label htmlFor="auth-page-errors-email">{labels.email}</Label>
            <Input
              id="auth-page-errors-email"
              value={email()}
              onValueChange={(e) => email.set(e.value)}
              invalid={error() === labels.emailError}
            />
            <If when={error() === labels.emailError}>
              <FieldError>{error()}</FieldError>
            </If>
          </Field>
          <Field>
            <Label htmlFor="auth-page-errors-password">{labels.password}</Label>
            <Input
              id="auth-page-errors-password"
              testID="password"
              type="password"
              value={password()}
              onValueChange={(e) => password.set(e.value)}
            />
          </Field>
          <Button onPress={() => error.set(email().includes("@") ? labels.passwordError : labels.emailError)}>
            {labels.signin}
          </Button>
        </View>
      </AuthPage>
    </Window>
  );
});
