// Exercises the pagination wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { Pagination, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Examples() {
  const current = signal(1);
  return (
    <>
      <Section title="Interactive">
        <Pagination
          testID="pagination-main"
          labels={{ previous: "Previous page", next: "Next page" }}
          page={current()}
          totalPages={12}
          onChange={(e) => current.set(e.page)}
        />
        <Text testID="pagination-current">{`Page ${current()} of 12`}</Text>
      </Section>
      <Section title="Compact">
        <Pagination compact page={current()} totalPages={12} onChange={(e) => current.set(e.page)}>
          <Text>{`${current()} / 12`}</Text>
        </Pagination>
      </Section>
      <Section title="Disabled">
        <Pagination disabled page={3} totalPages={5} />
      </Section>
      <Section title="Single page">
        <Pagination page={1} totalPages={1} />
      </Section>
    </>
  );
}
export const page: Page = { id: "pagination", title: "Pagination", group: "ui", render: Examples };
