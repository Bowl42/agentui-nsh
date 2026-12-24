// Source textarea stories: keyboard entry, label/help associations and disabled state.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Field, FieldLabel, FieldDescription, Textarea, Label } from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4" };
mount(() => (
  <Window id="main" title="Textarea stories" defaultSize={{ width: 640, height: 480 }}>
    <View class={classes.root}>
      <Field>
        <Label htmlFor="textarea-message">Message</Label>
        <Textarea id="textarea-message" testID="message" focusStyle={{ opacity: 0.75 }} />
      </Field>
      <Field>
        <Label htmlFor="textarea-system-prompt">System prompt</Label>
        <Textarea id="textarea-system-prompt" />
        <FieldDescription>Sent before every message.</FieldDescription>
      </Field>
      <Textarea disabled accessibilityLabel="Disabled message" />
    </View>
  </Window>
));
