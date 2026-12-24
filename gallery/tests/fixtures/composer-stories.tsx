// Controlled story states for native composer submission contracts.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue, type ComposerStatus, composerText } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const labels = {
  running: "Run",
  follow: "Follow ups",
  flow: "Send and stop flow",
  long: "Long draft",
  stopping: "Stopping",
  queue: "Queue mode",
  steer: "Steer mode",
  newline: "Newline mode",
  sent: "Sent: ",
  stopped: "Stopped: ",
};
mount(() => {
  const value = signal<ComposerValue>([]);
  const status = signal<ComposerStatus>("ready");
  const followUp = signal<"send" | "queue" | "steer">("send");
  const followUps = signal(false);
  const newline = signal(false);
  const sent = signal("");
  const options = signal("");
  const stops = signal(0);
  const flow = signal(false);
  return (
    <Window id="main" title="Composer stories">
      <View class="p-4 gap-2">
        <Composer
          placeholder="Ask anything"
          value={value()}
          onValueChange={value.set}
          status={status()}
          followUp={followUp()}
          followUps={followUps()}
          submitOnEnter={!newline()}
          onSubmit={(next, mode) => {
            sent.set(composerText(next));
            options.set(JSON.stringify(mode));
            value.set([]);
            if (flow()) status.set("running");
          }}
          onStop={() => {
            stops.set(stops() + 1);
            status.set(flow() ? "stopping" : "ready");
            if (flow()) setTimeout(() => status.set("ready"), 1000);
          }}
        />
        <Button onPress={() => flow.set(true)}>{labels.flow}</Button>
        <Button
          onPress={() => {
            status.set("running");
            followUps.set(true);
            followUp.set("send");
          }}
        >
          {labels.follow}
        </Button>
        <Button onPress={() => value.set([Array.from({ length: 80 }, (_, i) => `Line ${i}`).join("\n")])}>
          {labels.long}
        </Button>
        <Button onPress={() => status.set("running")}>{labels.running}</Button>
        <Button onPress={() => status.set("stopping")}>{labels.stopping}</Button>
        <Button
          onPress={() => {
            status.set("running");
            followUps.set(true);
            followUp.set("queue");
          }}
        >
          {labels.queue}
        </Button>
        <Button
          onPress={() => {
            status.set("running");
            followUps.set(true);
            followUp.set("steer");
          }}
        >
          {labels.steer}
        </Button>
        <Button onPress={() => newline.set(true)}>{labels.newline}</Button>
        <Text>{labels.sent + sent()}</Text>
        <Text>{labels.stopped + stops()}</Text>
        <Text>{options()}</Text>
      </View>
    </Window>
  );
});
