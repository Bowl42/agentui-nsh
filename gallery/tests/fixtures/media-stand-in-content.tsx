// A dimensioned image keeps layered stand-ins and navigation while its full decode is pending.
// The viewer is the Rust one. Its latest image is an address, not an inline SVG: the Rust viewer
// reads an inline SVG's size from its markup at once (headless runs load no image), so it is never
// loading; an address loads as the host loads it. The getSize gate below is the TSX library's.
import { Image, View, effect, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
import wide from "./acme-wide.png";
const classes = { root: "flex-1" };
export function StandInDemo(props: { markable?: boolean }) {
  const pending: ((size: { width: number; height: number }) => void)[] = [];
  const getSize = Image.getSize;
  // Gate the app-side promise: a pending module mock also blocks nsh/test's next step.
  Image.getSize = () => new Promise((resolve) => pending.push(resolve));
  effect(() => () => {
    Image.getSize = getSize;
  });
  const decode = () => {
    Image.getSize = getSize;
    pending.splice(0).forEach((resolve) => resolve({ width: 1600, height: 1067 }));
  };
  const mark = signal(props.markable ?? false),
    back = signal(0);
  return (
    <Window id="main" title="Media stand-in">
      <View class={classes.root}>
        <Button onPress={() => mark.set(true)}>Markable</Button>
        <Button onPress={decode}>Finish decode</Button>
        <MediaViewer
          name="hero.png"
          src={wide.url}
          width={1600}
          height={1067}
          thumbnail={comparisonPicture(60, 40)}
          placeholder={comparisonPicture(30, 20)}
          details={["PNG", "412 KB"]}
          onBack={() => back.set(back() + 1)}
          onMark={mark() ? () => {} : undefined}
        />
        <Text testID="back-count">{back()}</Text>
      </View>
    </Window>
  );
}
