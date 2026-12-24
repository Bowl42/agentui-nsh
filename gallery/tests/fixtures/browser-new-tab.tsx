// Start pages provide caller actions and recent destinations without owning application work.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const calls = signal(0),
    browser = useBrowser({
      defaultValue: {
        tabs: [
          {
            id: "code",
            index: 0,
            pages: [{ id: "code", title: "app.ts", content: { type: "code", code: "const ready = true;" } }],
          },
        ],
        active: "code",
      },
    });
  return (
    <Window id="main" title="New tab">
      <View class="flex-1">
        <Browser
          browser={browser}
          start={{
            actions: [
              {
                id: "terminal",
                label: "Terminal",
                shortcut: "Control backtick",
                onSelect: () => calls.set(calls() + 1),
              },
            ],
            recent: [
              {
                page: {
                  id: "sign-in",
                  title: "Sign-in page",
                  content: { type: "custom", element: <Text>Sign in</Text> },
                },
              },
            ],
          }}
        />
        <Text>{`Terminal calls: ${calls()}`}</Text>
      </View>
    </Window>
  );
});
