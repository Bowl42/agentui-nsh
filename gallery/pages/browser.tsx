// Exercises browser tabs, local history, app-owned updates and the empty/start states.
import { View, signal } from "nsh";
import { Browser, useBrowser, resolveWebAddress, type BrowserPage } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
import type { Page } from "../page";
const classes = {
  root: "gap-2",
  controls: "flex-row flex-wrap gap-2",
  browser: "h-128 border border-border rounded-(--radius-xl) overflow-hidden",
  note: "p-4 gap-2",
};
export const page: Page = {
  id: "browser",
  title: "Browser",
  group: "components",
  render: () => {
    const note = signal("");
    const first: BrowserPage = {
      id: "notes",
      title: "Notes",
      content: {
        type: "custom",
        element: (
          <View class={classes.note}>
            <Text>Notes for acme</Text>
            <Input
              testID="browser-note"
              accessibilityLabel="Note"
              value={note()}
              onValueChange={(e) => note.set(e.value)}
            />
          </View>
        ),
      },
    };
    const web: BrowserPage = {
      id: "example",
      title: "example.com",
      location: "https://example.com/",
      content: { type: "web", url: "https://example.com/", running: false },
    };
    const code: BrowserPage = {
      id: "app.ts",
      title: "app.ts",
      content: { type: "code", code: "export const name = 'acme';", language: "ts" },
    };
    const browser = useBrowser({
      defaultValue: {
        tabs: [
          { id: "notes", pages: [first], index: 0, pinned: true },
          { id: "web", pages: [web], index: 0 },
        ],
        active: "web",
      },
    });
    const panes = useBrowser({
      defaultValue: {
        tabs: [
          { id: "pane-notes", pages: [first], index: 0, pane: "left" },
          { id: "pane-code", pages: [code], index: 0, pane: "left" },
          { id: "pane-web", pages: [web], index: 0, pane: "right" },
        ],
        active: "pane-notes",
        panes: [
          { id: "left", active: "pane-notes" },
          { id: "right", active: "pane-web" },
        ],
      },
    });
    const showPanes = signal(false);
    const actions = signal(0);
    const empty = signal(false),
      emptyActions = signal(false);
    return (
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button
            onPress={() => {
              browser.state().tabs.forEach((t) => browser.close(t.id));
              empty.set(true);
              emptyActions.set(false);
            }}
          >
            Empty browser
          </Button>
          <Button
            onPress={() => {
              browser.state().tabs.forEach((t) => browser.close(t.id));
              empty.set(true);
              emptyActions.set(true);
            }}
          >
            Empty with actions
          </Button>
          <Button variant="outline" onPress={() => browser.open(code)}>
            Open code
          </Button>
          <Button variant="outline" onPress={() => browser.navigate(code)}>
            Navigate to code
          </Button>
          <Button
            variant="outline"
            onPress={() =>
              browser.update({
                ...code,
                content: { type: "code", code: "export const name = 'acme updated';", language: "ts" },
              })
            }
          >
            Update code
          </Button>
          <Button variant="outline" onPress={() => browser.state().tabs.forEach((t) => browser.close(t.id))}>
            Close all
          </Button>
        </View>
        <View class={classes.browser}>
          <Browser
            browser={browser}
            resolveAddress={(value) => {
              const target = resolveWebAddress(value);
              return target && { ...target, content: { type: "web", url: target.location!, running: false } };
            }}
            actions={
              emptyActions() ? (
                <Button variant="ghost" onPress={() => actions.set(actions() + 1)}>
                  Panel menu
                </Button>
              ) : undefined
            }
            start={
              empty()
                ? undefined
                : {
                    actions: [{ id: "terminal", label: "Terminal", onSelect: () => actions.set(actions() + 1) }],
                    suggested: [{ page: web }, { page: code }],
                    recent: [{ page: first }],
                  }
            }
          />
        </View>
        <Text testID="browser-state">
          {JSON.stringify(
            browser
              .state()
              .tabs.map((t) => ({ id: t.id, title: t.pages[t.index]?.title, index: t.index, length: t.pages.length })),
          )}
        </Text>
        <Text>{`Actions: ${actions()}`}</Text>
        <Button onPress={() => showPanes.set(!showPanes())}>Native panes</Button>
        <If when={showPanes()}>
          <Text>Use the tab menu to move or split a page.</Text>
          <View class={classes.browser}>
            <Browser docking browser={panes} />
          </View>
        </If>
      </View>
    );
  },
};
