// Source Slider keyboard, range, vertical and fractional controlled stories.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Slider, Text } from "agentui-nsh/ui";
// agentui's idiom: base-ui's `onValueChange` and `orientation` (the TSX library's onChange and axis).
type SliderValue = number | number[];
const classes = { root: "p-4 gap-4" };
mount(() => {
  const volume = signal<SliderValue>(50);
  const range = signal<SliderValue>([25, 50]);
  const bass = signal<SliderValue>(50);
  const temperature = signal<SliderValue>([0.3, 0.7]);
  return (
    <Window id="main" title="Slider stories" defaultSize={{ width: 640, height: 600 }}>
      <View class={classes.root}>
        <Slider defaultValue={50} accessibilityLabel="Volume" onValueChange={(e) => volume.set(e.value)} />
        <Text>{`Volume: ${volume()}`}</Text>
        <Slider
          defaultValue={[25, 50]}
          step={5}
          startAccessibilityLabel="Minimum price"
          accessibilityLabel="Maximum price"
          onValueChange={(e) => range.set(e.value)}
        />
        <Text>{`Range: ${JSON.stringify(range())}`}</Text>
        <Slider
          orientation="vertical"
          defaultValue={50}
          accessibilityLabel="Bass"
          onValueChange={(e) => bass.set(e.value)}
        />
        <Text>{`Bass: ${bass()}`}</Text>
        <Slider
          value={temperature()}
          min={0}
          max={1}
          step={0.1}
          startAccessibilityLabel="Minimum temperature"
          accessibilityLabel="Maximum temperature"
          onValueChange={(e) => temperature.set(e.value)}
        />
        <Text>{`Temperature: ${Array.isArray(temperature()) ? (temperature() as [number, number]).map((v) => v.toFixed(1)).join(", ") : ""}`}</Text>
        <Slider testID="disabled" disabled defaultValue={50} accessibilityLabel="Disabled volume" />
      </View>
    </Window>
  );
});
