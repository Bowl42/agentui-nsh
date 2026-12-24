// The spike's shell: a toolbar of scenario actions, a status line the tests
// read, and the conversation view under test (Scroll or List), remounted when
// the conversation switches.
import { cleanup, type Component, signal, Text, View } from "nsh";
import { type Conversation, makeConversation, makeMessage, makeRange, type Message, streamChunk } from "./data";

/** What a view under test offers the shell. */
export type ViewHandle = {
  /** The message at the top of the viewport and how far the viewport starts into it. */
  anchor(): { id: string; offset: number } | null;
  /** Runs a change of the data, keeping the reading position as the view does it. */
  change(fn: () => void): void;
  /** Goes to the end and follows it again. */
  toEnd(): void;
};

export type ViewProps = {
  conversation: Conversation;
  /** Narrow content: text rewraps to a smaller width. */
  narrow: () => boolean;
  register(handle: ViewHandle): void;
  report(status: Record<string, unknown>): void;
};

/** Subscriptions alive and calls that reached a view after it went away. */
export const live = { subscriptions: signal(0), stale: signal(0) };

/** Counts a subscription of the current component until it is disposed. */
export function track() {
  live.subscriptions.set(live.subscriptions() + 1);
  let disposed = false;
  cleanup(() => {
    disposed = true;
    live.subscriptions.set(live.subscriptions() - 1);
  });
  /** Wraps a callback so a call after disposal is counted as stale. */
  return <A extends unknown[]>(fn: (...args: A) => void) =>
    (...args: A) => {
      if (disposed) {
        live.stale.set(live.stale() + 1);
        return;
      }
      fn(...args);
    };
}

function Button(props: { label: string; onPress: () => void }) {
  return (
    <View
      role="button"
      onPress={props.onPress}
      style={{ paddingHorizontal: 8, paddingVertical: 4, borderRadius: 6, backgroundColor: "#e5e5e5" }}
    >
      <Text style={{ fontSize: 12 }}>{props.label}</Text>
    </View>
  );
}

export function Shell(props: { view: Component<ViewProps>; title: string }) {
  const conversations: Record<string, Conversation> = {
    acme: makeConversation("acme", 100, 160),
    sam: makeConversation("sam", 200, 240),
  };
  const current = signal("acme");
  const mounted = signal(true);
  const narrow = signal(false);
  const status = signal<Record<string, unknown>>({});
  let handle: ViewHandle | null = null;
  let streaming: number | null = null;
  let streamingIn: Conversation | null = null;

  const conversation = () => conversations[current()];
  const last = (c: Conversation) => c.messages()[c.messages().length - 1];

  const streamOnce = (c: Conversation) => {
    const m = last(c);
    // Only the view showing the conversation keeps its place; a hidden one has nothing to keep.
    const apply = () => m.body.set(m.body() + streamChunk);
    if (handle && c === conversation()) handle.change(apply);
    else apply();
  };

  const stopStream = () => {
    if (streaming !== null) clearInterval(streaming);
    streaming = null;
    streamingIn = null;
  };

  // A reply streaming in: a backend's timer, not the view's, so it goes on
  // after a switch, writing into the conversation it started in.
  const startStream = (ticks: number) => {
    stopStream();
    const c = conversation();
    streamingIn = c;
    let left = ticks;
    streaming = setInterval(() => {
      if (streamingIn !== c) return;
      streamOnce(c);
      if (--left <= 0) stopStream();
    }, 30) as unknown as number;
  };

  const append = () => {
    const c = conversation();
    const n = c.oldest + c.messages().length;
    const apply = () => c.messages.set([...c.messages(), makeMessage(c.name, n)]);
    handle ? handle.change(apply) : apply();
  };

  const prepend = () => {
    const c = conversation();
    const from = c.oldest - 10;
    const apply = () => {
      c.messages.set([...makeRange(c.name, from, c.oldest), ...c.messages()]);
      c.oldest = from;
    };
    handle ? handle.change(apply) : apply();
  };

  /** Opens or closes the code block of a message above the viewport or in view. */
  const fold = (where: "above" | "visible") => {
    const anchor = handle?.anchor();
    const messages = conversation().messages();
    const at = anchor ? messages.findIndex((m) => m.id === anchor.id) : -1;
    if (at < 0) return;
    let target: Message | undefined;
    if (where === "above") {
      for (let i = at - 1; i >= 0 && !target; i--) if (messages[i].code) target = messages[i];
    } else {
      for (let i = at; i < messages.length && !target; i++) if (messages[i].code) target = messages[i];
    }
    if (!target) return;
    const m = target;
    status.set({ ...status(), folded: m.id });
    handle!.change(() => m.open.set(!m.open()));
  };

  const Toolbar = () => (
    <View style={{ flexDirection: "row", flexWrap: "wrap", gap: 4, padding: 4 }}>
      <Button label="Stream 1" onPress={() => streamOnce(conversation())} />
      <Button label="Stream 20" onPress={() => startStream(20)} />
      <Button label="Append" onPress={append} />
      <Button label="Prepend" onPress={prepend} />
      <Button label="Fold above" onPress={() => fold("above")} />
      <Button label="Fold visible" onPress={() => fold("visible")} />
      <Button label="Narrow" onPress={() => narrow.set(!narrow())} />
      <Button label="Switch" onPress={() => current.set(current() === "acme" ? "sam" : "acme")} />
      <Button label="Unmount" onPress={() => mounted.set(!mounted())} />
      <Button label="To end" onPress={() => handle?.toEnd()} />
    </View>
  );

  return (
    <View style={{ flex: 1, backgroundColor: "#ffffff" }}>
      <Text style={{ fontSize: 12, padding: 4 }}>{props.title}</Text>
      <Toolbar />
      <Text testID="status" style={{ fontSize: 11, padding: 4, fontFamily: "Menlo" }}>
        {`status ${JSON.stringify({ conversation: current(), last: last(conversation()).id, ...status(), live: live.subscriptions(), stale: live.stale() })}`}
      </Text>
      <If when={mounted()} else={<Text>Unmounted</Text>}>
        <Each of={[current()]}>
          {(name) => {
            cleanup(() => {
              handle = null;
            });
            return (
              <props.view
                conversation={conversations[name()]}
                narrow={narrow}
                register={(h) => (handle = h)}
                report={(s) => status.set({ ...status(), ...s })}
              />
            );
          }}
        </Each>
      </If>
    </View>
  );
}

/** Renders one message. `testID` is the message's id, so tests can find it. */
export function MessageBody(props: { message: () => Message; narrow: () => boolean }) {
  const m = props.message;
  return (
    <View
      style={{
        paddingVertical: 8,
        paddingHorizontal: props.narrow() ? 96 : 16,
        backgroundColor: m().role === "user" ? "#f5f5f5" : "#ffffff",
      }}
    >
      <Text style={{ fontSize: 14, lineHeight: 20 }}>{m().body()}</Text>
      <If when={m().code}>
        {(code) => (
          <View style={{ marginTop: 8, padding: 8, borderRadius: 6, backgroundColor: "#171717" }}>
            <Text style={{ fontSize: 12, lineHeight: 16, color: "#fafafa", fontFamily: "Menlo" }}>
              {(m().open() ? code() : code().slice(0, 3)).join("\n")}
            </Text>
          </View>
        )}
      </If>
    </View>
  );
}
