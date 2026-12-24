// Composes StatusMark in its fixed box and explicitly named native connection rows.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { StatusMark } from "agentui-nsh";
import { Item, ItemContent, ItemTitle } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => (
  <Window id="status" title="Status">
    <View class={rootClass}>
      <StatusMark testID="connected" tone="success" label="Connected" />
      <Item onPress={() => {}} label="acme Connected">
        <ItemContent>
          <ItemTitle>acme</ItemTitle>
        </ItemContent>
        <StatusMark tone="success" label="Connected" />
      </Item>
      <Item onPress={() => {}} label="example Disconnected">
        <ItemContent>
          <ItemTitle>example</ItemTitle>
        </ItemContent>
        <StatusMark tone="destructive" label="Disconnected" />
      </Item>
      <Item onPress={() => {}} label="sam Syncing">
        <ItemContent>
          <ItemTitle>sam</ItemTitle>
        </ItemContent>
        <StatusMark busy label="Syncing" />
      </Item>
    </View>
  </Window>
));
