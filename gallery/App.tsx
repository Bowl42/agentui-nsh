// The gallery: every component in every state, light and dark (
// step 4). Pages are listed in pages/index.ts (scripts/index.ts writes it).
// Wide screens show the page list beside the page; phones show one at a time.
import { colorScheme, mount, platform, safeArea, Scroll, setColorScheme, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Button, Icon, IconButton, Text } from "agentui-nsh/ui";
import { pages } from "./pages";

const phone = platform.idiom === "phone";
const current = signal(pages[0]?.id ?? "");
/** On a phone: the list is showing (true) or a page (false). */
const listing = signal(true);

function Nav() {
  return (
    <Scroll class={phone ? "flex-1 bg-background" : "w-56 border-r border-border bg-sidebar"}>
      <View class="gap-1 p-3">
        {(["ui", "components"] as const).map((group) => (
          <View class="gap-1 pb-3">
            <Text size="xs" tone="subtle" weight="medium" class="px-2 py-1">
              {group}
            </Text>
            {pages
              .filter((p) => p.group === group)
              .map((p) => (
                <Button
                  testID={`page:${p.id}`}
                  variant={!phone && current() === p.id ? "secondary" : "ghost"}
                  size={phone ? "lg" : "sm"}
                  class="justify-start"
                  onPress={() => {
                    current.set(p.id);
                    listing.set(false);
                  }}
                >
                  {p.title}
                </Button>
              ))}
          </View>
        ))}
      </View>
    </Scroll>
  );
}

function Appearance() {
  return (
    <Button
      testID="appearance"
      variant="outline"
      size="sm"
      accessibilityHint="Switches between light and dark"
      onPress={() => setColorScheme(colorScheme() === "dark" ? "light" : "dark")}
    >
      <Icon name={colorScheme() === "dark" ? "Moon02" : "Sun03"} />
      {colorScheme() === "dark" ? "Dark" : "Light"}
    </Button>
  );
}

function Header(props: { title: string; back?: boolean }) {
  return (
    <View class={`h-12 flex-row items-center justify-between gap-2 border-b border-border ${phone ? "px-3" : "px-6"}`}>
      <View class="flex-1 min-w-0 flex-row items-center gap-1">
        <If when={props.back}>
          <IconButton testID="gallery:back" icon="ArrowLeft01" label="All pages" onPress={() => listing.set(true)} />
        </If>
        <Text size="md" weight="semibold" class="line-clamp-1">
          {props.title}
        </Text>
      </View>
      <Appearance />
    </View>
  );
}

function Content() {
  const pad = phone ? "p-4" : "p-6";
  return (
    <View class="flex-1 min-w-0">
      <Header title={pages.find((p) => p.id === current())?.title ?? ""} back={phone} />
      <Each of={[current()]}>
        {(id) => (
          <If
            when={pages.find((p) => p.id === id())?.fill}
            else={
              <Scroll class="flex-1">
                <View class={`gap-6 ${pad}`}>{pages.find((p) => p.id === id())?.render()}</View>
              </Scroll>
            }
          >
            <View class={`flex-1 min-h-0 ${pad}`}>{pages.find((p) => p.id === id())?.render()}</View>
          </If>
        )}
      </Each>
    </View>
  );
}

function Phone() {
  return (
    <View class="flex-1 bg-background" style={{ paddingTop: safeArea().top, paddingBottom: safeArea().bottom }}>
      <If when={listing()} else={<Content />}>
        <Header title="agentui-nsh" />
        <Nav />
      </If>
    </View>
  );
}

mount(() => (
  <Window id="main" title="agentui-nsh gallery" defaultSize={{ width: 1100, height: 800 }}>
    <If
      when={phone}
      else={
        <View class="flex-1 flex-row bg-background">
          <Nav />
          <Content />
        </View>
      }
    >
      <Phone />
    </If>
  </Window>
));
