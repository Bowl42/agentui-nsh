// Native fixture keeps the compact request and review in measurable windows.
import { mount, signal, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Button } from "agentui-nsh/ui";
import { RequestExample } from "../../pages/agent-request";
import { RequestReviewExample } from "../../pages/agent-request-review";
const layout = { root: "p-4 gap-4 bg-background flex-1", scroll: "flex-1" };
mount(() => {
  const review = signal(true);
  return (
    <Window id="main" title="Agent request fixture" defaultSize={{ width: 640, height: 800 }}>
      <View class={layout.root}>
        <Button variant="outline" onPress={() => review.set(!review())}>
          Switch examples
        </Button>
        <If
          when={review()}
          else={
            <Scroll testID="fixture-scroll" class={layout.scroll}>
              <RequestExample />
            </Scroll>
          }
        >
          <RequestReviewExample />
        </If>
      </View>
    </Window>
  );
});
