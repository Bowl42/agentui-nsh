// Distinct bundled image sizes make full-source versus thumbnail selection observable after decoding.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import wide from "./acme-wide.png";
import pixel from "./paste-pixel.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => (
  <Window id="source-choice" title="Media sources">
    <View class={rootClass}>
      <MediaGallery testID="served" items={[{ src: wide.url, thumbnail: pixel.url, alt: "Full source" }]} />
      <MediaGallery
        testID="phone-generated"
        layout="flow"
        items={[
          { src: wide.url, width: 1536, height: 1024, alt: "Generated landscape", title: "Acme image" },
          { status: "pending", width: 1024, height: 1536, alt: "Generating portrait" },
        ]}
      />
    </View>
  </Window>
));
