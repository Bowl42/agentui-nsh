// Exercises the table wrapper with agentui-inspired variants and sample states.
import { Table, TableHeader, TableBody, TableRow, TableHead, TableCell, TableFooter, TableCaption, Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
export const page: Page = {
  id: "table",
  title: "Table",
  group: "ui",
  render: () => (
    <Section title="Rows, selection and totals">
      <Table accessibilityLabel="Example projects">
        <TableHeader>
          <TableRow>
            <TableHead class="w-48">
              <Text weight="medium">Project</Text>
            </TableHead>
            <TableHead class="w-32">
              <Text weight="medium">Status</Text>
            </TableHead>
            <TableHead class="w-32">
              <Text weight="medium">Items</Text>
            </TableHead>
          </TableRow>
        </TableHeader>
        <TableBody>
          {["acme", "example", "app"].map((name, i) => (
            <TableRow selected={i === 1} last={i === 2}>
              <TableCell class="w-48">
                <Text>{name}</Text>
              </TableCell>
              <TableCell class="w-32">
                <Text>{i === 1 ? "Selected" : "Ready"}</Text>
              </TableCell>
              <TableCell class="w-32">
                <Text mono>{String(i + 1)}</Text>
              </TableCell>
            </TableRow>
          ))}
        </TableBody>
        <TableFooter>
          <TableRow last>
            <TableCell class="w-80">
              <Text weight="medium">Total</Text>
            </TableCell>
            <TableCell class="w-32">
              <Text mono>6</Text>
            </TableCell>
          </TableRow>
        </TableFooter>
        <TableCaption>
          <Text tone="muted">Made-up projects for this example.</Text>
        </TableCaption>
      </Table>
    </Section>
  ),
};
