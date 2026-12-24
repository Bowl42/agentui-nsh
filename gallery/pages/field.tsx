// Gallery states for the field port; samples are fictional.
import { signal, View } from "nsh";
import {
  Field,
  FieldGroup,
  FieldLabel,
  Label,
  FieldContent,
  FieldDescription,
  FieldError,
  FieldSeparator,
  Input,
  Textarea,
  Select,
  Checkbox,
  Switch,
  Slider,
  RadioGroup,
  RadioGroupItem,
  Text,
} from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "field",
  title: "Field",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="Responsive settings">
          <FieldGroup>
            <Field orientation="responsive">
              <Label htmlFor="field-display-name">Display name</Label>
              <Input id="field-display-name" placeholder="sam" />
            </Field>
            <Field orientation="responsive">
              <FieldContent>
                <Label htmlFor="field-run-notifications">Run notifications</Label>
                <FieldDescription>When a run finishes.</FieldDescription>
              </FieldContent>
              <Switch id="field-run-notifications" />
            </Field>
          </FieldGroup>
        </Section>
        <FieldGroup>
          <Field>
            <Label htmlFor="field-project-name">Project name</Label>
            <Input id="field-project-name" placeholder="acme" />
            <FieldDescription>A name for this project.</FieldDescription>
          </Field>
          <FieldSeparator>Or</FieldSeparator>
          <Field invalid>
            <Label htmlFor="field-email">Email</Label>
            <Input id="field-email" invalid defaultValue="acme" />
            <FieldError errors={[{ message: "Enter an email address." }, { message: "Enter an email address." }]} />
          </Field>
          <Field>
            <Label htmlFor="field-system-prompt">System prompt</Label>
            <Textarea id="field-system-prompt" />
            <FieldDescription>Sent before each message.</FieldDescription>
          </Field>
          <Field>
            {/* agentui's idiom: a Label names the select (htmlFor and its id). */}
            <Label htmlFor="field-model">Model</Label>
            <Select
              id="field-model"
              testID="field-select"
              items={[
                { value: "basic", title: "Basic" },
                { value: "pro", title: "Pro" },
              ]}
              placeholder="Choose a model"
            />
          </Field>
          <Field orientation="horizontal">
            <Checkbox
              testID="field-check"
              id="field-browser"
              checked={checked()}
              onCheckedChange={(e) => checked.set(e.checked)}
            />
            <Label htmlFor="field-browser">Web browser</Label>
          </Field>
          <Field orientation="horizontal">
            <Switch id="field-notifications" checked={checked()} onCheckedChange={(e) => checked.set(e.checked)} />
            <Label htmlFor="field-notifications">Notifications</Label>
          </Field>
          <Field>
            <FieldLabel>Run mode</FieldLabel>
            <RadioGroup
              accessibilityLabel="Run mode"
              value={checked() ? "pro" : "basic"}
              onValueChange={(e) => checked.set(e.value === "pro")}
            >
              <View class="flex-row items-center gap-2">
                <RadioGroupItem id="field-basic" value="basic" />
                <Label htmlFor="field-basic">Basic</Label>
              </View>
              <View class="flex-row items-center gap-2">
                <RadioGroupItem id="field-pro" value="pro" />
                <Label htmlFor="field-pro">Pro</Label>
              </View>
            </RadioGroup>
          </Field>
          <Field>
            <FieldLabel>Temperature</FieldLabel>
            <Slider defaultValue={0.5} min={0} max={1} step={0.1} />
          </Field>
          <Field orientation="horizontal">
            <Label htmlFor="field-project">Project</Label>
            <Input id="field-project" placeholder="acme" />
          </Field>
        </FieldGroup>
      </>
    );
  },
};
