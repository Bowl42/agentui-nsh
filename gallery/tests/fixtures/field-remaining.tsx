// Field source variants preserve native names, descriptions and transparent separator words.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Field,
  FieldLabel,
  FieldDescription,
  Input,
  RadioGroup,
  RadioGroupItem,
  Label,
  Text,
  Card,
  CardContent,
  FieldSeparator,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", card: "w-80" };
mount(() => {
  const mode = signal("basic");
  return (
    <Window id="main" title="Field variants" defaultSize={{ width: 600, height: 500 }}>
      <View class={classes.root}>
        <Field>
          <Label htmlFor="field-remaining-project-name">Project name</Label>
          <Input id="field-remaining-project-name" testID="name" />
          <FieldDescription>A name for this project.</FieldDescription>
        </Field>
        <Field>
          <FieldLabel>Run mode</FieldLabel>
          <RadioGroup
            testID="mode"
            accessibilityLabel="Run mode"
            value={mode()}
            onValueChange={(e) => mode.set(e.value)}
          >
            <Each of={["basic", "pro"]}>
              {(value) => (
                <View class="flex-row items-center gap-2">
                  <RadioGroupItem id={`mode-${value()}`} value={value()} />
                  <Label htmlFor={`mode-${value()}`}>{value()}</Label>
                </View>
              )}
            </Each>
          </RadioGroup>
          <FieldDescription>Choose a run mode.</FieldDescription>
        </Field>
        <Card class={classes.card}>
          <CardContent>
            <FieldSeparator testID="rule">Or continue with</FieldSeparator>
          </CardContent>
        </Card>
      </View>
    </Window>
  );
});
