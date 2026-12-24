// Gallery states for the checkbox port; samples are fictional.
import { signal } from "nsh";
import { View } from "nsh";
import { Checkbox, Label, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "checkbox",
  title: "Checkbox",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="States">
          <View class="flex-row items-center gap-2">
            <Checkbox
              testID="check"
              id="checkbox-notifications"
              checked={checked()}
              onCheckedChange={(e) => checked.set(e.checked)}
            />
            <Label htmlFor="checkbox-notifications">Enable notifications</Label>
          </View>
          <Checkbox checked accessibilityLabel="Checked" />
          <Checkbox indeterminate accessibilityLabel="Mixed" />
          <Checkbox disabled accessibilityLabel="Disabled" />
          <Checkbox disabled checked accessibilityLabel="Disabled checked" />
          <Checkbox invalid accessibilityLabel="Invalid" />
          <Text>{`Checked: ${checked()}`}</Text>
        </Section>
      </>
    );
  },
};
