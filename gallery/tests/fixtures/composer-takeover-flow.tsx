// Real request content stays mounted while the composer preserves its draft and attachments.
// The request arrives on a programmatic host signal (agent-asks), matching agentui's
// Arriving story (src/stories/composer-takeover.stories.tsx:950-1048, CustomEvent("agent-asks"))
// rather than a keystroke sent into the focused editor.
import { mount, signal, host, View, type ViewRef } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerTakeover, AgentRequest, type ComposerValue } from "agentui-nsh";
import { Button, Text, Label, RadioGroup, RadioGroupItem } from "agentui-nsh/ui";
mount(() => {
  const value = signal<ComposerValue>(["Keep the draft", { type: "attachment", id: "notes", name: "notes.txt" }]);
  const pending = signal(false),
    aside = signal(false),
    choice = signal(false),
    decision = signal(false),
    stopped = signal(0),
    focus = signal(""),
    outside = signal(0);
  let request: ViewRef | undefined, outsideRef: ViewRef | undefined;
  host.on("focus-outside", () => outsideRef?.focus());
  host.on("agent-asks", () => pending.set(true));
  const decide = () => {
    pending.set(false);
    decision.set(true);
  };
  const requestContent = (
    <View
      testID="request"
      role="group"
      accessibilityLabel="Request focus"
      focusable
      ref={(r) => (request = r)}
      onFocusIn={() => focus.set("request")}
    >
      <AgentRequest title="Where should the sample go?" actions={[{ label: "Answer", onPress: decide }]}>
        <RadioGroup
          accessibilityLabel="Destination"
          value={choice() ? "branch" : ""}
          onValueChange={(e) => choice.set(e.value === "branch")}
        >
          <View class="flex-row items-center gap-2">
            <RadioGroupItem id="destination-branch" value="branch" accessibilityLabel="Use a branch" />
            <Label htmlFor="destination-branch">Use a branch</Label>
          </View>
        </RadioGroup>
      </AgentRequest>
    </View>
  );
  return (
    <Window id="main" title="Takeover flow">
      <View class="p-4 gap-4">
        <Button ref={(r) => (outsideRef = r)} onPress={() => outside.set(outside() + 1)}>
          Outside the composer
        </Button>
        <Text>{`Outside ${outside()}`}</Text>
        <Text>{`Focus ${focus()}`}</Text>
        <Text>{`Stopped ${stopped()}`}</Text>
        <If when={decision()}>
          <Text>Answered: use a branch</Text>
        </If>
        <ComposerTakeover
          request={pending() ? requestContent : undefined}
          initialFocus={() => request}
          status="Needs your approval"
          aside={aside()}
          onAsideChange={aside.set}
          onStop={() => stopped.set(stopped() + 1)}
          holdWhileTyping={1500}
        >
          <Composer value={value()} onValueChange={value.set} onSubmit={() => value.set([])} oneLine={false} />
        </ComposerTakeover>
      </View>
    </Window>
  );
});
