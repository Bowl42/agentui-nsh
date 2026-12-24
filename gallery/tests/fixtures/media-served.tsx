// Distinct missing thumbnail and available full image make the grid-to-viewer source choice observable.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import wide from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="served-grid" title="Served grid">
    <View class={rootClass}>
      <MediaGallery
        items={[
          { src: wide.url, thumbnail: "asset:/missing-thumbnail.png", alt: "Full image" },
          { src: wide.url, alt: "Other image" },
        ]}
      />
    </View>
  </Window>
));
