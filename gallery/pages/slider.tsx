// Gallery states for the slider port; samples are fictional.
import { signal } from "nsh";
import { Slider } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "slider",
  title: "Slider",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Single value">
          <Slider testID="slider" defaultValue={40} accessibilityLabel="Volume" />
        </Section>
        <Section title="Range">
          <Slider defaultValue={[20, 80]} accessibilityLabel="Maximum" startAccessibilityLabel="Minimum" />
        </Section>
        <Section title="Disabled">
          <Slider disabled defaultValue={40} accessibilityLabel="Disabled volume" />
        </Section>
        <Section title="Vertical">
          <Slider orientation="vertical" defaultValue={60} accessibilityLabel="Vertical volume" />
        </Section>
      </>
    );
  },
};
