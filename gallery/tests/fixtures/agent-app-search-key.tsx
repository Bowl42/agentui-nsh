// Cmd+K reaches the sidebar's onSearch after a rich Composer submit.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppSidebar, Composer, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>([]);
  const searched = signal(0);
  return (
    <Window titleBar={{ style: "hidden" }} id="search-probe" title="Search" defaultSize={{ width: 1000, height: 700 }}>
      <AgentApp
        sidebar={
          <AgentAppSidebar
            projects={[]}
            conversations={[{ id: "acme", title: "Acme" }]}
            onSelect={() => {}}
            onSearch={() => searched.set(searched() + 1)}
          />
        }
      >
        <View class="flex-1 justify-end">
          <Text testID="searched">{String(searched())}</Text>
          <Composer
            rich
            suggestions={[]}
            testID="probe-composer"
            value={value()}
            onValueChange={value.set}
            onSubmit={() => value.set([])}
            status="ready"
          />
        </View>
      </AgentApp>
    </Window>
  );
});
