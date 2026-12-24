// Source large, addon, keycap and code-editor compositions use one native focus target.
// agentui's idiom: the group's look follows its control (`disabled`, `invalid` on the input) and
// its add-ons (block add-ons stack it); borders, `font-mono` and `type=\"password\"` are classes and
// attributes (the TSX library's `multiline`, `bordered`, `mono`, `masked` are not agentui's).
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  InputGroup,
  InputGroupInput,
  InputGroupTextarea,
  InputGroupAddon,
  InputGroupText,
  InputGroupButton,
  Field,
  FieldLabel,
  Label,
  FieldDescription,
  Icon,
  Kbd,
  KbdGroup,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4 w-96", code: "min-h-40" };
mount(() => (
  <Window id="main" title="Input group variants" defaultSize={{ width: 600, height: 800 }}>
    <View class={classes.root}>
      <InputGroup size="lg" testID="large">
        <InputGroupAddon>
          <Icon name="Search01" size="lg" />
        </InputGroupAddon>
        <InputGroupInput testID="email" accessibilityLabel="Email" value="sam@example.com" />
      </InputGroup>
      <Field>
        <Label htmlFor="url">Website URL</Label>
        <InputGroup>
          <InputGroupAddon>
            <InputGroupText>https://</InputGroupText>
          </InputGroupAddon>
          <InputGroupInput id="url" testID="url" placeholder="example" />
          <InputGroupAddon align="inline-end">
            <InputGroupText>.com</InputGroupText>
          </InputGroupAddon>
        </InputGroup>
      </Field>
      <Field>
        <Label htmlFor="username">Username</Label>
        <InputGroup>
          <InputGroupInput id="username" testID="username" value="sam" />
          <InputGroupAddon align="inline-end">
            <Icon name="Tick02" tone="success" />
          </InputGroupAddon>
        </InputGroup>
        <FieldDescription>This username is available.</FieldDescription>
      </Field>
      <InputGroup>
        <InputGroupAddon>
          <Icon name="Search01" />
        </InputGroupAddon>
        <InputGroupInput testID="commands" accessibilityLabel="Search commands" />
        <InputGroupAddon align="inline-end">
          <Kbd>⌘K</Kbd>
        </InputGroupAddon>
      </InputGroup>
      <InputGroup>
        <InputGroupInput testID="ask" accessibilityLabel="Ask the agent" />
        <InputGroupAddon align="inline-end">
          <KbdGroup>
            <Kbd>Ctrl</Kbd>
            <Kbd>Enter</Kbd>
          </KbdGroup>
        </InputGroupAddon>
      </InputGroup>
      <Field>
        <FieldLabel>Tool input</FieldLabel>
        <InputGroup testID="code-group">
          <InputGroupAddon align="block-start" class="border-b" testID="code-header">
            <InputGroupText>input.json</InputGroupText>
            <InputGroupButton>Copy</InputGroupButton>
          </InputGroupAddon>
          <InputGroupTextarea testID="code" class={`font-mono ${classes.code}`} />
          <InputGroupAddon align="block-end" class="border-t" testID="code-footer">
            <InputGroupText>Line 1, Column 1</InputGroupText>
            <InputGroupText>JSON</InputGroupText>
          </InputGroupAddon>
        </InputGroup>
      </Field>
    </View>
  </Window>
));
