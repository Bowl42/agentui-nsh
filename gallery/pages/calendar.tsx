// Exercises the calendar wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { type CalendarValue } from "nsh/base";
import { Calendar, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Examples() {
  const date = signal<CalendarValue>("2026-06-12");
  const range = signal<CalendarValue>(["2026-06-08", "2026-06-19"]);
  return (
    <>
      <Section title="Single date and month/year navigation">
        <Calendar testID="calendar-single" value={date()} onChange={(e) => date.set(e.value)} class="w-64" />
        <Text>{`Selected: ${date()}`}</Text>
      </Section>
      <Section title="Range across two months">
        <Calendar
          range
          numberOfMonths={2}
          value={range()}
          onChangeStart={(e) => range.set(e.value)}
          onChange={(e) => range.set(e.value)}
          class="w-128"
        />
        <Text>{`Range: ${JSON.stringify(range())}`}</Text>
      </Section>
    </>
  );
}
export const page: Page = { id: "calendar", title: "Calendar", group: "ui", render: Examples };
