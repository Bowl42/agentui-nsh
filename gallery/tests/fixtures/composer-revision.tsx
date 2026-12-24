// Revisioned ComposerFace contracts: Save Secret with held echoes, stale
// attachment metadata delivery, word count, maxFiles, and interleaved edits.
import { mount, signal, host, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerTakeover, type ComposerAttachment, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";

const sentinel = "example-secret-sentinel";
const fileV1: ComposerAttachment = {
  type: "attachment",
  id: "a1",
  name: "spec.txt",
  detail: "v1",
  state: "error",
};
const fileV2: ComposerAttachment = {
  type: "attachment",
  id: "a1",
  name: "spec.txt",
  detail: "v2",
  state: "done",
};
const staleExtra: ComposerAttachment = {
  type: "attachment",
  id: "a2",
  name: "stale.txt",
  detail: "stale",
};

mount(() => {
  const state = signal<{ value: ComposerValue; revision: number }>({
    value: [`Use ${sentinel}`],
    revision: 0,
  });
  const hold = signal(false);
  const saved = signal(0);
  const opened = signal("");
  const counted = signal("");
  const sent = signal("");
  const requestPending = signal(false);
  let latestRev = 0;
  let capturedRev = 0;
  const held: { value: ComposerValue; revision: number }[] = [];
  host.on("agent-asks", () => requestPending.set(true));
  host.on("agent-clears", () => requestPending.set(false));

  return (
    <Window id="main" title="Composer revision">
      <View class="p-4 gap-3">
        <View class="flex-row flex-wrap gap-2">
          <Button
            onPress={() => {
              hold.set(true);
            }}
          >
            Hold echoes
          </Button>
          <Button
            onPress={() => {
              hold.set(false);
              while (held.length > 0) {
                state.set(held.pop()!);
              }
            }}
          >
            Flush echoes
          </Button>
          <Button
            onPress={() => {
              hold.set(false);
              held.length = 0;
              state.set({ value: [fileV1, "hi"], revision: latestRev });
            }}
          >
            Load attachment v1
          </Button>
          <Button
            onPress={() => {
              state.set({ value: [fileV2, "hi"], revision: latestRev });
            }}
          >
            Update attachment v2
          </Button>
          <Button
            onPress={() => {
              state.set({ value: [fileV1, staleExtra, "old words"], revision: 0 });
            }}
          >
            Deliver stale attachment
          </Button>
          <Button
            onPress={() => {
              capturedRev = latestRev;
            }}
          >
            Capture rev
          </Button>
          <Button
            onPress={() => {
              state.set({ value: ["Parent intent"], revision: capturedRev });
            }}
          >
            Deliver captured intent
          </Button>
        </View>
        <ComposerTakeover
          request={
            requestPending() ? (
              <View testID="takeover-request" focusable>
                <Text>Takeover request ready</Text>
              </View>
            ) : undefined
          }
          holdWhileTyping={1500}
        >
          <Composer
            rich
            oneLine={false}
            maxFiles={2}
            value={state().value}
            valueRevision={state().revision}
            onValueChange={(next, revision) => {
              const rev = revision ?? latestRev;
              latestRev = rev;
              if (hold()) {
                held.push({ value: [...next], revision: rev });
              } else {
                state.set({ value: next, revision: rev });
              }
            }}
            detectSecret={(text) => (text.includes(sentinel) ? { text: sentinel, name: "EXAMPLE_KEY" } : null)}
            onSaveSecret={() => {
              saved.set(saved() + 1);
              return [{ type: "mention", trigger: "$", id: "secret:example", label: "EXAMPLE_KEY" }];
            }}
            onAttach={() => {}}
            onOpenAttachment={(part) => opened.set(`${part.id}:${part.detail ?? ""}`)}
            countWords={(text) => {
              counted.set(text);
              return text.trim().split(/\s+/).filter(Boolean).length;
            }}
            onSubmit={(next) => sent.set(JSON.stringify(next))}
          />
        </ComposerTakeover>
        <Text>{`Saved: ${saved()}`}</Text>
        <Text>{`Opened: ${opened()}`}</Text>
        <Text>{`Counted: ${counted()}`}</Text>
        <Text>{`Sent: ${sent()}`}</Text>
      </View>
    </Window>
  );
});
