// Source select icons, invalid field and long choices share the native menu.
// agentui's idiom: a Label names the select (htmlFor and the select's id).
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Select, Field, Label, FieldError } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", short: "w-48" };
const choices = [
  { value: "fast", title: "Fast", icon: "Zap" as const },
  { value: "balanced", title: "Balanced", icon: "Robot01" as const },
  { value: "deep", title: "Deep", icon: "AiBrain01" as const },
];
mount(() => (
  <Window id="main" title="Select variants" defaultSize={{ width: 600, height: 400 }}>
    <View class={classes.root}>
      <Select testID="icons" accessibilityLabel="Reasoning" items={choices} defaultValue="balanced" />
      <Field invalid>
        <Label htmlFor="default-model">Default model</Label>
        <Select id="default-model" testID="invalid" invalid items={choices} />
        <FieldError>Choose a model.</FieldError>
      </Field>
      <Select
        testID="long"
        accessibilityLabel="Project"
        class={classes.short}
        items={[
          { value: "short", title: "acme" },
          {
            value: "long",
            title:
              "A project with a long descriptive title that wraps across several lines on a phone without leaving the sheet",
          },
          { value: "path", title: "Archive folder: /unbroken/" + "example".repeat(20) },
        ]}
      />
    </View>
  </Window>
));
