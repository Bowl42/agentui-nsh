// Empty states expose their composition for geometry and resolved-color verification.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  EmptyDescription,
  EmptyContent,
  Icon,
  Button,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", probe: "size-2 bg-muted" };
mount(() => (
  <Window id="main" title="Empty stories" defaultSize={{ width: 650, height: 650 }}>
    <View class={classes.root}>
      <Empty class="border border-border" testID="icon-empty">
        <EmptyHeader testID="icon-header">
          <EmptyMedia variant="icon" testID="icon-media">
            <Icon name="Search01" />
          </EmptyMedia>
          <EmptyTitle>Nothing to see here</EmptyTitle>
          <EmptyDescription>No runs have been recorded yet.</EmptyDescription>
        </EmptyHeader>
        <EmptyContent testID="icon-content">
          <Button variant="outline">New run</Button>
        </EmptyContent>
      </Empty>
      <Empty class="bg-muted" testID="muted-empty">
        <EmptyHeader>
          <EmptyMedia variant="icon">
            <Icon name="Search01" />
          </EmptyMedia>
          <EmptyTitle>No chats found</EmptyTitle>
          <EmptyDescription>No chats match your search.</EmptyDescription>
        </EmptyHeader>
        <EmptyContent>
          <Button>Try again</Button>
        </EmptyContent>
      </Empty>
      <View testID="muted-probe" class={classes.probe} />
      <Text>Normal ink</Text>
      <Text tone="muted">Muted ink</Text>
    </View>
  </Window>
));
