// Shows a native inline document with app-fed diagnostics, failures and agent ownership.
import { View, signal } from "nsh";
import { Browser, useBrowser, resolveWebAddress, type BrowserPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = {
  root: "gap-2",
  controls: "flex-row flex-wrap gap-2",
  frame: "h-144 border border-border rounded-(--radius-xl) overflow-hidden",
};
const html =
  '<!doctype html><html><head><title>acme</title><meta name="color-scheme" content="light dark"></head><body><h1>acme</h1><p>A sample browser page.</p><a href="#details">Details</a><p id="details">Plans for your team.</p></body></html>';
export const page: Page = {
  id: "browser-web",
  title: "Browser web",
  group: "components",
  render: () => {
    let error = false;
    let agent = false;
    let networkOnly = false;
    const loaded = signal(false);
    const output = signal("");
    const web = (): BrowserPage => ({
      id: "web",
      title: "acme",
      location: "https://example.com/",
      content: {
        type: "web",
        url: "https://example.com/",
        html,
        running: true,
        error: error ? "The server answered 502 Bad Gateway." : undefined,
        agent: agent
          ? {
              action: "Reading the page",
              cursor: { x: 108, y: 110, label: "Read" },
              target: { x: 24, y: 80, width: 160, height: 32 },
            }
          : undefined,
        console: networkOnly
          ? undefined
          : [
              { id: "1", level: "error", text: "TypeError: Missing price", count: 3 },
              { id: "2", level: "log", text: "acme connected" },
            ],
        network: [
          { id: "1", method: "GET", url: "https://example.com/plans", status: 200, time: 41, size: 2210 },
          { id: "2", method: "POST", url: "https://example.com/events", status: 0, time: 2004 },
          { id: "3", method: "GET", url: "https://example.com/session" },
        ],
      },
    });
    const browser = useBrowser({
      defaultValue: { tabs: [{ id: "web", pages: [web()], index: 0, pinned: true }], active: "web" },
    });
    return (
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button
            variant="outline"
            onPress={() => {
              networkOnly = !networkOnly;
              browser.update(web());
            }}
          >
            Toggle console data
          </Button>
          <Button
            variant="outline"
            onPress={() => {
              error = true;
              browser.update(web());
            }}
          >
            Simulate failure
          </Button>
          <Button
            variant="outline"
            onPress={() => {
              agent = true;
              browser.update(web());
            }}
          >
            Agent takes over
          </Button>
        </View>
        <View class={classes.frame}>
          <Browser
            browser={browser}
            resolveAddress={(address) => {
              const target = /\s/.test(address.trim())
                ? {
                    id: address,
                    title: address,
                    location: `https://example.com/search?q=${encodeURIComponent(address)}`,
                  }
                : resolveWebAddress(address);
              return target && { ...target, content: { type: "web", url: target.location!, running: false } };
            }}
            onReload={() => {
              error = false;
              browser.update(web());
              output.set("Reload requested");
            }}
            web={{
              recent: [{ address: "pricing page", meta: "A search" }],
              onLoaded: () => loaded.set(true),
              onAskAgent: (message) => output.set(`Asked: ${message.id}`),
              onRefreshNetwork: () => output.set("Requests refreshed"),
              onTakeOver: () => {
                agent = false;
                browser.update(web());
                output.set("Reader control");
              },
              onWebViewChange: (view) => output.set(`Dark: ${view.dark}`),
            }}
          />
        </View>
        <Text>{loaded() ? "Web loaded" : "Waiting for web"}</Text>
        <Text>{output()}</Text>
      </View>
    );
  },
};
