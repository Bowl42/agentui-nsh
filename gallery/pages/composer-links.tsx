// Deferred app metadata exercises pasted links without network requests.
import { signal, View } from "nsh";
import type { Page } from "../page";
import { Composer, type ComposerValue, type ComposerLink } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = {
  resolve: "Resolve",
  reject: "Reject",
  code: "Code paste policy",
  resolutions: "Resolutions",
  files: "Files",
};
// Top clearance above Composer for PasteAsBar, controls below it, matching
// agentui's story layout (src/stories/composer.stories.tsx:263,453 at af666c4).
const classes = { root: "px-4 pb-4 pt-14 gap-4", actions: "flex-row gap-2" };
export function ComposerLinksDemo() {
  const value = signal<ComposerValue>([]),
    sent = signal(""),
    calls = signal(0),
    files = signal(0),
    code = signal(false);
  let complete: ((link: ComposerLink | null) => void) | undefined;
  let url = "";
  return (
    <View class={classes.root}>
      <Composer
        rich
        oneLine={false}
        value={value()}
        onValueChange={value.set}
        attachmentPlacement="inline"
        resolveLink={(address) => {
          calls.set(calls() + 1);
          url = address;
          return new Promise((resolve) => {
            complete = resolve;
          });
        }}
        pasteAsFile={code() ? { minLength: 20 } : undefined}
        onAddFiles={(items) => {
          files.set(files() + items.length);
          return items.map((file, i) => ({ type: "attachment", id: `file-${i}`, name: file.name }));
        }}
        onSubmit={(next) => {
          sent.set(JSON.stringify(next));
          value.set([]);
        }}
      />
      <View class={classes.actions}>
        <Button onPress={() => complete?.({ type: "link", url, title: "Build guide" })}>{labels.resolve}</Button>
        <Button onPress={() => complete?.(null)}>{labels.reject}</Button>
        <Button onPress={() => code.set(true)}>{labels.code}</Button>
      </View>
      <Text>{`${labels.resolutions}: ${calls()}`}</Text>
      <Text>{`${labels.files}: ${files()}`}</Text>
      <Text>{JSON.stringify(value())}</Text>
      <Text>{sent()}</Text>
    </View>
  );
}
export const page: Page = {
  id: "composer-links",
  title: "Composer links",
  group: "components",
  render: () => <ComposerLinksDemo />,
};
