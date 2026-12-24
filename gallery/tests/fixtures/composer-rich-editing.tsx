// Controlled rich drafts exercise atomic deletion, delayed caller updates,
// cloned/transformed async callbacks, and intentional restoration.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const initial: ComposerValue = ["See ", { type: "mention", trigger: "@", id: "file:1", label: "app.ts" }];
  const state = signal<{ value: ComposerValue; revision: number }>({ value: initial, revision: 0 }),
    sent = signal(""),
    slow = signal(false),
    holdMode = signal<"none" | "clone" | "trim">("none");
  let latestRevision = 0;
  let held: { value: ComposerValue; revision: number } | undefined;
  let saved: { value: ComposerValue; revision: number } | undefined;
  const setIntent = (value: ComposerValue) => {
    state.set({ value, revision: latestRevision });
  };
  return (
    <Window id="main" title="Rich editing">
      <View class="p-4 gap-3">
        <View class="flex-row flex-wrap gap-2">
          <Button onPress={() => setIntent(["See ", { type: "mention", trigger: "@", id: "file:1", label: "app.ts" }])}>
            Restore mention
          </Button>
          <Button
            onPress={() => {
              setIntent([]);
              slow.set(true);
              holdMode.set("none");
              held = undefined;
            }}
          >
            Slow caller
          </Button>
          <Button
            onPress={() => {
              setIntent([]);
              slow.set(false);
              holdMode.set("none");
              held = undefined;
            }}
          >
            Clear
          </Button>
          <Button
            onPress={() => {
              setIntent([]);
              slow.set(false);
              held = undefined;
              holdMode.set("clone");
            }}
          >
            Hold cloned first
          </Button>
          <Button
            onPress={() => {
              slow.set(false);
              held = undefined;
              holdMode.set("trim");
            }}
          >
            Hold trimmed next
          </Button>
          <Button
            onPress={() => {
              if (held) {
                const next = held;
                held = undefined;
                state.set(next);
              }
            }}
          >
            Flush held
          </Button>
          <Button
            onPress={() => {
              if (saved) state.set({ value: saved.value, revision: saved.revision });
            }}
          >
            Deliver saved stale
          </Button>
          <Button
            onPress={() => {
              if (saved) setIntent(saved.value);
            }}
          >
            Restore saved
          </Button>
        </View>
        <Composer
          rich
          value={state().value}
          valueRevision={state().revision}
          onValueChange={(next, revision) => {
            const rev = revision ?? latestRevision;
            latestRevision = rev;
            if (!saved && next.length > 0 && next[0] === "first") saved = { value: next, revision: rev };
            if (holdMode() === "clone") {
              holdMode.set("none");
              held = { value: [...next], revision: rev };
            } else if (holdMode() === "trim") {
              holdMode.set("none");
              held = {
                value: next.map((part) => (typeof part === "string" ? part.trimEnd() : part)),
                revision: rev,
              };
            } else if (slow()) {
              const cloned: ComposerValue = [...next];
              setTimeout(() => state.set({ value: cloned, revision: rev }), 80);
            } else {
              state.set({ value: next, revision: rev });
            }
          }}
          onSubmit={(next) => sent.set(JSON.stringify(next))}
        />
        <Text testID="value">{JSON.stringify(state().value)}</Text>
        <Text testID="sent">{sent()}</Text>
        <Text testID="sent-echo">{`sent:${sent()}`}</Text>
      </View>
    </Window>
  );
});
