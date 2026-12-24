// Device presets scale a retained inline WebView without contacting a remote host.
// Moved to the Rust BrowserWebPage + BrowserWebTools (agentui's composition).
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { BrowserWebPage, BrowserWebTools } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => {
  const viewText = signal(""),
    loaded = signal(false),
    stageWidth = signal(560);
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
    html: "<html><body><h1>acme</h1><p>A page fitted to the selected device.</p></body></html>",
  };
  const onView = (next: typeof view extends () => infer T ? T : never) => {
    view.set(next);
    viewText.set(JSON.stringify(next));
  };
  return (
    <Window id="main" title="Viewport">
      <View class="flex-1">
        <View class="flex-row items-center justify-end px-2 py-1 border-b border-border">
          <BrowserWebTools
            content={content as never}
            view={view()}
            stageWidth={stageWidth()}
            onViewChange={(e) => onView(e.view as never)}
          />
        </View>
        <BrowserWebPage
          title="acme"
          content={content}
          view={view()}
          onViewChange={onView}
          onStageWidth={(w) => stageWidth.set(w)}
          onLoaded={() => loaded.set(true)}
        />
        <Text testID="viewport-state">{viewText()}</Text>
        <Text>{loaded() ? "Loaded" : "Loading document"}</Text>
      </View>
    </Window>
  );
});
