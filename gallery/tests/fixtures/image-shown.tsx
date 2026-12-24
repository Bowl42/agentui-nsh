// Caller-supplied marks and alpha mask share native image coordinates; the highlight fades automatically.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { ImageEditor } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
const classes = { root: "flex-1 p-4" };
const mask =
  "data:image/svg+xml," +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="900"><rect width="1600" height="900"/></svg>',
  );
mount(() => {
  const shown = signal(false);
  return (
    <Window id="main" title="Shown marks">
      <View class={classes.root}>
        <Button onPress={() => shown.set(true)}>Show highlight</Button>
        <View style={{ width: 800, height: 450 }}>
          <ImageEditor
            viewer
            hideZoomControls
            src={comparisonPicture(1600, 900)}
            alt="Sample image"
            width={1600}
            height={900}
            marks={[{ kind: "rect", x: 400, y: 200, width: 400, height: 200 }]}
            highlight={shown() ? mask : undefined}
          />
        </View>
      </View>
    </Window>
  );
});
