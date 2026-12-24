// Local media exercises agentui's two overlay tool islands and phone marking without file access.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer, ViewerOverlay } from "agentui-nsh";
import { Button, Input, DropdownMenuItem } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
const root = "flex-1";
mount(() => {
  const open = signal(false);
  return (
    <Window id="main" title="Media overlay">
      <View class={root}>
        <Button onPress={() => open.set(true)}>Open</Button>
        <ViewerOverlay
          open={open()}
          onOpenChange={open.set}
          items={[{ id: "image", name: "Image" }]}
          selected="image"
          onSelect={() => {}}
          composer={<Input accessibilityLabel="Message" testID="message" />}
          onOpenInPanel={() => {}}
        >
          <MediaViewer
            name="hero.png"
            src={comparisonPicture(1600, 900)}
            alt="Image"
            onMark={() => {}}
            download={() => {}}
            actions={
              <Button size="sm" variant="ghost">
                Show in library
              </Button>
            }
            menu={<DropdownMenuItem>Open in Preview</DropdownMenuItem>}
          />
        </ViewerOverlay>
      </View>
    </Window>
  );
});
