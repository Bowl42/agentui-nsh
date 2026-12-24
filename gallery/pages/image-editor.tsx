// The source editor stories, with caller-owned marks and deterministic local imagery and failures.
import { View, signal } from "nsh";
import { ImageEditor, type ImageMark } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "./image-comparison";
import type { Page } from "../page";
const classes = {
  root: "gap-3",
  controls: "flex-row flex-wrap gap-2",
  frame: "h-96 border border-border rounded-(--radius-lg) overflow-hidden",
};
export const page: Page = {
  id: "image-editor",
  title: "Image editor",
  group: "components",
  render: () => <EditorDemo />,
};
function EditorDemo() {
  const mode = signal("edit"),
    narrow = signal(false),
    result = signal("No marks sent"),
    count = signal(0);
  const picture = comparisonPicture(1600, 900);
  const submit = async (marks: ImageMark[], size: { width: number; height: number }) => {
    await new Promise((resolve) => setTimeout(resolve, 200));
    if (mode() === "failure") throw new Error("The edit could not be prepared. Try again in a minute.");
    if (mode() === "silent") throw new Error("");
    count.set(count() + 1);
    result.set(JSON.stringify({ marks, size }));
  };
  return (
    <View class={classes.root}>
      <View class={classes.controls}>
        <Button variant="outline" onPress={() => mode.set("edit")}>
          Editable
        </Button>
        <Button variant="outline" onPress={() => mode.set("view")}>
          View only
        </Button>
        <Button variant="outline" onPress={() => mode.set("failure")}>
          Action fails
        </Button>
        <Button variant="outline" onPress={() => mode.set("silent")}>
          Silent failure
        </Button>
        <Button variant="outline" onPress={() => mode.set("failed")}>
          Broken image
        </Button>
        <Button variant="outline" onPress={() => mode.set("shown")}>
          Shown marks
        </Button>
        <Button variant="outline" onPress={() => narrow.set(!narrow())}>
          Narrow frame
        </Button>
        <Button variant="outline" onPress={() => mode.set("labels")}>
          Custom labels
        </Button>
      </View>
      <View class={classes.frame} style={{ width: narrow() ? 360 : undefined }}>
        <ImageEditor
          src={mode() === "failed" ? "data:image/png;base64,AAAA" : picture}
          alt="A circle on gray"
          width={1600}
          height={900}
          onMark={mode() === "view" || mode() === "shown" ? undefined : submit}
          highlight={
            mode() === "shown"
              ? "data:image/svg+xml," +
                encodeURIComponent(
                  '<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900"><path fill="black" fill-rule="evenodd" d="M0 0H1600V900H0Z M400 200V400H800V200Z"/></svg>',
                )
              : undefined
          }
          marks={mode() === "shown" ? [{ kind: "rect", x: 400, y: 200, width: 400, height: 200 }] : undefined}
          labels={
            mode() === "labels"
              ? { toolbar: "Picture", zoomIn: "Enlarge", mark: "Select area", zoom: (n) => `Zoom ${n}` }
              : undefined
          }
          actions={
            <Button variant="ghost" size="sm" onPress={() => result.set("Download requested")}>
              Download
            </Button>
          }
        />
      </View>
      <Text>{`Sent: ${count()}`}</Text>
      <Text testID="image-editor-result">{result()}</Text>
    </View>
  );
}
