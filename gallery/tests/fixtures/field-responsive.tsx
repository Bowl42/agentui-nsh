// Source responsive fields at container widths independent of the window and platform.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Field,
  FieldGroup,
  FieldLabel,
  FieldContent,
  FieldDescription,
  FieldError,
  Input,
  Switch,
  Select,
  Button,
} from "agentui-nsh/ui";
const classes = { root: "flex-1 bg-background p-4", actions: "flex-row gap-2" };
mount(() => {
  const width = signal(320);
  return (
    <Window id="responsive" title="Responsive fields">
      <View class={classes.root}>
        <View class={classes.actions}>
          {[320, 448, 768].map((size) => (
            <Button onPress={() => width.set(size)}>{String(size)}</Button>
          ))}
        </View>
        <View style={{ width: width() }}>
          <FieldGroup testID="fields">
            <Field orientation="responsive">
              <FieldLabel>Display name</FieldLabel>
              <Input testID="name" placeholder="sam" />
            </Field>
            <Field orientation="responsive" invalid>
              <FieldLabel>Email</FieldLabel>
              <Input testID="email" invalid defaultValue="sam@" />
              <FieldError>Enter a whole address.</FieldError>
            </Field>
            <Field orientation="responsive">
              <FieldLabel>Theme</FieldLabel>
              <Select testID="theme" items={[{ value: "system", title: "System" }]} defaultValue="system" />
            </Field>
            <Field orientation="responsive">
              <FieldContent>
                <FieldLabel>Notifications</FieldLabel>
                <FieldDescription>When a run finishes.</FieldDescription>
              </FieldContent>
              <Switch testID="notify" />
            </Field>
          </FieldGroup>
        </View>
      </View>
    </Window>
  );
});
