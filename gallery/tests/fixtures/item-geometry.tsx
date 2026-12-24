// Numbered, compact, separated and header/footer item compositions.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Item,
  ItemGroup,
  ItemMedia,
  ItemContent,
  ItemTitle,
  ItemHeader,
  ItemFooter,
  ItemSeparator,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-4", section: "w-96" };
mount(() => (
  <Window id="main" title="Item geometry" defaultSize={{ width: 650, height: 850 }}>
    <View class={classes.root}>
      <ItemGroup size="compact" label="Search sources" testID="numbered" class={classes.section}>
        {Array.from({ length: 12 }, (_, i) => (
          <Item size="compact" testID={`row-${i}`}>
            <ItemMedia testID={`number-${i}`} variant="number">
              {i + 1}
            </ItemMedia>
            <ItemContent>
              <ItemTitle testID={`title-${i}`}>{`Source ${i + 1}`}</ItemTitle>
            </ItemContent>
          </Item>
        ))}
      </ItemGroup>
      <ItemGroup testID="separated" class={classes.section}>
        <Item>
          <ItemContent>
            <ItemTitle>Inbox</ItemTitle>
          </ItemContent>
        </Item>
        <ItemSeparator testID="separator" />
        <Item>
          <ItemContent>
            <ItemTitle>Sent</ItemTitle>
          </ItemContent>
        </Item>
      </ItemGroup>
      <Item variant="outline" testID="framed">
        <ItemHeader testID="header">
          <Text>Research agent</Text>
        </ItemHeader>
        <ItemContent testID="body">
          <ItemTitle>Market summary</ItemTitle>
        </ItemContent>
        <ItemFooter testID="footer">
          <Text>Finished recently</Text>
        </ItemFooter>
      </Item>
    </View>
  </Window>
));
