// Native shelf, takeover and voice state fixture; audio remains caller-owned.
import { signal, View } from "nsh";
import {
  Composer,
  ComposerShelf,
  ComposerShelfBar,
  ComposerShelfTab,
  ComposerTakeover,
  type ComposerValue,
} from "agentui-nsh";
import { Button, IconButton } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", stack: "gap-0" };
export function Extras() {
  const value = signal<ComposerValue>(["Keep this draft"]);
  const pending = signal(false);
  const aside = signal(false);
  const voice = signal(false);
  const muted = signal(false);
  const warning = signal(true);
  const count = signal(3);
  return (
    <View class={classes.root}>
      <Button
        onPress={() => {
          setTimeout(() => pending.set(true), 400);
        }}
      >
        Request soon
      </Button>
      <Button onPress={() => pending.set(false)}>Resolve</Button>
      <Button onPress={() => count.set(count() + 1)}>Stash a draft</Button>
      <ComposerTakeover
        request={pending() ? <Button onPress={() => pending.set(false)}>Allow once</Button> : undefined}
        status="Needs your approval"
        aside={aside()}
        onAsideChange={aside.set}
        holdWhileTyping={800}
      >
        <Composer
          value={value()}
          onValueChange={value.set}
          onSubmit={() => value.set([])}
          voice={<IconButton icon="Mic01" label="Voice input" onPress={() => voice.set(true)} />}
          voiceMode={
            voice()
              ? { state: "listening", muted: muted(), onMutedChange: muted.set, onEnd: () => voice.set(false) }
              : undefined
          }
          shelves={
            <View class={classes.stack}>
              <ComposerShelfTab count={count()} onPress={() => {}}>
                Stash
              </ComposerShelfTab>
              <If when={warning()}>
                <ComposerShelf>
                  <ComposerShelfBar
                    detail="It won't ask first."
                    actions={
                      <Button variant="ghost" onPress={() => warning.set(false)}>
                        Dismiss
                      </Button>
                    }
                  >
                    Full access kept from your last chat.
                  </ComposerShelfBar>
                </ComposerShelf>
              </If>
            </View>
          }
        />
      </ComposerTakeover>
      <Button onPress={() => value.set([])}>Clear draft</Button>
    </View>
  );
}

import type { Page } from "../page";
export const page: Page = {
  id: "composer-extras",
  title: "Composer states",
  group: "components",
  render: () => <Extras />,
};
