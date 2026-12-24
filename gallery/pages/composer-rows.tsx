// Optional row variants keep files outside the editor while native controls own focus and activation.
import { signal, View } from "nsh";
import type { Page } from "../page";
import { Composer, type ComposerValue, type ComposerAttachment } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import picture from "../tests/fixtures/acme-wide.png";
const labels = { empty: "Empty row", tiles: "Tiles", opened: "Opened", retried: "Retried" };
const classes = { root: "p-4 gap-4", toolbar: "flex-row gap-2" };
const files: ComposerAttachment[] = Array.from({ length: 7 }, (_, i) => ({
  type: "attachment",
  id: `file-${i}`,
  name: `notes-${i + 1}.pdf`,
  detail: "12 pages",
}));
export function ComposerRowsDemo() {
  const variant = signal<"chip" | "tiles">("chip"),
    value = signal<ComposerValue>([...files, "Review the files"]),
    opened = signal(""),
    retried = signal(""),
    sent = signal("");
  return (
    <View class={classes.root}>
      <View class={classes.toolbar}>
        <Button
          onPress={() => {
            variant.set("tiles");
            value.set(["Review the files"]);
          }}
        >
          {labels.empty}
        </Button>
        <Button
          onPress={() => {
            variant.set("tiles");
            value.set([
              ...Array.from({ length: 9 }, (_, i): ComposerAttachment => ({
                type: "attachment",
                id: `image-${i}`,
                name: `Screenshot ${i + 1}.png`,
                preview: picture.url,
                state: i === 0 ? "uploading" : i === 1 ? "error" : "done",
                progress: 0.62,
                detail: i === 1 ? "Too large · 48 MB" : "64 × 64",
              })),
              ...files,
              "Review the files",
            ]);
          }}
        >
          {labels.tiles}
        </Button>
      </View>
      <Composer
        value={value()}
        onValueChange={value.set}
        onSubmit={(next) => sent.set(JSON.stringify(next))}
        attachmentVariant={variant()}
        oneLine={false}
        pickFiles={async () =>
          [
            "hero.png",
            "spec.pdf",
            "notes.txt",
            "mock.png",
            "pricing.tsx",
            "chart.png",
            "logo.png",
            "architecture.pdf",
            "release.txt",
            "data.csv",
          ].map((name) => new File(["sample"], name, { type: name.endsWith(".png") ? "image/png" : "text/plain" }))
        }
        onAddFiles={(items) =>
          items.map((file, i) => ({
            type: "attachment",
            id: `picked-${i}`,
            name: file.name,
            preview: file.type === "image/png" ? picture.url : undefined,
            state: i === 3 ? "uploading" : i === 6 ? "error" : "done",
            progress: i === 3 ? 0.62 : undefined,
            detail: i === 6 ? "Too large · 48 MB" : undefined,
          }))
        }
        onOpenAttachment={(part) => opened.set(part.id)}
        onRetryAttachment={(part) => retried.set(part.id)}
      />
      <Text>{`${labels.opened}: ${opened()}`}</Text>
      <Text>{`${labels.retried}: ${retried()}`}</Text>
      <Text>{sent()}</Text>
    </View>
  );
}
export const page: Page = {
  id: "composer-rows",
  title: "Composer rows",
  group: "components",
  render: () => <ComposerRowsDemo />,
};
