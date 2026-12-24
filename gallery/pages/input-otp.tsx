// Gallery states for the input-otp port; samples are fictional.
import { signal } from "nsh";
import { InputOTP, Text } from "agentui-nsh/ui";
import { type Page, Row, Section } from "../page";
const items = [
  { value: "acme", title: "acme", group: "Projects" },
  { value: "example", title: "example.com", group: "Projects" },
  { value: "disabled", title: "Unavailable", disabled: true },
];
export const page: Page = {
  id: "input-otp",
  title: "Input Otp",
  group: "ui",
  render: () => {
    const value = signal("");
    const checked = signal(false);
    const other = signal(false);
    return (
      <>
        <Section title="Code">
          <InputOTP
            testID="otp"
            length={6}
            groups={2}
            accessibilityLabel="Verification code"
            onComplete={(e) => value.set(e.value)}
          />
          <Text>{`Complete: ${value()}`}</Text>
        </Section>
        <Section title="States">
          <InputOTP length={6} defaultValue="123" disabled accessibilityLabel="Disabled code" />
          <InputOTP length={4} defaultValue="1234" invalid accessibilityLabel="Invalid code" />
          <InputOTP length={4} masked defaultValue="1234" accessibilityLabel="Masked code" />
        </Section>
      </>
    );
  },
};
