// Offline remote content isolates diagnostics styling, counts and caller view preferences.
// Moved to the Rust BrowserWebPage + BrowserWebTools (agentui's composition: tools live beside the page).
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { BrowserWebPage, BrowserWebTools } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1", surface: "flex-1 bg-muted", bar: "flex-row items-center justify-end px-2 py-1 border-b border-border" };
mount(() => {
  const event = signal("");
  const view = signal<{
    device: "fill" | "laptop" | "tablet" | "phone";
    rotated: boolean;
    dark: boolean;
    picking: boolean;
    console: boolean;
    drawer?: "console" | "network";
  }>({
    device: "fill",
    rotated: false,
    dark: false,
    picking: false,
    console: false,
  });
  const content = {
    type: "web" as const,
    url: "https://example.com/",
    remote: {
      frame: {
        width: 800,
        height: 480,
        ready: true,
        surface: (
          <View class={classes.surface}>
            <Text>Offline page</Text>
          </View>
        ),
      },
    },
    console: [
      { id: "1", level: "error" as const, text: "TypeError: A price is missing from the selected plan", count: 3 },
      { id: "2", level: "error" as const, text: "Error: Could not load plan" },
      { id: "3", level: "info" as const, text: "vite connected" },
      { id: "4", level: "log" as const, text: "vite ready" },
    ],
    network: [
      { id: "ok", method: "GET", url: "https://example.com/pricing", status: 200, time: 41, size: 2253 },
      { id: "asset", method: "GET", url: "https://example.com/app.js", status: 200, time: 12, size: 800 },
      { id: "missing", method: "GET", url: "https://example.com/api/missing", status: 404, time: 20, size: 20 },
      { id: "failed", method: "GET", url: "https://example.com/api/failed", status: 0, time: 2000 },
      { id: "pending", method: "GET", url: "https://example.com/api/session" },
    ],
  };
  const onView = (next: typeof view extends () => infer T ? T : never) => {
    view.set(next);
    event.set(`View browser:${next.dark}`);
  };
  return (
    <Window id="main" title="Browser diagnostics">
      <View class={classes.root}>
        <View class={classes.bar}>
          <BrowserWebTools content={content as never} view={view()} onViewChange={(e) => onView(e.view as never)} />
        </View>
        <BrowserWebPage
          title="Browser"
          content={content}
          view={view()}
          onViewChange={onView}
          onAskAgent={(message) => event.set(`Ask browser:${message.id}`)}
        />
        <Text testID="diagnostic-event">{event()}</Text>
      </View>
    </Window>
  );
});
