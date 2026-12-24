// Native PNG export fixture: caller-owned Blob input and Blob outputs, with no file IO.
import { mount, View, Image, signal, OffscreenCanvas, token } from "nsh";
import { Window } from "nsh/desktop";
import { markImages } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = {
  root: "gap-4 p-4",
  row: "flex-row gap-4",
  bytes: "h-1 overflow-hidden",
  image: "w-80 h-40 border border-border",
};
mount(() => {
  const bytes = signal(""),
    status = signal("Ready"),
    mask = signal(""),
    annotated = signal("");
  const run = async () => {
    try {
      const input = new OffscreenCanvas(400, 200);
      const cx = input.getContext("2d");
      cx.fillStyle = token("qr-background");
      cx.fillRect(0, 0, 400, 200);
      const source = await input.convertToBlob({ scale: 1 });
      const result = await markImages(
        source,
        [
          { kind: "rect", x: 20, y: 20, width: 60, height: 40 },
          { kind: "brush", points: [{ x: 300, y: 150 }], size: 20 },
        ],
        { edge: 200 },
      );
      const encode = async (blob: Blob) => {
        let binary = "";
        for (const byte of new Uint8Array(await blob.arrayBuffer())) binary += String.fromCharCode(byte);
        return btoa(binary);
      };
      bytes.set(JSON.stringify({ mask: await encode(result.mask), annotated: await encode(result.annotated) }));
      mask.set(URL.createObjectURL(result.mask));
      annotated.set(URL.createObjectURL(result.annotated));
      const m = await Image.getSize(mask()),
        a = await Image.getSize(annotated());
      status.set(`Mask ${m.width}×${m.height}; annotated ${a.width}×${a.height}`);
    } catch (e) {
      status.set(String(e));
    }
  };
  return (
    <Window id="main" title="Image export">
      <View class={classes.root}>
        <Button
          onPress={() => {
            void run();
          }}
        >
          Export marks
        </Button>
        <Text>{status()}</Text>
        <Text testID="png-bytes" class={classes.bytes}>
          {bytes()}
        </Text>
        <View class={classes.row}>
          <Image src={mask()} class={classes.image} />
          <Image src={annotated()} class={classes.image} />
        </View>
      </View>
    </Window>
  );
});
