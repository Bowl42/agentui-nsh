// Gallery states for the switch port; samples are fictional.
import { signal } from "nsh";
import { View } from "nsh";
import { Label, Switch, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "switch",
  title: "Switch",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="Sizes and states">
          <View class="flex-row items-center gap-2">
            <Switch
              testID="switch"
              id="switch-notifications"
              checked={checked()}
              onCheckedChange={(e) => checked.set(e.checked)}
            />
            <Label htmlFor="switch-notifications">Notifications</Label>
          </View>
          <Switch checked accessibilityLabel="On" />
          <Switch size="sm" accessibilityLabel="Small" />
          <Switch size="sm" checked accessibilityLabel="Small on" />
          <Switch disabled accessibilityLabel="Disabled" />
          <Switch invalid accessibilityLabel="Invalid" />
          <Text>{`Checked: ${checked()}`}</Text>
        </Section>
      </>
    );
  },
};
