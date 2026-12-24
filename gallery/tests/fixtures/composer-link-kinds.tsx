// App-owned link metadata and icons feed the native chip hover card.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, composerText, type ComposerValue } from "agentui-nsh";
import { Icon, Text } from "agentui-nsh/ui";
const labels = { title: "Link kinds", description: "Build the app before publishing the release." };
mount(() => {
  const value = signal<ComposerValue>([
      "Fix ",
      {
        type: "link",
        url: "https://example.com/review/128",
        title: "#128 Theme tokens",
        detail: "Open",
        kind: "review",
      },
      " and close ",
      { type: "link", url: "https://example.com/issues/131", title: "#131", detail: "Bug", kind: "issue" },
      "\nsee ",
      {
        type: "link",
        url: "https://example.com/guide",
        title: "Building for Production",
        description: labels.description,
        fetched: "12:04",
      },
    ]),
    opened = signal("");
  return (
    <Window id="main" title={labels.title}>
      <View class="flex-1 p-4 gap-4 justify-end">
        <Composer
          rich
          attachmentPlacement="inline"
          value={value()}
          onValueChange={value.set}
          onSubmit={() => {}}
          onOpenLink={(link) => opened.set(link.url)}
          renderLinkIcon={(link) =>
            link.kind === "review" ? (
              <View testID="review-icon">
                <Icon name="Code" size="sm" />
              </View>
            ) : undefined
          }
        />
        <Text>{`Draft: ${composerText(value())}`}</Text>
        <Text>{`Opened: ${opened()}`}</Text>
      </View>
    </Window>
  );
});
