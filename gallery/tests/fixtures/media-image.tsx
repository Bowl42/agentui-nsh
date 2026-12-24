// A transparent local image exercises edge-to-edge fitting and the native checkerboard in both appearances.
import { mount, View, token } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
const classes = { root: "flex-1" };
const source = () =>
  "data:image/svg+xml," +
  encodeURIComponent(
    `<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="1067"><rect x="40" y="40" width="1520" height="987" fill="${token("muted-foreground")}"/></svg>`,
  );
mount(() => (
  <Window id="main" title="Image viewer">
    <View class={classes.root}>
      <MediaViewer
        name="hero.png"
        src={source()}
        width={1600}
        height={1067}
        alt="A neutral panel"
        details={["PNG", "412 KB"]}
      />
    </View>
  </Window>
));
