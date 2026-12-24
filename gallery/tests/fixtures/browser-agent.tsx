// Inline content keeps agent ownership and geometry checks independent of network access.
// Moved to the Rust BrowserWebPage (agentui's composition).
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { BrowserWebPage } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const root = "flex-1";
mount(() => {
  const agent = signal(true),
    taken = signal(0);
  return (
    <Window id="main" title="Agent control">
      <View class={root}>
        <BrowserWebPage
          page="browser"
          title="acme"
          content={{
            type: "web",
            url: "https://example.com/",
            html: '<html><body><a href="#clicked">Get started</a></body></html>',
            agent: agent()
              ? {
                  action: "Clicking Get started",
                  cursor: { x: 108, y: 266, label: "Click" },
                  target: { x: 32, y: 224, width: 94, height: 32 },
                }
              : undefined,
          }}
          onTakeOver={() => {
            taken.set(taken() + 1);
            agent.set(false);
          }}
        />
        <Text>{`Takeovers: ${taken()}`}</Text>
      </View>
    </Window>
  );
});
