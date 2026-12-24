// Native connection lifecycle states with caller-owned filtering and retry.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ConnectionList, ConnectionListItem, ConnectionDetails, ConnectionStatus } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
mount(() => {
  const mode = signal("NoMatch");
  const query = signal("");
  const retries = signal(0);
  return (
    <Window id="main" title="Connection stories">
      <View class="p-4 gap-4">
        <View class="flex-row gap-2">
          <Each of={["NoMatch", "Loading", "Failed", "DetailsStates"]}>
            {(name) => <Button onPress={() => mode.set(name())}>{name()}</Button>}
          </Each>
        </View>
        <If when={mode() === "NoMatch"}>
          <Input
            accessibilityLabel="Filter connections"
            value={query()}
            onValueChange={(event) => query.set(event.value)}
          />
          <ConnectionList isEmpty={!"acme".includes(query())} empty="No connection matches">
            <If when={"acme".includes(query())}>
              <ConnectionListItem label="acme" status="available" />
            </If>
          </ConnectionList>
        </If>
        <If when={mode() === "Loading"}>
          <ConnectionList loading isEmpty />
        </If>
        <If when={mode() === "Failed"}>
          <ConnectionList isEmpty error="Couldn't load the connections" onRetry={() => retries.set(retries() + 1)} />
          <Text>{`Retries: ${retries()}`}</Text>
        </If>
        <If when={mode() === "DetailsStates"}>
          <ConnectionDetails state="none" />
          <ConnectionDetails state="loading" />
          <ConnectionDetails state="unavailable" />
          <ConnectionStatus status="unknown" checkedAt="3 days ago" stale reason="The last check timed out." />
        </If>
      </View>
    </Window>
  );
});
