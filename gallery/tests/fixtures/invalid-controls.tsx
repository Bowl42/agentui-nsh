// Invalid native controls inherit Field names and errors; samples are fictional.
// Every field is agentui's (Rust) Field.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Field, FieldLabel, FieldError, Checkbox, Label, InputOTP, NativeSelect, Combobox } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6" };
const items = [
  { value: "shell", title: "Shell" },
  { value: "browser", title: "Browser" },
];
mount(() => (
  <Window id="main" title="Invalid controls" defaultSize={{ width: 560, height: 600 }}>
    <View class={classes.root}>
      <Field invalid orientation="horizontal">
        <Checkbox invalid testID="check" id="terms" />
        <Label htmlFor="terms">Accept terms</Label>
        <FieldError>Accept to continue.</FieldError>
      </Field>
      <Field invalid>
        <FieldLabel>Verification code</FieldLabel>
        <InputOTP invalid testID="otp" length={6} defaultValue="000000" />
        <FieldError>That code has expired.</FieldError>
      </Field>
      <Field invalid>
        <FieldLabel>Model</FieldLabel>
        <NativeSelect invalid testID="select" items={items} />
        <FieldError>Choose a model.</FieldError>
      </Field>
      <Field invalid>
        <FieldLabel>Tool</FieldLabel>
        <Combobox invalid testID="combo" inputTestID="query" items={items} />
        <FieldError>This field is required.</FieldError>
      </Field>
    </View>
  </Window>
));
