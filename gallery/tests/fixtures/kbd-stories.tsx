// Keycaps retain text metrics, icon placement, and noninteractive input adornments.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Kbd, KbdGroup, InputGroup, InputGroupInput, InputGroupAddon, Text, Icon } from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6", row: "flex-row items-center gap-2" };
mount(() => (
  <Window id="main" title="Keycap stories" defaultSize={{ width: 600, height: 500 }}>
    <View class={classes.root}>
      <View class={classes.row}>
        <Kbd testID="default">⌘K</Kbd>
        <Kbd testID="basic">Ctrl + B</Kbd>
        <Text size="xs" tone="muted" weight="medium">
          Reference
        </Text>
      </View>
      <KbdGroup testID="group">
        <Kbd testID="ctrl">Ctrl</Kbd>
        <Kbd testID="shift">Shift</Kbd>
        <Kbd testID="p">P</Kbd>
      </KbdGroup>
      <KbdGroup>
        {["↑", "↓", "←", "→"].map((key, index) => (
          <Kbd testID={`arrow-${index}`}>{key}</Kbd>
        ))}
      </KbdGroup>
      <KbdGroup>
        <Kbd testID="left">
          <Icon name="ArrowLeft01" size="xs" tone="muted" />
          Left
        </Kbd>
        <Kbd testID="right">
          Right
          <Icon name="ArrowRight01" size="xs" tone="muted" />
        </Kbd>
      </KbdGroup>
      <InputGroup>
        <InputGroupInput testID="message" accessibilityLabel="Message" focusStyle={{ opacity: 0.75 }} />
        <InputGroupAddon align="inline-end">
          <Kbd testID="return">⏎</Kbd>
        </InputGroupAddon>
      </InputGroup>
      <Kbd testID="sample">
        <Text size="xs" tone="muted" weight="medium" mono>
          File
        </Text>
      </Kbd>
    </View>
  </Window>
));
