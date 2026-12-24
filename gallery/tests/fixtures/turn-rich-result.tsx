// Nested subagent result keeps rich paragraphs mounted while its six-line disclosure bounds layout.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, AgentTurnResult } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4";
const paragraphs = Array.from(
  { length: 8 },
  (_, i) =>
    `Finding ${i + 1}. The acme build checks each asset and records its measured duration before the next step.`,
);
const lastMounted = signal(false);
mount(() => (
  <Window id="main" title="Subagent report">
    <View class={rootClass}>
      <Text>{lastMounted() ? "All paragraphs mounted" : "Mounting report"}</Text>
      <AgentTurn
        id="outer"
        status="done"
        defaultFolds={{ "outer:work": true, agent: true }}
        parts={[
          {
            type: "tool",
            id: "agent",
            kind: "agent",
            status: "done",
            title: "Explored the build",
            outcome: "2 steps",
            details: (
              <AgentTurn
                id="nested"
                status="done"
                parts={[
                  { type: "tool", id: "read", kind: "read", path: "scripts/build.ts", status: "done" },
                  {
                    type: "tool",
                    id: "command",
                    kind: "command",
                    command: "acme build --profile",
                    status: "done",
                    output: "Checked assets",
                  },
                  {
                    type: "content",
                    id: "result",
                    content: (
                      <View testID="result">
                        <AgentTurnResult>
                          {paragraphs.map((line, i) => (
                            <Text
                              testID={`paragraph-${i}`}
                              onLayout={() => {
                                if (i === 7) lastMounted.set(true);
                              }}
                            >
                              {line}
                            </Text>
                          ))}
                        </AgentTurnResult>
                      </View>
                    ),
                  },
                ]}
              />
            ),
          },
        ]}
      />
    </View>
  </Window>
));
