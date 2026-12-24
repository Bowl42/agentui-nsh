// Loading indicators compose with buttons, badges, fields and empty-state media.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  Spinner,
  Button,
  IconButton,
  Badge,
  Field,
  FieldLabel,
  Label,
  InputGroup,
  InputGroupInput,
  InputGroupAddon,
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  EmptyDescription,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", row: "flex-row items-center gap-4" };
mount(() => {
  const calls = signal(0);
  return (
    <Window id="main" title="Spinner stories" defaultSize={{ width: 750, height: 650 }}>
      <View class={classes.root}>
        <View testID="sizes" class={classes.row}>
          <Spinner />
          <Spinner class="size-6" accessibilityLabel="Loading files" />
          <Spinner class="size-8" accessibilityLabel="Loading chats" />
        </View>
        <View class={classes.row}>
          <Button testID="submit" onPress={() => calls.set(calls() + 1)}>
            <Spinner />
            Submit
          </Button>
          <Button testID="disabled" disabled>
            <Spinner />
            Disabled
          </Button>
          <Button testID="outline" variant="outline" disabled>
            <Spinner />
            Outline
          </Button>
          <IconButton showSpinner disabled label="Saving" icon="Add01" />
        </View>
        <View class={classes.row}>
          {(["default", "secondary", "destructive", "outline"] as const).map((variant) => (
            <View testID={`badge-${variant}`}>
              <Badge variant={variant}>
                <Spinner class="size-3" />
                Running
              </Badge>
            </View>
          ))}
        </View>
        <Field>
          <Label htmlFor="search">Search tools</Label>
          <InputGroup>
            <InputGroupInput id="search" testID="search" focusStyle={{ opacity: 0.75 }} />
            <InputGroupAddon align="inline-end">
              <Spinner accessibilityLabel="Searching" />
            </InputGroupAddon>
          </InputGroup>
        </Field>
        <Empty class="border border-border" testID="empty">
          <EmptyHeader>
            <EmptyMedia variant="icon" testID="media">
              <Spinner accessibilityLabel="Processing" />
            </EmptyMedia>
            <EmptyTitle>Processing your request</EmptyTitle>
            <EmptyDescription>Please wait while the agent finishes.</EmptyDescription>
          </EmptyHeader>
          <Button variant="outline" size="sm" onPress={() => calls.set(calls() + 1)}>
            Cancel
          </Button>
        </Empty>
        <Text>Actions: {calls()}</Text>
      </View>
    </Window>
  );
});
