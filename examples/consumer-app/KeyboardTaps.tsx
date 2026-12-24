// Buttons in and under scroll views while the software keyboard is up: a page
// with a field and a button at its foot, and scroll areas nested in it.
import { keyboardFrame, mount, Scroll, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentApp, AgentAppPage, Badge, Button, Input, ScrollArea } from "agentui/native";

mount(() => {
  const pressed = signal("none");
  const button = (name: string) => (
    <Button testID={name} onPress={() => pressed.set(name)}>
      {name}
    </Button>
  );
  return (
    <Window id="main" title="Keyboard taps">
      <AgentApp sidebar={() => <View />} defaultOpen={false}>
        <AgentAppPage
          title="Home"
          footer={
            <View class="flex-row gap-2">
              <Input testID="field" accessibilityLabel="Note" class="flex-1" />
              {button("footer")}
            </View>
          }
        >
          <Badge testID="keyboard">{keyboardFrame().height > 0 ? "keyboard up" : "keyboard down"}</Badge>
          <Badge testID="pressed">{`pressed: ${pressed()}`}</Badge>
          {button("body")}
          <ScrollArea class="h-10">{button("area")}</ScrollArea>
          {/* nsh's own default: a tap in it only puts the keyboard away. */}
          <Scroll class="h-24" keyboardShouldPersistTaps="never">
            {button("never")}
            <ScrollArea class="h-10">{button("deep")}</ScrollArea>
          </Scroll>
          <View testID="blank" class="h-10" />
        </AgentAppPage>
      </AgentApp>
    </Window>
  );
});
