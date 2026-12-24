// Diagnostics and caller address resolution stories use inert example.com content.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, resolveWebAddress, type BrowserPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const requests = Array.from({ length: 5 }, (_, i) => ({
  id: String(i),
  method: "GET",
  url: `https://example.com/item${i}`,
  status: 200,
  time: i + 1,
  size: 100,
}));
const page = (console: boolean): BrowserPage => ({
  id: "web",
  title: "Browser",
  location: "https://example.com/",
  content: {
    type: "web",
    url: "https://example.com/",
    running: false,
    network: requests,
    console: console ? [{ id: "error", level: "error", text: "Sample error" }] : undefined,
  },
});
mount(() => {
  const browser = useBrowser({ defaultValue: { tabs: [{ id: "web", pages: [page(true)], index: 0 }], active: "web" } });
  const refresh = signal(0),
    resolved = signal("");
  return (
    <Window id="main" title="Browser web stories">
      <View class="flex-1">
        <Button onPress={() => browser.update(page(false))}>Only requests</Button>
        <Browser
          browser={browser}
          resolveAddress={(address) => {
            resolved.set(address);
            const target = /\s/.test(address.trim())
              ? {
                  id: `search:${address}`,
                  title: address,
                  location: `https://example.com/search?q=${encodeURIComponent(address)}`,
                }
              : resolveWebAddress(address);
            return target && { ...target, content: { type: "web", url: target.location!, running: false } };
          }}
          web={{
            recent: [{ address: "pricing page", meta: "A search" }],
            onRefreshNetwork: () => refresh.set(refresh() + 1),
          }}
        />
        <Text>{`Refresh calls: ${refresh()}`}</Text>
        <Text>{`Resolved: ${resolved()}`}</Text>
      </View>
    </Window>
  );
});
