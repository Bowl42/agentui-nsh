// Sent draft chips use fake application records and app-owned link opening.
import { signal, View } from "nsh";
import type { Page } from "../page";
import { ComposerMessage, type ComposerValue } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import picture from "../tests/fixtures/acme-wide.png";
const classes = { root: "p-4 gap-4", bubble: "w-112 max-w-full rounded-(--radius-xl) bg-muted px-3 py-2" };
const value: ComposerValue = [
  "Make ",
  { type: "attachment", id: "image", name: "hero.png", preview: picture.url },
  " match ",
  { type: "attachment", id: "spec", name: "spec.pdf" },
  " per ",
  { type: "link", url: "https://example.com/guide", title: "Build guide" },
  ".",
];
export function ComposerMessageDemo() {
  const opened = signal("");
  return (
    <View class={classes.root}>
      <View class={classes.bubble}>
        <ComposerMessage
          value={value}
          onOpen={(part) => opened.set(part.type === "attachment" ? part.id : part.type)}
          onOpenLink={(link) => opened.set(link.url)}
        />
      </View>
      <Text>{`Opened: ${opened()}`}</Text>
    </View>
  );
}
export const page: Page = {
  id: "composer-message",
  title: "Sent composer message",
  group: "components",
  render: () => <ComposerMessageDemo />,
};
