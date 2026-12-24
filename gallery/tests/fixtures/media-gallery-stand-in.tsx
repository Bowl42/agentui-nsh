// Holds the full source and its decode completion at the caller boundary so native stand-in layers stay observable.
import { effect, Image, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { MediaGallery } from "agentui-nsh";
import { Button } from "agentui-nsh/ui";
import wide from "./acme-wide.png";
import pixel from "./paste-pixel.png";
const rootClass = "flex-1 bg-background p-4 gap-4";
mount(() => {
  const released = signal(false);
  let decoded = false;
  const pending: (() => void)[] = [];
  const prefetch = Image.prefetch;
  Image.prefetch = (src) =>
    decoded
      ? prefetch(src)
      : new Promise<void>((resolve) => pending.push(() => void prefetch(src).then(resolve, resolve)));
  effect(() => () => {
    Image.prefetch = prefetch;
  });
  const finishDecode = () => {
    decoded = true;
    Image.prefetch = prefetch;
    pending.splice(0).forEach((release) => release());
  };
  return (
    <Window id="stand-in" title="Image stand-in">
      <View class={rootClass}>
        <MediaGallery
          items={[
            {
              status: "done",
              src: released() ? wide.url : undefined,
              thumbnail: pixel.url,
              placeholder: pixel.url,
              alt: "Acme image",
              width: 1600,
              height: 900,
            },
          ]}
        />
        <Button onPress={() => released.set(true)}>Release full source</Button>
        <Button onPress={finishDecode}>Finish decode</Button>
      </View>
    </Window>
  );
});
