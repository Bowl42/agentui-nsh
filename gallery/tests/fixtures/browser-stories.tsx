// Browser address and empty stories use inert example.com pages; no network or host process is involved.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, resolveWebAddress, type BrowserPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const initial: BrowserPage = {
  id: "initial",
  title: "Browser",
  location: "https://example.com/start",
  content: { type: "web", url: "https://example.com/start", running: false },
};
mount(() => {
  const browser = useBrowser({ defaultValue: { tabs: [{ id: "web", pages: [initial], index: 0 }], active: "web" } });
  const actions = signal(false),
    pressed = signal(0);
  return (
    <Window id="main" title="Browser stories">
      <View class="flex-1">
        <View class="flex-row gap-2">
          <Button
            onPress={() => {
              browser.state().tabs.forEach((t) => browser.close(t.id));
              actions.set(false);
            }}
          >
            Empty browser
          </Button>
          <Button
            onPress={() => {
              browser.state().tabs.forEach((t) => browser.close(t.id));
              actions.set(true);
            }}
          >
            Empty with actions
          </Button>
        </View>
        <Browser
          browser={browser}
          resolveAddress={(value) => {
            const page = resolveWebAddress(value);
            return page && { ...page, content: { type: "web", url: page.location!, running: false } };
          }}
          actions={actions() ? <Button onPress={() => pressed.set(pressed() + 1)}>Panel menu</Button> : undefined}
        />
        <Text>{`Panel calls: ${pressed()}`}</Text>
      </View>
    </Window>
  );
});
