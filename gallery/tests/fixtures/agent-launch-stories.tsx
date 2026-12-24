// Source launch editing and inclusion, with app-owned proposal data.
// agentui's idiom: the group's look follows its control (`disabled`, `invalid` on the input) and
// its add-ons (block add-ons stack it); borders, `font-mono` and `type=\"password\"` are classes and
// attributes (the TSX library's `multiline`, `bordered`, `mono`, `masked` are not agentui's).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentLaunch, AgentLaunchList, AgentLaunchControls, ComposerModePicker } from "agentui-nsh";
import { Button, Input, InputGroup, InputGroupTextarea, InputGroupAddon, Text } from "agentui-nsh/ui";
mount(() => {
  const scenario = signal("One"),
    title = signal("Review the example app"),
    mode = signal("ask"),
    included = signal(true),
    sent = signal("");
  const message =
    "Review the example app and describe a small improvement. Keep the change easy to review and explain the result.";
  const permissions = () => (mode() === "ask" ? "Ask first" : "Edit freely");
  return (
    <Window id="main" title="Launch stories">
      <View class="p-4 gap-4 w-full max-w-120">
        <View class="flex-row gap-2">
          <Each of={["One", "Several", "Copied"]}>
            {(name) => <Button onPress={() => scenario.set(name())}>{name()}</Button>}
          </Each>
        </View>
        <AgentLaunchList>
          <AgentLaunch
            testID="launch"
            title={scenario() === "Copied" ? "Copy of Example app" : title()}
            message={message}
            meta={[
              { label: "acme", fixed: scenario() === "Copied" },
              { label: "linux-box", fixed: scenario() === "Copied" },
              { label: "~/code/app", fixed: scenario() === "Copied" },
              { label: permissions() },
            ]}
            included={scenario() === "Several" ? true : undefined}
            titleEditor={<Input accessibilityLabel="Title" value={title()} onValueChange={(e) => title.set(e.value)} />}
            editor={
              <InputGroup>
                <InputGroupTextarea accessibilityLabel="First message" value={message} />
                <InputGroupAddon align="block-end">
                  <AgentLaunchControls>
                    <ComposerModePicker
                      value={mode()}
                      onValueChange={mode.set}
                      modes={[
                        { value: "ask", label: "Ask first" },
                        { value: "edit", label: "Edit freely" },
                      ]}
                    />
                  </AgentLaunchControls>
                </InputGroupAddon>
              </InputGroup>
            }
          />
          <If when={scenario() === "Several"}>
            <AgentLaunch
              separated
              title="Write an example"
              message="Document the app."
              included={included()}
              onIncludedChange={included.set}
              editable={false}
            />
            <AgentLaunch separated title="Check the example" message="Check the result." included editable={false} />
          </If>
        </AgentLaunchList>
        <Button
          onPress={() =>
            sent.set(scenario() === "Several" ? (included() ? "3" : "2") : `${title()} · ${permissions()}`)
          }
        >
          {scenario() === "Several" ? (included() ? "Start these" : "Start 2") : "Start"}
        </Button>
        <Text>{`Started: ${sent()}`}</Text>
      </View>
    </Window>
  );
});
