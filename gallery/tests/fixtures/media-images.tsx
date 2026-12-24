// Native media version, comparison and marking states use caller-owned local pictures.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { MediaViewer } from "agentui-nsh";
import { Button, Text, Icon } from "agentui-nsh/ui";
import { comparisonPicture } from "../../pages/image-comparison";
const classes = { root: "flex-1", choices: "flex-row flex-wrap gap-2", image: "flex-1 min-h-0" };
mount(() => {
  const mode = signal("versions"),
    sent = signal(""),
    next = signal(0),
    previous = signal(0);
  const image = comparisonPicture(1600, 1067),
    original = comparisonPicture(1200, 800),
    middle = comparisonPicture(1400, 1000, true);
  return (
    <Window id="main" title="Media images">
      <View class={classes.root}>
        <View class={classes.choices}>
          <Each of={["versions", "comparing", "marks", "icon", "plain", "siblings", "no-path", "opaque"]}>
            {(item) => <Button onPress={() => mode.set(item())}>{item()}</Button>}
          </Each>
        </View>
        <MediaViewer
          class={classes.image}
          name="hero.png"
          src={image}
          alt="Latest image"
          transparent={mode() === "opaque" ? false : undefined}
          when="12:04"
          details={["PNG", "412 KB"]}
          start={mode() === "no-path" ? null : undefined}
          versions={[
            { src: original, alt: "Original image", when: "11:40" },
            { src: middle, alt: "Middle image", when: "12:01", highlight: original },
          ]}
          comparing={mode() === "comparing" ? true : undefined}
          marks={mode() === "marks" ? [{ kind: "rect", x: 140, y: 150, width: 520, height: 48 }] : undefined}
          onMark={
            mode() === "versions" || mode() === "icon" || mode() === "opaque"
              ? (marks, size, version) => {
                  sent.set(JSON.stringify({ marks, size, version }));
                }
              : undefined
          }
          markIcon={
            mode() === "icon" ? (
              <View testID="custom-mark-icon">
                <Icon name="LassoTool01" />
              </View>
            ) : undefined
          }
          position={mode() === "siblings" ? { index: 30, count: 60 } : undefined}
          onNext={mode() === "siblings" ? () => next.set(next() + 1) : undefined}
          onPrevious={mode() === "siblings" ? () => previous.set(previous() + 1) : undefined}
        />
        <Text testID="sent">{sent()}</Text>
        <Text testID="navigation">{`Next ${next()}, previous ${previous()}`}</Text>
      </View>
    </Window>
  );
});
