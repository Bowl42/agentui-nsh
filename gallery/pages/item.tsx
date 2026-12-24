// Exercises the item wrapper with agentui-inspired variants and sample states.
import { signal } from "nsh";
import { Item, ItemActions, ItemContent, ItemDescription, ItemFooter, ItemGroup, ItemGroupLabel, ItemHeader, ItemLink, ItemMedia, ItemMeta, ItemSeparator, ItemTitle, Button, Icon, Text } from "agentui-nsh/ui";
import { Section, type Page } from "../page";
function Items() {
  const pressed = signal(0);
  return (
    <>
      <Section title="Variants">
        {(["default", "outline", "muted"] as const).map((variant) => (
          <Item variant={variant}>
            <ItemMedia variant="icon">
              <Icon name="File01" />
            </ItemMedia>
            <ItemContent>
              <ItemTitle>{variant}</ItemTitle>
              <ItemDescription>A description provides context for this item.</ItemDescription>
            </ItemContent>
            <ItemActions>
              <Button size="sm" variant="outline">
                Open
              </Button>
            </ItemActions>
          </Item>
        ))}
      </Section>
      <Section title="Sizes">
        {(["default", "sm", "xs", "compact"] as const).map((size) => (
          <Item size={size} variant="outline">
            <ItemMedia variant="number">1</ItemMedia>
            <ItemContent>
              <ItemTitle>{size}</ItemTitle>
              <ItemDescription>A second line of supporting text.</ItemDescription>
            </ItemContent>
            <ItemMeta>12 min</ItemMeta>
          </Item>
        ))}
      </Section>
      <Section title="Press, selected and disabled">
        <Item onPress={() => pressed.set(pressed() + 1)} testID="item:press" label="Open example">
          <ItemContent>
            <ItemTitle>Open example</ItemTitle>
          </ItemContent>
        </Item>
        <Text>{`Pressed ${pressed()}`}</Text>
        <Item selected>
          <ItemTitle>Current item</ItemTitle>
        </Item>
        <Item disabled onPress={() => pressed.set(pressed() + 1)} testID="item:disabled">
          <ItemTitle>Disabled</ItemTitle>
        </Item>
      </Section>
      <Section title="Whole row link">
        <Item
          href="https://example.com"
          openWith="app"
          onOpen={() => pressed.set(pressed() + 1)}
          testID="item:link"
          label="Example workspace"
          actions={
            <Button testID="item:action" onPress={() => pressed.set(pressed() + 10)}>
              More
            </Button>
          }
        >
          <ItemContent>
            <ItemTitle>Example workspace</ItemTitle>
            <ItemDescription>Open the workspace.</ItemDescription>
          </ItemContent>
        </Item>
      </Section>
      <Section title="Grouped">
        <ItemGroup size="compact">
          <ItemGroupLabel>Today</ItemGroupLabel>
          <Item size="compact">
            <ItemContent>
              <ItemTitle>
                A deliberately long title is constrained to one line so that its metadata stays visible beside it
              </ItemTitle>
            </ItemContent>
            <ItemMeta>Now</ItemMeta>
          </Item>
          <ItemSeparator />
          <Item size="compact">
            <ItemContent>
              <ItemLink href="https://example.com">Example</ItemLink>
              <ItemDescription phoneOnly>Only shown on phones</ItemDescription>
            </ItemContent>
          </Item>
        </ItemGroup>
      </Section>
      <Section title="Header and footer">
        <Item variant="outline">
          <ItemHeader>
            <Text tone="muted">Details</Text>
          </ItemHeader>
          <ItemContent>
            <ItemTitle>Example item</ItemTitle>
            <ItemDescription>A general content pattern.</ItemDescription>
          </ItemContent>
          <ItemFooter>
            <Text size="xs" tone="muted">
              Updated recently
            </Text>
            <Button size="xs">Open</Button>
          </ItemFooter>
        </Item>
      </Section>
    </>
  );
}
export const page: Page = { id: "item", title: "Item", group: "ui", render: () => <Items /> };
