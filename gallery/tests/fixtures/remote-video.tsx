// A caller-owned native video reports first-frame readiness while the remote surface keeps its old picture.
import { mount, View, Video, signal } from "nsh";
import { Window } from "nsh/desktop";
import { BrowserRemotePage, type BrowserRemoteInput } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
import { playbackSource } from "./playback-source";
const classes = { root: "flex-1 p-4", controls: "flex-row gap-2", video: "flex-1", report: "h-8 overflow-hidden" };
mount(() => {
  const mode = signal("pending"),
    firstFrame = signal(false),
    release = signal(false),
    time = signal(0),
    events = signal<BrowserRemoteInput[]>([]);
  const video = (
    <Video
      testID="caller-video"
      src={playbackSource}
      muted
      paused={false}
      controls={false}
      style={{ objectFit: "fill" }}
      class={classes.video}
      onProgress={(e) => {
        time.set(e.currentTime);
        if (e.currentTime > 0) firstFrame.set(true);
      }}
    />
  );
  const frame = {
    width: 800,
    height: 480,
    surface: video,
    get ready() {
      return firstFrame() && release();
    },
  };
  return (
    <Window id="main" title="Remote video">
      <View class={classes.root}>
        <View class={classes.controls}>
          <Button
            onPress={() => {
              mode.set("picture");
              release.set(false);
            }}
          >
            Picture
          </Button>
          <Button onPress={() => mode.set("video")}>Video</Button>
          <Button onPress={() => release.set(true)}>Release frame</Button>
        </View>
        <Text testID="time">{`${time()}`}</Text>
        <BrowserRemotePage
          title="Stream"
          remote={{
            get frame() {
              return mode() === "picture"
                ? { src: comparisonPicture(800, 480), width: 800, height: 480 }
                : mode() === "video"
                  ? frame
                  : undefined;
            },
          }}
          onInput={(event) => events.set([...events().slice(-10), event])}
        />
        <Text class={classes.report} testID="events">
          {JSON.stringify(events())}
        </Text>
      </View>
    </Window>
  );
});
