// Read-only selection and address expansion using invented service data.
import { mount, signal, View, platform } from "nsh";
import { Window } from "nsh/desktop";
import {
  ConnectionList,
  ConnectionListItem,
  ConnectionDetails,
  ConnectionDetailsHeader,
  ConnectionNotice,
  ConnectionCredential,
  ConnectionTarget,
} from "agentui-nsh";
const labels = {
  long: "acme service in the second floor rack",
  address: "https://example.com/api/very-long-service-name/another-long-segment/models?region=example&revision=latest",
  short: "example.com",
  key: "Masked credential",
  retry: "Enter its key again",
};
const entries = [
  { label: "acme", status: "available" as const },
  { label: labels.long, status: "rejected" as const },
  { label: "sam", status: "unknown" as const },
  { label: "Archive", status: "disabled" as const },
];
mount(() => {
  const chosen = signal(0);
  return (
    <Window id="main" title="Connections">
      <View class={platform.idiom === "phone" ? "p-4 gap-4" : "p-4 gap-4 flex-row"}>
        <View class="flex-1 min-w-0" testID="list">
          <ConnectionList>
            <Each of={entries}>
              {(entry, index) => (
                <ConnectionListItem
                  label={entry().label}
                  status={entry().status}
                  selected={chosen() === index()}
                  checkedAt="1h ago"
                  stale={index() === 2}
                  onSelect={() => chosen.set(index())}
                />
              )}
            </Each>
          </ConnectionList>
        </View>
        <View class="flex-1 min-w-0" testID="details">
          <ConnectionDetails>
            <ConnectionDetailsHeader label={entries[chosen()]!.label} status={entries[chosen()]!.status} />
            <If when={chosen() === 1}>
              <ConnectionNotice title={labels.retry} />
            </If>
            <ConnectionCredential>{labels.key}</ConnectionCredential>
            <ConnectionTarget>{labels.address}</ConnectionTarget>
            <ConnectionTarget>{labels.short}</ConnectionTarget>
          </ConnectionDetails>
        </View>
      </View>
    </Window>
  );
});
