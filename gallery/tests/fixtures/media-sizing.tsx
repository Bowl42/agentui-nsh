// Exercises image aspect ratios under width constraints and native caller-owned media opening.
import { mount, Scroll, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery, type MediaImage } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
import wideImage from "./acme-wide.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
const tallMetadataClass = "h-96";
const narrowClass = "w-60";
const image = { src: wideImage.url, alt: "Acme wide image", width: 1600, height: 900 };
const choices: MediaImage[] = [0, 1, 2].map((i) => ({ ...image, alt: `Sample ${i}` }));
mount(() => {
  const opened = signal("none");
  return (
    <Window id="sizing" title="Media sizing">
      <Scroll class={rootClass}>
        <MediaGallery testID="single" items={[image]} />
        <MediaGallery
          testID="own-height"
          items={[
            {
              ...image,
              alt: "Own height",
              end: (
                <View class={tallMetadataClass}>
                  <Text>Tall metadata region</Text>
                </View>
              ),
            },
          ]}
        />
        <View class={narrowClass}>
          <MediaGallery testID="narrow" items={[{ ...image, alt: "Narrow image" }]} />
        </View>
        <MediaGallery testID="natural" items={[{ src: wideImage.url, alt: "Natural image" }]} />
        <MediaGallery testID="small" items={[{ ...image, alt: "Small image", width: 64, height: 36 }]} />
        <MediaGallery
          items={choices}
          onOpen={(item, index) => opened.set(`${item === choices[index]} ${index} ${item.alt}`)}
        />
        <Text>{`Opened ${opened()}`}</Text>
      </Scroll>
    </Window>
  );
});
