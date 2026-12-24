// Native decode failures keep the media frame and its caller recovery action.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
const classes = { root: "flex-1" };
mount(() => {
  const retries = signal(0);
  return (
    <Window id="main" title="Media failure">
      <View class={classes.root}>
        <MediaViewer name="image.png" src="data:image/png;base64,AAAA" onRetry={() => retries.set(retries() + 1)} />
        <Text>{`Retries ${retries()}`}</Text>
      </View>
    </Window>
  );
});
