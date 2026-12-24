// Isolates pending text paint so no spinner or caret can satisfy an animation assertion.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="pending-paint" title="Pending image">
    <View class={rootClass}>
      <MediaGallery
        testID="pending"
        items={[{ status: "pending", alt: "Acme generation", aspectRatio: 1, elapsed: "12s" }]}
      />
    </View>
  </Window>
));
