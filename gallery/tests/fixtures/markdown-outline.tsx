// Mirrors the source Beside story: the outline discovers and follows rendered Markdown without geometry inputs.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown, type MarkdownHeading, MessageOutline } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const rootClass = "flex-1 bg-background p-4 gap-2";
const prose = "Acme release notes explain the sample changes.\n\n".repeat(18);
const initial = ["Summary", "Performance", "Upgrade", "Next steps"]
  .map((title) => `## ${title}\n\n${prose}`)
  .join("\n");
mount(() => {
  const source = signal(initial),
    headings = signal<readonly MarkdownHeading[]>([]);
  return (
    <Window id="main" title="Markdown outline">
      <View class={rootClass}>
        <Button onPress={() => source.set("## Introduction\n\nA new introduction.\n\n" + initial)}>
          Prepend heading
        </Button>
        <Button onPress={() => source.set("## Only\n\nA short answer.")}>Replace answer</Button>
        <Text testID="heading-report">
          {headings()
            .map((h) => `${h.id}:${h.level}:${h.layout ? "measured" : "pending"}`)
            .join(",")}
        </Text>
        <MessageOutline testID="outline">
          <Markdown testID="answer" onHeadings={headings.set}>
            {source()}
          </Markdown>
        </MessageOutline>
      </View>
    </Window>
  );
});
