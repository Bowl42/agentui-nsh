// Presents supplied portrait video dimensions without requiring recording playback.
import { mount, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => (
  <Window id="video-shape" title="Video shape">
    <Scroll class={rootClass}>
      <MediaGallery
        testID="portrait"
        items={[{ kind: "video", status: "done", title: "Acme portrait", width: 720, height: 1280 }]}
      />
      <MediaGallery
        testID="landscape"
        items={[{ kind: "video", status: "done", title: "Acme landscape", width: 1280, height: 720 }]}
      />
    </Scroll>
  </Window>
));
