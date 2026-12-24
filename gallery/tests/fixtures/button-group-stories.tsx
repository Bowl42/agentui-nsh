// Grouped controls retain individual keyboard behavior and accessible field names.
// agentui's idiom: the group's look follows its control (`disabled`, `invalid` on the input) and
// its add-ons (block add-ons stack it); borders, `font-mono` and `type=\"password\"` are classes and
// attributes (the TSX library's `multiline`, `bordered`, `mono`, `masked` are not agentui's).
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import {
  ButtonGroup,
  ButtonGroupText,
  Button,
  Input,
  IconButton,
  Select,
  DropdownMenu,
  DropdownMenuItem,
  Field,
  FieldLabel,
  Label,
  InputGroup,
  InputGroupInput,
  InputGroupAddon,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", field: "w-64", amount: "w-32" };
mount(() => {
  const action = signal(""),
    currency = signal("usd"),
    width = signal("320"),
    page = signal(1);
  return (
    <Window id="main" title="Button group stories" defaultSize={{ width: 700, height: 700 }}>
      <View class={classes.root}>
        <ButtonGroup accessibilityLabel="Chat actions">
          <Button testID="retry" focusStyle={{ opacity: 0.75 }} onPress={() => action.set("Retry")}>
            Retry
          </Button>
          <Button testID="edit" focusStyle={{ opacity: 0.75 }} onPress={() => action.set("Edit")}>
            Edit prompt
          </Button>
        </ButtonGroup>
        <ButtonGroup>
          <Input testID="search" accessibilityLabel="Search chats" />
          <IconButton testID="search-action" label="Search" icon="Search01" onPress={() => action.set("Search")} />
        </ButtonGroup>
        <ButtonGroup>
          <ButtonGroupText>Model</ButtonGroupText>
          <Button testID="model" focusStyle={{ opacity: 0.75 }}>
            example
          </Button>
        </ButtonGroup>
        <ButtonGroup>
          <ButtonGroupText>Max tokens</ButtonGroupText>
          <Input testID="tokens" accessibilityLabel="Max tokens" />
        </ButtonGroup>
        <ButtonGroup>
          <Button>Follow</Button>
          <DropdownMenu
            trigger={
              <IconButton testID="more" focusStyle={{ opacity: 0.75 }} icon="ArrowDown01" label="More follow options" />
            }
          >
            <DropdownMenuItem>Copy conversation</DropdownMenuItem>
            <DropdownMenuItem>Share conversation</DropdownMenuItem>
            <DropdownMenuItem variant="destructive">Delete conversation</DropdownMenuItem>
          </DropdownMenu>
        </ButtonGroup>
        <ButtonGroup>
          <Select
            testID="currency"
            accessibilityLabel="Currency"
            value={currency()}
            onChange={(e) => currency.set(String(e.value))}
            items={[
              { value: "usd", title: "$" },
              { value: "eur", title: "€" },
              { value: "gbp", title: "£" },
            ]}
          />
          <Input class={classes.amount} accessibilityLabel="Run budget" />
          <Button>Apply budget</Button>
        </ButtonGroup>
        <Field class={classes.field}>
          <Label htmlFor="width">Width</Label>
          <ButtonGroup>
            <InputGroup>
              <InputGroupInput id="width" testID="width" value={width()} onValueChange={(e) => width.set(e.value)} />
              <InputGroupAddon align="inline-end">
                <Text>px</Text>
              </InputGroupAddon>
            </InputGroup>
            <IconButton
              label="Decrease width"
              icon="ArrowDown01"
              onPress={() => width.set(String(Number(width()) - 1))}
            />
            <IconButton label="Increase width" icon="Add01" onPress={() => width.set(String(Number(width()) + 1))} />
          </ButtonGroup>
        </Field>
        <ButtonGroup accessibilityLabel="Pagination">
          <Button size="sm" disabled={page() === 1} onPress={() => page.set(page() - 1)}>
            Previous
          </Button>
          {[1, 2, 3].map((n) => (
            <Button size="sm" onPress={() => page.set(n)}>
              {String(n)}
            </Button>
          ))}
          <Button size="sm" disabled={page() === 3} onPress={() => page.set(page() + 1)}>
            Next
          </Button>
        </ButtonGroup>
        <Text>Action: {action()}</Text>
        <Text>Currency: {currency()}</Text>
        <Text>Page: {page()}</Text>
      </View>
    </Window>
  );
});
