// Exercises group focus forwarding without replacing native input or button behavior.
// agentui's idiom: the group's look follows its control (`disabled`, `invalid` on the input) and
// its add-ons (block add-ons stack it); borders, `font-mono` and `type=\"password\"` are classes and
// attributes (the TSX library's `multiline`, `bordered`, `mono`, `masked` are not agentui's).
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  InputGroup,
  InputGroupInput,
  InputGroupTextarea,
  InputGroupAddon,
  InputGroupText,
  InputGroupButton,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "gap-4 p-4", group: "p-4" };
mount(() => {
  const sent = signal(0);
  const draft = signal("");
  return (
    <Window id="main" title="Input groups" defaultSize={{ width: 640, height: 480 }}>
      <View class={classes.root}>
        <InputGroup testID="group" class={classes.group}>
          <InputGroupInput testID="input" accessibilityLabel="Search" focusStyle={{ opacity: 0.75 }} />
          <InputGroupAddon>
            <InputGroupText>12 results</InputGroupText>
            <InputGroupButton testID="copy" focusStyle={{ opacity: 0.75 }} onPress={() => sent.set(sent() + 1)}>
              Copy
            </InputGroupButton>
          </InputGroupAddon>
        </InputGroup>
        <InputGroup testID="composer" class={classes.group}>
          <InputGroupTextarea
            testID="editor"
            value={draft()}
            onChange={(e) => draft.set(e.value)}
            accessibilityLabel="Message"
            focusStyle={{ opacity: 0.75 }}
          />
          <InputGroupAddon align="block-end">
            <InputGroupText>Plain text</InputGroupText>
            <InputGroupButton testID="send" disabled={!draft()} onPress={() => sent.set(sent() + 1)}>
              Send
            </InputGroupButton>
          </InputGroupAddon>
        </InputGroup>
        <InputGroup testID="disabled-group">
          <InputGroupInput disabled accessibilityLabel="Disabled" />
        </InputGroup>
        <Text>{`Actions: ${sent()}`}</Text>
      </View>
    </Window>
  );
});
