// Field composition stories exercise automatic names/help, horizontal settings and app submit callbacks.
// Every field here is agentui's Field (the Slider is ported).
// agentui's idiom: a FieldSet is named by its FieldLegend (HTML's legend; the TSX `label` is not
// agentui's); a field is
// disabled by its control.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Field,
  FieldGroup,
  FieldSet,
  FieldLegend,
  FieldContent,
  FieldLabel,
  FieldDescription,
  FieldSeparator,
  Input,
  Textarea,
  Switch,
  Slider,
  Button,
  Text,
  Label,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", content: "min-w-40", input: "flex-1" };
mount(() => {
  const stream = signal(true),
    temperature = signal(0.7),
    name = signal(""),
    prompt = signal(""),
    result = signal("");
  return (
    <Window id="main" title="Field stories" defaultSize={{ width: 720, height: 900 }}>
      <View class={classes.root}>
        <Field orientation="horizontal">
          <FieldContent class={classes.content}>
            <Label htmlFor="stream">Stream responses</Label>
            <FieldDescription>Show tokens as they arrive.</FieldDescription>
          </FieldContent>
          <Switch testID="stream" id="stream" checked={stream()} onCheckedChange={(e) => stream.set(e.checked)} />
        </Field>
        <Field orientation="horizontal">
          <FieldContent>
            <Label htmlFor="telemetry">Telemetry</Label>
            <FieldDescription>Managed by your organisation.</FieldDescription>
          </FieldContent>
          <Switch testID="telemetry" id="telemetry" disabled />
        </Field>
        <Field>
          <FieldLabel>Temperature</FieldLabel>
          <Slider
            testID="temperature"
            value={temperature()}
            min={0}
            max={1}
            step={0.1}
            onValueChange={(e) => temperature.set(e.value as number)}
          />
          <FieldDescription>Higher values give more varied answers.</FieldDescription>
        </Field>
        <Text>Temperature: {temperature().toFixed(1)}</Text>
        <Field orientation="horizontal">
          <FieldContent class={classes.content}>
            <Label htmlFor="field-stories-display-name">Display name</Label>
            <FieldDescription>Shown in chats.</FieldDescription>
          </FieldContent>
          <Input id="field-stories-display-name" testID="display" class={classes.input} placeholder="sam" />
        </Field>
        <FieldSet>
          <FieldLegend>New agent</FieldLegend>
          <FieldDescription>Agents run in their own workspace.</FieldDescription>
          <FieldGroup>
            <Field>
              <Label htmlFor="field-stories-name">Name</Label>
              <Input id="field-stories-name" testID="name" value={name()} onValueChange={(e) => name.set(e.value)} />
            </Field>
            <Field>
              <Label htmlFor="field-stories-instructions">Instructions</Label>
              <Textarea
                id="field-stories-instructions"
                testID="instructions"
                value={prompt()}
                onChange={(e) => prompt.set(e.value)}
              />
              <FieldDescription>Sent before each message.</FieldDescription>
            </Field>
          </FieldGroup>
        </FieldSet>
        <FieldSeparator>Or</FieldSeparator>
        <Button variant="outline" onPress={() => result.set("Import requested")}>
          Import from file
        </Button>
        <Field orientation="horizontal">
          <Button onPress={() => result.set(`Created: ${name()} / ${prompt()}`)}>Create</Button>
          <Button variant="outline" onPress={() => result.set("Cancelled")}>
            Cancel
          </Button>
        </Field>
        <Text>{result()}</Text>
      </View>
    </Window>
  );
});
