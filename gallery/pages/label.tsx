// Gallery states for the label port; samples are fictional.
import { signal } from "nsh";
import { View } from "nsh";
import { Checkbox, Label } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
export const page: Page = {
  id: "label",
  title: "Label",
  group: "ui",
  render: () => {
    const checked = signal(false);
    const submits = signal(0);
    const value = signal("");
    return (
      <>
        <Section title="States">
          <Label>Project name</Label>
          <View class="flex-row items-center gap-2">
            <Checkbox id="label-disabled" disabled />
            <Label htmlFor="label-disabled">Disabled label</Label>
          </View>
        </Section>
      </>
    );
  },
};
