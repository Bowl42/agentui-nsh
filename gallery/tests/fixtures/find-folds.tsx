// Search owns the index; the host reveals folded work and clamped text before scrolling.
import { mount, signal, View, Scroll, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Clamp, ConversationFind } from "agentui-nsh";
import { Collapsible, CollapsibleTrigger, CollapsibleContent, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-3",
  viewportClass = "h-64",
  rowClass = "p-2 shrink-0";
const prose = Array.from({ length: 12 }, () => "An ordinary line.").join("\n") + "\namberneedle";
const items = [
  { id: "work", text: "quartzneedle" },
  ...Array.from({ length: 10 }, (_, i) => ({ id: `filler-${i}`, text: "An ordinary message" })),
  { id: "clamp", text: prose },
];
function App() {
  const work = signal(false),
    step = signal(false),
    run = signal(false),
    clamped = signal(false);
  const targets = new Map<string, ViewRef>();
  return (
    <View class={rootClass}>
      <ConversationFind
        items={items}
        defaultOpen
        onReveal={async (m) => {
          if (m.id === "work") {
            work.set(true);
            step.set(true);
            run.set(true);
          } else if (m.id === "clamp") clamped.set(true);
          await new Promise<void>((resolve) => requestAnimationFrame(() => resolve()));
          const target = targets.get(m.id);
          if (await target?.measure()) target?.reveal({ animated: false });
        }}
      />
      <View class={viewportClass} testID="viewport">
        <Scroll>
          <Each of={items} key={(i) => i.id}>
            {(item) => (
              <View class={rowClass} testID={`row:${item().id}`}>
                <If
                  when={item().id === "work"}
                  else={
                    <If when={item().id === "clamp"} else={<Text>{item().text}</Text>}>
                      <Clamp testID="folded-message" text={prose} open={clamped()} onOpenChange={clamped.set}>
                        <Text>{prose.slice(0, -12)}</Text>
                        <View testID="amber-match" ref={(r) => targets.set("clamp", r)}>
                          <Text>amberneedle</Text>
                        </View>
                      </Clamp>
                    </If>
                  }
                >
                  <Collapsible open={work()}>
                    <CollapsibleTrigger>Work</CollapsibleTrigger>
                    <CollapsibleContent>
                      <Collapsible open={step()}>
                        <CollapsibleTrigger>Step details</CollapsibleTrigger>
                        <CollapsibleContent>
                          <Collapsible open={run()}>
                            <CollapsibleTrigger>Run</CollapsibleTrigger>
                            <CollapsibleContent>
                              <View ref={(r) => targets.set("work", r)}>
                                <Text>quartzneedle</Text>
                              </View>
                            </CollapsibleContent>
                          </Collapsible>
                        </CollapsibleContent>
                      </Collapsible>
                    </CollapsibleContent>
                  </Collapsible>
                </If>
              </View>
            )}
          </Each>
        </Scroll>
      </View>
    </View>
  );
}
mount(() => (
  <Window id="main" title="Search folds">
    <App />
  </Window>
));
