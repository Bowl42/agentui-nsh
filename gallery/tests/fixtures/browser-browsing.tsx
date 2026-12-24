// Inline browser page verifies the shared toolbar without external navigation.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const loaded = signal(false),
    browser = useBrowser({
      defaultValue: {
        tabs: [
          {
            id: "web",
            index: 0,
            pages: [
              {
                id: "web",
                title: "Browser",
                location: "https://example.com/pricing",
                content: {
                  type: "web",
                  url: "https://example.com/pricing",
                  html: "<html><body><h1>acme</h1></body></html>",
                  console: [
                    { id: "one", level: "error", text: "First error" },
                    { id: "two", level: "error", text: "Second error" },
                  ],
                },
              },
            ],
          },
          {
            id: "changes",
            index: 0,
            pages: [
              { id: "changes", title: "Changes", count: 3, content: { type: "custom", element: <Text>Changes</Text> } },
            ],
          },
        ],
        active: "web",
      },
    });
  return (
    <Window id="main" title="Browsing">
      <View class="flex-1">
        <Browser browser={browser} web={{ onLoaded: () => loaded.set(true) }} onPickElement={() => {}} />
        <Text>{loaded() ? "Loaded" : "Loading document"}</Text>
      </View>
    </Window>
  );
});
