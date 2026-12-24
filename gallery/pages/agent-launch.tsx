// Compact launch proposal with caller-owned fields and composer-shaped editing.
// agentui's idiom: the group's look follows its control (`disabled`, `invalid` on the input) and
// its add-ons (block add-ons stack it); borders, `font-mono` and `type=\"password\"` are classes and
// attributes (the TSX library's `multiline`, `bordered`, `mono`, `masked` are not agentui's).
import { signal } from "nsh";
import { AgentLaunch, AgentLaunchControls, AgentLaunchList, ComposerModePicker } from "agentui-nsh";
import { Input, InputGroup, InputGroupTextarea, InputGroupAddon } from "agentui-nsh/ui";
import { type Page, Section } from "../page";
function Demo() {
  const title = signal("Review the example app");
  const message = signal("Review the app and describe a small improvement. Keep the change easy to review.");
  const included = signal(true);
  const mode = signal("ask");
  return (
    <Section title="Read, include and edit">
      <AgentLaunchList>
        <AgentLaunch
          title={title()}
          message={message()}
          meta={[
            { label: "acme" },
            { label: "linux-box", fixed: true },
            { label: "~/code/app", fixed: true },
            { label: mode() },
          ]}
          included={included()}
          onIncludedChange={included.set}
          titleEditor={<Input accessibilityLabel="Title" value={title()} onValueChange={(e) => title.set(e.value)} />}
          editor={
            <InputGroup>
              <InputGroupTextarea
                accessibilityLabel="First message"
                value={message()}
                onChange={(e) => message.set(e.value)}
              />
              <InputGroupAddon align="block-end">
                <AgentLaunchControls>
                  <ComposerModePicker
                    modes={[
                      { value: "ask", label: "Ask first" },
                      { value: "plan", label: "Plan" },
                    ]}
                    value={mode()}
                    onValueChange={mode.set}
                  />
                </AgentLaunchControls>
              </InputGroupAddon>
            </InputGroup>
          }
        />
        <AgentLaunch
          title="Write an example"
          message="Add an example of the component."
          meta={[{ label: "acme" }, { label: "~/code/app" }]}
          editable={false}
        />
      </AgentLaunchList>
    </Section>
  );
}
export const page: Page = { id: "agent-launch", title: "Agent Launch", group: "components", render: Demo };
