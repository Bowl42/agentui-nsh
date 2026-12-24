// Field labels activate native controls without adding keyboard tab stops.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Field, Label, Input, Textarea, Checkbox, Text } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-80" };
mount(() => {
  const changes = signal(0);
  return (
    <Window id="main" title="Label activation" defaultSize={{ width: 500, height: 650 }}>
      <View class={classes.root}>
        <Field orientation="horizontal">
          <Checkbox testID="terms" id="terms" onCheckedChange={() => changes.set(changes() + 1)} />
          <Label htmlFor="terms">Accept terms and conditions</Label>
        </Field>
        <Field>
          <Label htmlFor="username">Username</Label>
          <Input testID="username" id="username" />
        </Field>
        <Field>
          <Label htmlFor="message">Message</Label>
          <Textarea testID="message" id="message" />
        </Field>
        <Field>
          <Label htmlFor="email">Email</Label>
          <Input testID="email" id="email" />
        </Field>
        <Field>
          <Label htmlFor="disabled">Disabled input</Label>
          <Input testID="disabled" id="disabled" disabled />
        </Field>
        <Field orientation="horizontal">
          <Checkbox testID="disabled-check" id="disabled-check" disabled />
          <Label htmlFor="disabled-check">Disabled checkbox</Label>
        </Field>
        <Text>Changes: {changes()}</Text>
      </View>
    </Window>
  );
});
