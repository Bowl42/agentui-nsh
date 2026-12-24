// Connection fixtures expose status, recovery and read-only masked credentials.
import { signal } from "nsh";
import {
  ConnectionList,
  ConnectionListItem,
  ConnectionDetails,
  ConnectionDetailsHeader,
  ConnectionDetailsField,
  ConnectionCredential,
  ConnectionTarget,
  ConnectionNotice,
} from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Demo() {
  const rejected = signal(false);
  const retried = signal(false);
  return (
    <Section title="Connections and details">
      <ConnectionList>
        <ConnectionListItem
          label="acme"
          status="available"
          selected={!rejected()}
          onSelect={() => rejected.set(false)}
        />
        <ConnectionListItem
          label="Example service"
          status="rejected"
          reason="Access was refused."
          selected={rejected()}
          onSelect={() => rejected.set(true)}
        />
        <ConnectionListItem label="Old service" status="disabled" />
      </ConnectionList>
      <ConnectionDetails>
        <ConnectionDetailsHeader
          label={rejected() ? "Example service" : "acme"}
          status={rejected() ? "rejected" : "available"}
          checkedAt="2m ago"
        />
        <If when={rejected()}>
          <ConnectionNotice title="Check the connection settings" description="Access was refused." />
        </If>
        <ConnectionDetailsField label="Address">
          <ConnectionTarget>https://example.com/api/models</ConnectionTarget>
        </ConnectionDetailsField>
        <ConnectionDetailsField label="Credential">
          <ConnectionCredential>Masked credential, added recently</ConnectionCredential>
        </ConnectionDetailsField>
      </ConnectionDetails>
      <ConnectionList isEmpty error="Couldn't load connections" onRetry={() => retried.set(true)} />
      <Text>{retried() ? "Retried" : "Waiting"}</Text>
      <ConnectionDetails state="none" />
      <ConnectionDetails state="loading" />
      <ConnectionDetails state="unavailable" />
    </Section>
  );
}
export const page: Page = { id: "connection", title: "Connection", group: "components", render: Demo };
