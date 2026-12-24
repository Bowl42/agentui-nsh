// Gallery exercises the native viewer frame, app actions and unsupported state.
import { signal, View } from "nsh";
import { ViewerFrame, ViewerUnsupported, ViewerStatusButton } from "agentui-nsh";
import { Text, DropdownMenuItem } from "agentui-nsh/ui";
import { type Page } from "../page";
const frame = "h-96";
function Demo() {
  const action = signal("Ready");
  return (
    <View class={frame}>
      <ViewerFrame
        name="notes.txt"
        path={[{ label: "acme", onSelect: () => action.set("Folder selected") }, { label: "docs" }]}
        onBack={() => action.set("Back selected")}
        onAddToChat={() => action.set("Added to chat")}
        download={() => action.set("Download requested")}
        controls={<ViewerStatusButton>Wrap</ViewerStatusButton>}
        facts={["Text", "1.2 KB"]}
        position={{ index: 3, count: 7 }}
        onPrevious={() => action.set("Previous requested")}
        onNext={() => action.set("Next requested")}
        menu={<DropdownMenuItem onPress={() => action.set("Path copied")}>Copy path</DropdownMenuItem>}
      >
        <ViewerUnsupported />
        <Text testID="viewer-result">{action()}</Text>
      </ViewerFrame>
    </View>
  );
}
export const page: Page = { id: "viewer", title: "Viewer", group: "components", render: () => <Demo /> };
