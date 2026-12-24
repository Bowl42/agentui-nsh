// Local custom pages verify preview cards without network access or WebView state.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const root = "flex-1";
mount(() => {
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        {
          id: "web",
          index: 0,
          pages: [
            {
              id: "web",
              title: "Browser",
              location: "https://example.com/",
              content: { type: "custom", element: <Text>Browser content</Text> },
            },
          ],
        },
        {
          id: "diff",
          index: 0,
          pages: [
            {
              id: "diff",
              title: "Changes",
              preview: <Text testID="custom-preview">src/images.ts · +1 −1</Text>,
              content: { type: "custom", element: <Text>Diff content</Text> },
            },
          ],
        },
      ],
      active: "web",
    },
  });
  return (
    <Window id="main" title="Tab previews">
      <View class={root}>
        <Browser browser={browser} />
      </View>
    </Window>
  );
});
