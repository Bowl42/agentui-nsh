// Joined controls and nested input groups retain independent actions and tab order.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  ButtonGroup,
  ButtonGroupSeparator,
  Button,
  IconButton,
  InputGroup,
  InputGroupInput,
  InputGroupAddon,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-6 gap-6 items-start", input: "w-64" };
mount(() => {
  const action = signal("");
  return (
    <Window id="main" title="Joined controls" defaultSize={{ width: 600, height: 500 }}>
      <View class={classes.root}>
        <ButtonGroup accessibilityLabel="Transform">
          <IconButton
            variant="outline"
            icon="FlipHorizontal"
            label="Flip horizontally"
            onPress={() => action.set("Horizontal")}
          />
          <IconButton
            variant="outline"
            icon="FlipVertical"
            label="Flip vertically"
            onPress={() => action.set("Vertical")}
          />
          <IconButton variant="outline" icon="RotateClockwise" label="Rotate" onPress={() => action.set("Rotate")} />
        </ButtonGroup>
        <ButtonGroup accessibilityLabel="Compose">
          <ButtonGroup accessibilityLabel="Attach">
            <IconButton variant="outline" icon="PlusSign" label="Attach file" />
          </ButtonGroup>
          <ButtonGroup accessibilityLabel="Editor">
            <InputGroup testID="editor" class={classes.input}>
              <InputGroupInput accessibilityLabel="Message" />
              <InputGroupAddon>
                <IconButton icon="Mic01" label="Voice mode" />
              </InputGroupAddon>
            </InputGroup>
          </ButtonGroup>
        </ButtonGroup>
        <ButtonGroup accessibilityLabel="Clipboard">
          <Button variant="secondary" focusStyle={{ opacity: 0.75 }} onPress={() => action.set("Copy")}>
            Copy
          </Button>
          <ButtonGroupSeparator testID="divider" />
          <Button variant="secondary" focusStyle={{ opacity: 0.75 }} onPress={() => action.set("Paste")}>
            Paste
          </Button>
        </ButtonGroup>
        <ButtonGroup orientation="vertical" accessibilityLabel="Zoom">
          <IconButton
            variant="outline"
            icon="PlusSign"
            label="Zoom in"
            focusStyle={{ opacity: 0.75 }}
            onPress={() => action.set("Zoom in")}
          />
          <IconButton
            variant="outline"
            icon="MinusSign"
            label="Zoom out"
            focusStyle={{ opacity: 0.75 }}
            onPress={() => action.set("Zoom out")}
          />
        </ButtonGroup>
        <Text>{`Action: ${action()}`}</Text>
      </View>
    </Window>
  );
});
