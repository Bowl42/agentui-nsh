// Gallery states for the radio-group port; samples are fictional.
import { signal } from "nsh";
import { View } from "nsh";
import { Label, RadioGroup, RadioGroupItem, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "radio-group",
  title: "Radio Group",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Choose one">
          <RadioGroup accessibilityLabel="Plan" value={value()} onValueChange={(e) => value.set(e.value)}>
            <View class="flex-row items-center gap-2">
              <RadioGroupItem testID="radio-basic" id="radio-basic" value="basic" />
              <Label htmlFor="radio-basic">Basic</Label>
            </View>
            <View class="flex-row items-center gap-2">
              <RadioGroupItem testID="radio-pro" id="radio-pro" value="pro" />
              <Label htmlFor="radio-pro">Pro</Label>
            </View>
            <RadioGroupItem value="unavailable" disabled accessibilityLabel="Unavailable" />
            <RadioGroupItem value="invalid" invalid accessibilityLabel="Invalid" />
          </RadioGroup>
          <Text>{`Selected: ${value()}`}</Text>
        </Section>
      </>
    );
  },
};
