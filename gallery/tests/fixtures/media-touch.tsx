// Caller-owned touch navigation uses the same image surface with and without marking capability.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
const classes = { root: "flex-1" };
mount(() => {
  const mark = signal(false),
    next = signal(0),
    previous = signal(0);
  return (
    <Window id="main" title="Media gestures">
      <View class={classes.root}>
        <Button onPress={() => mark.set(true)}>Markable</Button>
        <MediaViewer
          name="image.png"
          src={comparisonPicture(1600, 1067)}
          width={1600}
          height={1067}
          onMark={mark() ? () => {} : undefined}
          onNext={() => next.set(next() + 1)}
          onPrevious={() => previous.set(previous() + 1)}
        />
        <Text testID="navigation">{`${next()}:${previous()}`}</Text>
      </View>
    </Window>
  );
});
