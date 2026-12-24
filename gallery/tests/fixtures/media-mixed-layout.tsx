// Consecutive thumbnails share a row while each recording starts a new visual row.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import wide from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="mixed-layout" title="Mixed media">
    <View class={rootClass}>
      <MediaGallery
        testID="mixed"
        items={[
          { src: wide.url, alt: "First screenshot" },
          { src: wide.url, alt: "Second screenshot" },
          { kind: "video", status: "pending", title: "Acme video", width: 1280, height: 720 },
          { kind: "audio", status: "pending", title: "Acme recording" },
        ]}
      />
    </View>
  </Window>
));
