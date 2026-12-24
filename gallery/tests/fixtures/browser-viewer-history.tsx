// Files and image history retain selection while the tab provides the viewer name.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Browser, useBrowser } from "agentui-nsh";
import { comparisonPicture } from "../../pages/image-comparison";
const root = "flex-1";
mount(() => {
  const browser = useBrowser({
    defaultValue: {
      tabs: [
        {
          id: "files",
          index: 0,
          pages: [
            {
              id: "assets",
              title: "assets",
              content: { type: "files", view: "grid", files: [{ id: "hero.png", name: "hero.png" }] },
            },
          ],
        },
      ],
      active: "files",
    },
  });
  return (
    <Window id="main" title="Viewer history">
      <View class={root}>
        <Browser
          browser={browser}
          onOpenFile={(file) =>
            browser.navigate({
              id: file.id,
              title: file.name,
              content: { type: "image", src: comparisonPicture(1600, 900), alt: file.name },
            })
          }
        />
      </View>
    </Window>
  );
});
