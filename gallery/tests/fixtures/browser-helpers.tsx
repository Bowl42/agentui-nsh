// Runs Browser helper checks inside the app host where agentui/native is registered.
import { mount, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { useBrowser, resolveWebAddress, type BrowserPage } from "agentui-nsh";

const page = (id: string): BrowserPage => ({ id, title: id, content: { type: "code", code: id } });

mount(() => {
  const nav = useBrowser();
  nav.open(page("one"));
  nav.open(page("two"));
  nav.open(page("one"));
  const openedTabs = nav.state().tabs.length;
  nav.navigate(page("three"));
  nav.navigate(page("three"));
  const navPagesAfterDedup = nav.state().tabs.find((t) => t.id === nav.state().active)!.pages.length;
  nav.back();
  nav.update({ ...page("three"), title: "Updated" });
  nav.forward();
  const updatedTab = nav.state().tabs.find((t) => t.id === nav.state().active)!;
  const updatedTitle = updatedTab.pages[updatedTab.index]!.title;
  nav.back();
  nav.navigate(page("four"));
  const branchIds = nav
    .state()
    .tabs.find((t) => t.id === nav.state().active)!
    .pages.map((p) => p.id);

  const repeated = useBrowser();
  repeated.open(page("one"));
  repeated.navigate(page("two"));
  repeated.navigate({ ...page("one"), title: "Revisited" });
  const revisitedTitles = repeated.state().tabs[0]!.pages.map((p) => p.title);
  repeated.back();
  repeated.navigate({ ...page("two"), title: "Replaced" });
  const replacedIndex = repeated.state().tabs[0]!.index;
  const replacedTitles = repeated.state().tabs[0]!.pages.map((p) => p.title);
  repeated.forward();
  const forwardTitle = repeated.state().tabs[0]!.pages[repeated.state().tabs[0]!.index]!.title;

  const result = {
    navigation: { openedTabs, navPagesAfterDedup, updatedTitle, branchIds },
    address: {
      example: resolveWebAddress("example.com")?.location ?? null,
      portDocs: resolveWebAddress("example.com:8443/docs")?.location ?? null,
      javascript: resolveWebAddress("javascript:alert(1)") === undefined,
      file: resolveWebAddress("file:///sample") === undefined,
      blank: resolveWebAddress(" ") === undefined,
    },
    repeated: { revisitedTitles, replacedIndex, replacedTitles, forwardTitle },
  };
  return (
    <Window id="main" title="Browser helpers">
      <View class="flex-1">
        <Text testID="result">{JSON.stringify(result)}</Text>
      </View>
    </Window>
  );
});
