// Real native image and video galleries exercise retained outputs through both work folds.
import { mount, signal, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { AgentTurn, type AgentTurnPart } from "agentui-nsh";
import { MediaGallery } from "agentui-nsh";
import { Text, Button, Icon } from "agentui-nsh/ui";
import wide from "./acme-wide.png";
import { playbackSource } from "./playback-source";
const rootClass = "flex-1 bg-background p-4 gap-3";
const image = (alt: string, width = 1920, height = 1080) => ({ src: wide.url, alt, width, height });
const shot = (id: string, items: ReturnType<typeof image>[]): AgentTurnPart => ({
  type: "tool",
  id,
  status: "done",
  title: `Took ${id}`,
  media: () => <MediaGallery testID={`gallery-${id}`} items={items} />,
});
const decision: AgentTurnPart = {
  type: "decision",
  icon: () => <Icon name="SecurityCheck" />,
  id: "decision",
  title: "Answered: Which branch? · main",
  meta: "By you",
  details: () => <Text>Which branch?</Text>,
};
const command = (id: string, status: "running" | "done" = "done"): AgentTurnPart => ({
  type: "tool",
  id,
  kind: "command",
  command: `acme ${id}`,
  status,
  output: status === "done" ? "Passed" : "",
});
const answer: AgentTurnPart = { type: "content", id: "answer", content: () => <Text>The page is ready.</Text> };
function parts(mode: string): AgentTurnPart[] {
  if (mode === "shapes")
    return [
      shot("desktop", [image("Desktop")]),
      shot("phone", [image("Phone", 390, 844)]),
      shot("phone-two", [image("Phone signed in", 390, 844)]),
      shot("pair", [image("Before"), image("After")]),
      answer,
    ];
  if (mode === "side-by-side")
    return [shot("first", [image("Empty list", 1080, 2400)]), shot("second", [image("Orders", 1080, 2400)]), answer];
  if (mode === "media")
    return [
      command("open"),
      shot("screenshots", [image("Pricing page"), image("Pricing mobile")]),
      command("chart"),
      {
        type: "content",
        id: "answer",
        content: () => (
          <View class="gap-3">
            <Text>Build times:</Text>
            <MediaGallery items={[image("Build times")]} />
            <MediaGallery
              items={[{ kind: "video", src: playbackSource, width: 1600, height: 900, title: "deploy.mp4" }]}
            />
          </View>
        ),
      },
    ];
  if (mode === "under-way")
    return [
      command("lint"),
      {
        type: "tool",
        id: "agent",
        kind: "agent",
        status: "running",
        title: "Exploring the CI config",
        progress: "Reading config.json",
      },
      answer,
    ];
  if (mode === "running")
    return [
      { type: "tool", id: "earlier-read", kind: "read", path: "package.json", status: "done" },
      command("lint"),
      decision,
      { type: "content", id: "between", content: () => <Text>Checking the build next.</Text> },
      { type: "tool", id: "live-read", kind: "read", path: "config.ts", status: "done" },
      command("build", "running"),
    ];
  return [
    command("lint"),
    decision,
    shot("screenshots", [image("Pricing page"), image("Pricing mobile")]),
    command("test"),
    answer,
  ];
}
mount(() => {
  const mode = signal("shapes");
  return (
    <Window id="main" title="Retained media">
      <Scroll class={rootClass}>
        <View class="flex-row gap-2 flex-wrap">
          {["shapes", "side-by-side", "media", "kept", "running", "under-way"].map((value) => (
            <Button onPress={() => mode.set(value)}>{value}</Button>
          ))}
        </View>
        <Each of={[mode()]} key={(value) => value}>
          {(value) => (
            <AgentTurn id="turn" status={value() === "running" ? "running" : "done"} parts={parts(value())} />
          )}
        </Each>
      </Scroll>
    </Window>
  );
});
