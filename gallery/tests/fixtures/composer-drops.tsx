// Native file drops resolve bytes through caller policy and retain editor placement.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", actions: "flex-row gap-2" };
mount(() => {
  const value = signal<ComposerValue>(["Before after"]),
    sent = signal(""),
    read = signal(""),
    accepted = signal("");
  const take = signal(false),
    disabled = signal(false),
    plain = signal(false),
    fail = signal(false);
  return (
    <Window id="main" title="File drops">
      <View class={classes.root}>
        <View class={classes.actions}>
          <Button onPress={() => take.set(true)}>App takes events</Button>
          <Button onPress={() => disabled.set(true)}>Disable</Button>
          <Button onPress={() => plain.set(true)}>Plain</Button>
          <Button onPress={() => fail.set(true)}>Read fails</Button>
        </View>
        <Composer
          rich={!plain()}
          attachmentPlacement="inline"
          oneLine={false}
          value={value()}
          onValueChange={value.set}
          disabled={disabled()}
          accept="image/*,.pdf"
          readDroppedFiles={async (uris, types) => {
            read.set(uris.join(","));
            if (fail()) throw new Error("Unreadable file");
            return uris.map(
              (uri, i) =>
                new File(["sample"], uri.split("/").at(-1)!, { type: types[i] || "application/octet-stream" }),
            );
          }}
          onDrop={(event) => {
            if (take()) event.preventDefault();
          }}
          onPaste={(event) => {
            if (take()) event.preventDefault();
          }}
          onAddFiles={(files, rejected) => {
            accepted.set(`Accepted ${files.length}, rejected ${rejected.length}`);
            return files.map((file, i) => ({ type: "attachment", id: `drop-${file.name}`, name: file.name }));
          }}
          onSubmit={(next) => sent.set(JSON.stringify(next))}
        />
        <Text testID="read">{read()}</Text>
        <Text testID="accepted">{accepted()}</Text>
        <Text testID="draft">{JSON.stringify(value())}</Text>
        <Text testID="sent">{sent()}</Text>
      </View>
    </Window>
  );
});
