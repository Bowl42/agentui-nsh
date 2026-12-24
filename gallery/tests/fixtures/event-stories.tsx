// Wraps AgentEvent with source outcomes, report tables and a between-turn event.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentEvent, AgentTurn } from "agentui-nsh";
import { Text, Table, TableBody, TableRow, TableCell } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-6 gap-4";
mount(() => (
  <Window id="main" title="Event stories">
    <View class={rootClass}>
      <AgentEvent
        testID="report"
        kind="task"
        title="Acme audit finished"
        meta="38 tools · 4m"
        details={
          <Table>
            <TableBody>
              <TableRow>
                <TableCell>
                  <Text>acme records</Text>
                </TableCell>
                <TableCell>
                  <Text>1204</Text>
                </TableCell>
              </TableRow>
            </TableBody>
          </Table>
        }
      />
      <AgentEvent
        testID="failed"
        kind="task"
        title="Acme audit failed"
        status="failed"
        details={<Text>Sample relation missing</Text>}
      />
      <AgentEvent
        testID="stopped"
        kind="task"
        title="Acme check stopped"
        status="stopped"
        meta="4 tools · 22s"
        time="14:44"
      />
      <AgentEvent testID="wake" kind="wake" title="Check the sample build" time="15:00" />
      <AgentEvent
        testID="labels"
        kind="task"
        source="Sample task"
        title="Check records"
        status="failed"
        labels={{ failed: "Needs review" }}
        time="14:41"
      />
      <View testID="between">
        <AgentTurn
          id="before"
          status="done"
          parts={[{ id: "answer-before", type: "content", content: <Text>Check again later.</Text> }]}
        />
        <AgentEvent testID="between-event" kind="wake" title="Check the sample again" />
        <AgentTurn
          id="after"
          status="done"
          parts={[{ id: "answer-after", type: "content", content: <Text>The sample passed.</Text> }]}
        />
      </View>
    </View>
  </Window>
));
