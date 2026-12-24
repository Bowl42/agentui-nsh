// Not-running pages restore their address and owner actions through in-tab recent history.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser, resolveWebAddress } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
mount(() => {
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        {
          id: "browser",
          index: 0,
          pages: [
            {
              id: "browser",
              title: "Browser",
              location: "https://example.com/",
              content: { type: "web", url: "https://example.com/", running: false },
            },
          ],
        },
      ],
      active: "browser",
    },
  });
  return (
    <Window id="main" title="Not running">
      <View class="flex-1">
        <Browser
          browser={browser}
          resolveAddress={(address) => {
            const page = resolveWebAddress(address);
            return page && { ...page, content: { type: "web", url: page.location!, running: false } };
          }}
          web={{
            notRunningActions: <Button>Run pnpm dev</Button>,
            recent: [
              { address: "example.com/docs", meta: "1d" },
              { address: "example.com:8443", meta: "Preview" },
            ],
          }}
        />
      </View>
    </Window>
  );
});
