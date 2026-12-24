// Caller-provided links keep their semantics; fromLabel supplies their spoken name to row actions.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerQueue } from "agentui-nsh";
import { ButtonLink, Text } from "agentui-nsh/ui";
const sender = "Review agent in another session with a long name";
mount(() => {
  const opened = signal(false);
  return (
    <Window id="main" title="Queue sender">
      <View class="p-4 gap-4">
        <ComposerQueue
          items={[
            {
              id: "review",
              text: "Please check the sample before tagging",
              fromLabel: sender,
              from: (
                <ButtonLink
                  href="/review"
                  openWith="app"
                  onOpen={() => opened.set(true)}
                  variant="link"
                  class="min-w-0 max-w-full"
                >
                  {sender}
                </ButtonLink>
              ),
            },
          ]}
          onEdit={() => {}}
          onUpdate={() => {}}
          // agentui offers the manager where the queue can be reordered (or is long).
          onReorder={() => {}}
        />
        <Text>{opened() ? "Sender opened" : "Sender idle"}</Text>
      </View>
    </Window>
  );
});
