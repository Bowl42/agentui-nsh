// Source item image sizes and long title compositions preserve constrained text columns.
import { mount, View, Image, token } from "nsh";
import { Window } from "nsh/desktop";
import {
  Item,
  ItemContent,
  ItemTitle,
  ItemDescription,
  ItemMedia,
  ItemMeta,
  ItemLink,
  Text,
  Icon,
  Button,
} from "agentui-nsh/ui";
const classes = {
  root: "p-6 gap-4",
  narrow: "w-70",
  grid: "w-70 flex-row gap-2",
  column: "w-120",
  fixed: "shrink-0",
  path: "min-w-0 shrink line-clamp-1",
  image: "size-full",
};
const title = "Rename the settings page and move every section under a descriptive heading before updating the links";
const picture = `data:image/svg+xml;utf8,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="40" height="40"><rect width="40" height="40" fill="' + token("muted") + '"/></svg>')}`;
mount(() => (
  <Window id="main" title="Item title constraints" defaultSize={{ width: 700, height: 800 }}>
    <View class={classes.root}>
      <Item testID="flex" class={classes.narrow}>
        <ItemMedia>
          <Icon name="BubbleChat" />
        </ItemMedia>
        <ItemContent>
          <ItemTitle testID="flex-title">{title}</ItemTitle>
          <ItemDescription>Queued a minute ago.</ItemDescription>
        </ItemContent>
      </Item>
      <View testID="grid" class={classes.grid}>
        <Icon name="BubbleChat" />
        <ItemTitle testID="grid-title">{title}</ItemTitle>
      </View>
      <Item testID="link" class={classes.narrow}>
        <ItemContent>
          <ItemTitle testID="link-title">
            <ItemLink href="https://example.com/settings">{title}</ItemLink>
          </ItemTitle>
        </ItemContent>
      </Item>
      <Item testID="column" class={classes.column}>
        <ItemContent testID="column-content">
          <ItemTitle testID="column-title">
            <Text class={classes.fixed}>acme</Text>
            <Text tone="muted" class={classes.path}>
              ~/code/app/packages/registry/long/directory/with/many/segments
            </Text>
          </ItemTitle>
        </ItemContent>
        <ItemMeta testID="column-meta">main</ItemMeta>
      </Item>
      {(["default", "sm", "xs"] as const).map((size) => (
        <Item size={size} variant="outline">
          <ItemMedia testID={`image:${size}`} variant="image">
            <Image class={classes.image} src={picture} accessibilityLabel="Planner agent" />
          </ItemMedia>
          <ItemContent>
            <ItemTitle>Planner</ItemTitle>
            <ItemDescription>Breaks tasks into steps.</ItemDescription>
          </ItemContent>
          <Button variant="outline" size="sm">
            Open
          </Button>
        </Item>
      ))}
    </View>
  </Window>
));
