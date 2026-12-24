// Exercises the empty wrapper with agentui-inspired variants and sample states.
import {
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  EmptyDescription,
  EmptyContent,
  Icon,
  Button,
} from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "empty",
  title: "Empty",
  group: "ui",
  render: () => (
    <>
      <Section title="No results">
        <Empty class="border border-border">
          <EmptyHeader>
            <EmptyMedia variant="icon">
              <Icon name="Search01" />
            </EmptyMedia>
            <EmptyTitle>No results</EmptyTitle>
            <EmptyDescription>Try another search to find an example.</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button variant="outline">Clear search</Button>
          </EmptyContent>
        </Empty>
      </Section>
      <Section title="First use">
        <Empty class="bg-muted">
          <EmptyHeader>
            <EmptyTitle>No items yet</EmptyTitle>
            <EmptyDescription>Add your first example to get started.</EmptyDescription>
          </EmptyHeader>
          <EmptyContent>
            <Button>
              <Icon name="Add01" />
              Add item
            </Button>
          </EmptyContent>
        </Empty>
      </Section>
    </>
  ),
};
