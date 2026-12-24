// agentui's ToolbarNarrow story: an image with its path, back, add to chat, download and the app's More items.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { DropdownMenuItem } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
const classes = { root: "flex-1" };
mount(() => (
  <Window id="main" title="Media narrow">
    <View class={classes.root}>
      <MediaViewer
        name="hero.png"
        path={[{ label: "public" }, { label: "assets" }]}
        src={comparisonPicture(1600, 1067)}
        width={1600}
        height={1067}
        alt="A placeholder image"
        details={["PNG", "412 KB"]}
        onBack={() => {}}
        onAddToChat={() => {}}
        download={() => {}}
        menu={<DropdownMenuItem>Copy path</DropdownMenuItem>}
      />
    </View>
  </Window>
));
