// A missing local asset preserves the failed thumbnail name and the viewer's known image shape.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="image-failed" title="Failed image">
    <View class={rootClass}>
      <MediaGallery items={[{ src: "asset:/missing-image.png", alt: "Acme failed image", width: 1600, height: 900 }]} />
    </View>
  </Window>
));
