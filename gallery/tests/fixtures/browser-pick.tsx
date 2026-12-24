// Caller inspection uses the same element contract as native WebView.evaluate, without network access.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const sent = signal(""),
    native = signal(false),
    loaded = signal(false);
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        {
          id: "browser",
          index: 0,
          pages: [
            {
              id: "browser",
              title: "acme",
              content: {
                type: "web",
                url: "https://example.com/",
                html: '<html><body><button class="cta-primary">Get started</button></body></html>',
              },
            },
          ],
        },
      ],
      active: "browser",
    },
  });
  return (
    <Window id="main" title="Element picker">
      <View class="flex-1">
        <Button onPress={() => native.set(true)}>Native inspection</Button>
        <Browser
          browser={browser}
          web={{
            onLoaded: () => loaded.set(true),
            inspectElement: native()
              ? undefined
              : () => ({
                  selector: "button.cta-primary",
                  tag: "button",
                  text: "Get started",
                  box: { x: 32, y: 48, width: 94, height: 32 },
                }),
          }}
          onPickElement={(page, element, request, options) =>
            sent.set(JSON.stringify({ page: page.id, selector: element.selector, request, ...options }))
          }
        />
        <Text>{loaded() ? "Loaded" : "Loading document"}</Text>
        <Text testID="picked-result">{sent()}</Text>
      </View>
    </Window>
  );
});
