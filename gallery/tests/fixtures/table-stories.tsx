// Editable table story compositions preserve cell semantics and independent row controls.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Table,
  TableHeader,
  TableBody,
  TableRow,
  TableHead,
  TableCell,
  Text,
  Badge,
  IconButton,
  DropdownMenu,
  DropdownMenuItem,
  Select,
  NumberInput,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-6", name: "w-48", value: "w-44", action: "w-32", input: "w-20" };
mount(() => {
  const action = signal(""),
    assignee = signal("sam");
  return (
    <Window id="main" title="Table stories" defaultSize={{ width: 750, height: 650 }}>
      <View class={classes.root}>
        <Table accessibilityLabel="Agent actions">
          <TableHeader>
            <TableRow>
              <TableHead class={classes.name}>
                <Text>Agent</Text>
              </TableHead>
              <TableHead class={classes.value}>
                <Text>Status</Text>
              </TableHead>
              <TableHead class={classes.action}>
                <Text>Actions</Text>
              </TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {["acme", "example"].map((name, index) => (
              <TableRow>
                <TableCell testID={`name-${name}`} class={classes.name}>
                  <Text>{name}</Text>
                </TableCell>
                <TableCell testID={`badge-${name}`} class={classes.value}>
                  <Badge variant={index === 0 ? "success" : "outline"}>{index === 0 ? "Done" : "Pending"}</Badge>
                </TableCell>
                <TableCell testID={`action-cell-${name}`} class={classes.action}>
                  <DropdownMenu
                    trigger={
                      <IconButton
                        testID={`action-${name}`}
                        label={`Actions for ${name}`}
                        icon="MoreHorizontalCircle01"
                        focusStyle={{ opacity: 0.75 }}
                      />
                    }
                  >
                    <DropdownMenuItem onPress={() => action.set(`Edit ${name}`)}>Edit</DropdownMenuItem>
                    <DropdownMenuItem onPress={() => action.set(`Duplicate ${name}`)}>Duplicate</DropdownMenuItem>
                    <DropdownMenuItem variant="destructive">Delete</DropdownMenuItem>
                  </DropdownMenu>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        <Table accessibilityLabel="Assignments">
          <TableBody>
            <TableRow>
              <TableCell class={classes.name}>
                <Text>Summarise thread</Text>
              </TableCell>
              <TableCell class={classes.value}>
                <Select
                  testID="assignee"
                  accessibilityLabel="Assignee for Summarise thread"
                  size="sm"
                  value={assignee()}
                  onChange={(e) => assignee.set(String(e.value))}
                  items={[
                    { value: "sam", title: "sam" },
                    { value: "acme", title: "acme" },
                    { value: "example", title: "example" },
                  ]}
                />
              </TableCell>
              <TableCell class={classes.action}>
                <Text>Done</Text>
              </TableCell>
            </TableRow>
          </TableBody>
        </Table>
        <Table accessibilityLabel="Tool limits">
          <TableBody>
            {[
              { name: "Web search", calls: "5" },
              { name: "Code runner", calls: "2" },
            ].map((row, index) => (
              <TableRow>
                <TableCell class={classes.name}>
                  <Text>{row.name}</Text>
                </TableCell>
                <TableCell class={classes.value}>
                  <NumberInput
                    testID={`calls-${index}`}
                    accessibilityLabel={`Max calls for ${row.name}`}
                    defaultValue={Number(row.calls)}
                    min={0}
                    class={classes.input}
                  />
                </TableCell>
                <TableCell class={classes.action}>
                  <Text>Per run</Text>
                </TableCell>
              </TableRow>
            ))}
          </TableBody>
        </Table>
        <Text>Action: {action()}</Text>
        <Text>Assigned: {assignee()}</Text>
      </View>
    </Window>
  );
});
