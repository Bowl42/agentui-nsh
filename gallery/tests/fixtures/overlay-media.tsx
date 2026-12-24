// Overlay media controls share the real image editor and remain above its input surface.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer, ViewerOverlay } from "agentui-nsh";
import { Input } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
mount(() => {
  const selected = signal("one"),
    open = signal(true);
  return (
    <Window id="main" title="Overlay media">
      <ViewerOverlay
        open={open()}
        onOpenChange={open.set}
        items={[
          { id: "one", name: "First" },
          { id: "two", name: "Second" },
          { id: "three", name: "Third" },
        ]}
        selected={selected()}
        onSelect={selected.set}
        composer={<Input accessibilityLabel="Message" />}
      >
        <MediaViewer
          name={`${selected()}.png`}
          src={comparisonPicture(1600, 900)}
          versions={[{ src: comparisonPicture(1600, 900), alt: "Original" }]}
          details={["PNG"]}
          width={1600}
          height={900}
          onMark={() => {}}
        />
      </ViewerOverlay>
    </Window>
  );
});
