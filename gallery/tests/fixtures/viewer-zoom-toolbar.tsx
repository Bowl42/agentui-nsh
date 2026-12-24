// A TSX app's ViewerZoom in the Rust frame's toolbar (its `zoom` slot), and one in its status bar
// (`controls`): in the toolbar the percent alone with in and out in its menu; in the status bar
// out, the percent and in.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ViewerFrame, ViewerZoom } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1 p-4" };
mount(() => {
  const zoom = signal(1);
  return (
    <Window id="main" title="Viewer zoom">
      <View class={classes.root}>
        <ViewerFrame
          name="plan.png"
          facts={["PNG"]}
          statusBar
          zoom={<ViewerZoom zoom={zoom()} onZoomChange={(e) => zoom.set(e.value)} testID="toolbar-zoom" />}
          controls={<ViewerZoom zoom={zoom()} onZoomChange={(e) => zoom.set(e.value)} testID="status-zoom" />}
        >
          <Text>{`zoom ${zoom()}`}</Text>
        </ViewerFrame>
      </View>
    </Window>
  );
});
