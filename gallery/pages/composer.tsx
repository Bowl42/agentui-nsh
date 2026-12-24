// Demonstrates the native composer core loop with the real permission and model pickers.
import { platform, signal, View } from "nsh";
import {
  Composer,
  ComposerSelect,
  ComposerModePicker,
  ComposerOptionButton,
  EffortSlider,
  ModelPicker,
  type ComposerStatus,
  type ComposerValue,
  composerText,
} from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
const classes = { root: "gap-4", narrow: "w-80 max-w-full", wide: "max-w-192" };
const labels = {
  prompt: "Ask anything",
  model: "Model",
  modelName: "acme",
  askFirst: "Ask first",
  readOnly: "Read only",
  permissions: "Permissions",
  hint: "Enter sends; Shift+Enter adds a line.",
  touchHint: "Return adds a line; tap Send when ready.",
  outside: "Outside",
  sent: "Sent",
  stops: "Stops",
  thinking: "Thinking",
  low: "Low",
  high: "High",
  plan: "Plan",
  edit: "Edit",
};
const permissionItems = [
  { value: "ask", label: labels.askFirst },
  { value: "read", label: labels.readOnly },
];
const modelGroups = [{ id: "acme", label: labels.modelName, models: [{ id: "acme", label: labels.modelName }] }];

export function ComposerDemo(props: { narrow?: boolean; rich?: boolean } = {}) {
  const value = signal<ComposerValue>([]);
  const status = signal<ComposerStatus>("ready");
  const sent = signal("");
  const stops = signal(0);
  const setting = signal("ask");
  const pickerOpen = signal(false);
  const modelOpen = signal(false);
  const model = signal("acme");
  let file = 0;
  return (
    <View class={classes.root}>
      <Text tone="muted">{platform.idiom === "desktop" ? labels.hint : labels.touchHint}</Text>
      <View class={props.narrow && platform.idiom === "desktop" ? classes.narrow : classes.wide}>
        <Composer
          rich={props.rich}
          suggestions={[
            { type: "mention", id: "app", label: "app.ts", trigger: "@" },
            { type: "mention", id: "tests", label: "app.test.ts", trigger: "@" },
          ]}
          value={value()}
          onValueChange={value.set}
          status={status()}
          placeholder={labels.prompt}
          onSubmit={(next) => {
            sent.set(composerText(next));
            value.set([]);
            status.set("running");
          }}
          onStop={() => {
            stops.set(stops() + 1);
            status.set("ready");
          }}
          onAttach={() => {
            file += 1;
            value.set([...value(), { type: "attachment", id: `file-${file}`, name: "notes.txt" }]);
          }}
          popupOpen={pickerOpen() || modelOpen()}
          tools={
            <ComposerSelect
              items={permissionItems}
              value={setting()}
              onValueChange={setting.set}
              title={labels.permissions}
              onOpenChange={pickerOpen.set}
            />
          }
          pinned={
            <ModelPicker
              groups={modelGroups}
              value={model()}
              onValueChange={model.set}
              labels={{ title: labels.model }}
              open={modelOpen()}
              onOpenChange={modelOpen.set}
            />
          }
          toolItems={[
            {
              id: "permissions",
              label: labels.permissions,
              value: permissionItems.find((item) => item.value === setting())?.label,
              content: (
                <ComposerSelect
                  items={permissionItems}
                  value={setting()}
                  onValueChange={setting.set}
                  title={labels.permissions}
                  onOpenChange={pickerOpen.set}
                  field
                />
              ),
            },
          ]}
        />
      </View>
      <Button testID="outside">{labels.outside}</Button>
      <Text>{labels.sent + ": " + sent()}</Text>
      <Text>{labels.stops + ": " + stops()}</Text>
    </View>
  );
}
// All tool controls use the shared pickers; the footer edits the same effort value.
export function ComposerToolsDemo() {
  const value = signal<ComposerValue>([]);
  const mode = signal("ask");
  const effort = signal("low");
  const planning = signal(false);
  return (
    <Composer
      value={value()}
      onValueChange={value.set}
      onSubmit={() => value.set([])}
      oneLine={false}
      placeholder={labels.prompt}
      testID="tools-composer"
      tools={
        <>
          <ComposerModePicker
            modes={permissionItems}
            value={mode()}
            onValueChange={mode.set}
            title={labels.permissions}
            footer={
              <EffortSlider
                efforts={[
                  { value: "low", label: labels.low },
                  { value: "high", label: labels.high },
                ]}
                value={effort()}
                defaultValue="low"
                onValueChange={effort.set}
                label={labels.thinking}
              />
            }
          />
          <ComposerOptionButton onPress={() => planning.set(!planning())}>
            {planning() ? labels.edit : labels.plan}
          </ComposerOptionButton>
        </>
      }
    />
  );
}
export const page: Page = {
  id: "composer",
  title: "Composer",
  group: "components",
  render: () => (
    <View class={classes.root}>
      <Section title="Compact input">
        <ComposerDemo narrow />
      </Section>
      <Section title="Rich input">
        <ComposerDemo rich />
      </Section>
      <Section title="Tool controls">
        <ComposerToolsDemo />
      </Section>
      <Section title="Disabled">
        <Composer
          value={[]}
          onValueChange={() => {}}
          onSubmit={() => {}}
          disabled
          placeholder={labels.prompt}
          testID="disabled-composer"
        />
      </Section>
      <Section title="Error">
        <Composer
          value={["Try again"]}
          onValueChange={() => {}}
          onSubmit={() => {}}
          error="The agent is offline. Try again in a moment."
          testID="error-composer"
        />
      </Section>
    </View>
  ),
};
