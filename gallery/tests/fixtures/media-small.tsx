// Standalone image stages keep controls readable independently of bitmap dimensions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const tiny = signal<"deferred" | "pending">("deferred");
  const normal = signal<"deferred" | "pending">("deferred");
  return (
    <Window id="main" title="Image stages">
      <View class={rootClass}>
        <MediaGallery
          testID="tiny"
          items={[
            {
              id: "synthetic",
              alt: "Synthetic image",
              width: 32,
              height: 32,
              status: tiny(),
              onLoadRequest: () => tiny.set("pending"),
            },
          ]}
        />
        <MediaGallery
          testID="normal"
          items={[
            {
              id: "normal",
              alt: "Normal image",
              width: 640,
              height: 480,
              status: normal(),
              onLoadRequest: () => normal.set("pending"),
            },
          ]}
        />
      </View>
    </Window>
  );
});
