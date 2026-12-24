// What a phone user taps, drags and selects while the software keyboard is up,
// each counted: tests/keyboard-matrix.test.tsx acts on it.
import { keyboardFrame, mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  AgentApp,
  AgentAppPage,
  Badge,
  Button,
  Composer,
  ComposerEditor,
  ComposerSpacer,
  ComposerSubmit,
  ComposerToolbar,
  type ComposerPart,
  Dialog,
  DialogBody,
  DialogTitle,
  DropdownMenu,
  DropdownMenuItem,
  Input,
  Markdown,
  Popover,
  PopoverTitle,
  ScrollArea,
  Textarea,
} from "agentui/native";

const paragraph =
  "Select a word in this paragraph while the keyboard is up. It is long enough to fill three lines of a phone, " +
  "so the middle of the view is always on a word.";

mount(() => {
  const count = signal<Record<string, number>>({});
  const add = (name: string) => count.set({ ...count(), [name]: (count()[name] ?? 0) + 1 });
  const draft = signal<ComposerPart[]>([]);
  const notes = signal("");
  const selected = signal("");
  const offset = signal(0);
  const Tally = (props: { name: string }) => (
    <Badge variant="outline">{`${props.name}: ${count()[props.name] ?? 0}`}</Badge>
  );
  const Keyboard = () => <Badge>{keyboardFrame().height > 0 ? "keyboard up" : "keyboard down"}</Badge>;
  return (
    <Window id="main" title="Keyboard matrix">
      <AgentApp sidebar={() => <View />} defaultOpen={false}>
        {/* No footer: one lies over the page's end, where the tests' touches would land on it. */}
        <AgentAppPage title="Home">
          <Input testID="field" accessibilityLabel="Note" />
          <View class="flex-row flex-wrap gap-1">
            <Keyboard />
            {["body", "send", "menu", "popover", "dialog", "link", "row"].map((name) => (
              <Tally name={name} />
            ))}
          </View>
          <Button testID="body" onPress={() => add("body")}>
            Body
          </Button>
          <View testID="blank" class="h-12" />
          <DropdownMenu title="Actions" trigger={<Button testID="menu-trigger">Menu</Button>}>
            <DropdownMenuItem testID="menu-item" onPress={() => add("menu")}>
              Rename
            </DropdownMenuItem>
          </DropdownMenu>
          <Popover testID="popover" trigger={<Button testID="popover-trigger">Popover</Button>}>
            <PopoverTitle>Rename</PopoverTitle>
            <Keyboard />
            <Tally name="popover" />
            <Input testID="popover-field" accessibilityLabel="Name" />
            <Button testID="popover-button" onPress={() => add("popover")}>
              Save
            </Button>
          </Popover>
          <Dialog testID="dialog" trigger={<Button testID="dialog-trigger">Dialog</Button>}>
            <DialogTitle>Rename</DialogTitle>
            <DialogBody>
              <Keyboard />
              <Tally name="dialog" />
              <Input testID="dialog-field" accessibilityLabel="Name" />
              <Button testID="dialog-button" onPress={() => add("dialog")}>
                Save
              </Button>
            </DialogBody>
          </Dialog>
          <Markdown onLinkPress={() => add("link")}>
            {"Read the [setup guide](https://example.com/guide) first."}
          </Markdown>
          {/* A held finger needs a view that listens: the test's long press looks for one. */}
          <View
            testID="paragraph"
            selectable
            onSelectionChange={({ text }) => selected.set(text)}
            onTouchStart={() => {}}
          >
            <Markdown>{paragraph}</Markdown>
          </View>
          <Badge variant="outline">{`selected: ${selected() || "nothing"}`}</Badge>
          <Badge testID="offset" variant="outline">{`offset: ${Math.round(offset())}`}</Badge>
          <ScrollArea class="h-32" onScroll={(e) => offset.set(e.offset.y)}>
            {Array.from({ length: 12 }, (_, i) => (
              <Button testID={`row-${i}`} variant="outline" class="h-11" onPress={() => add("row")}>
                {`Row ${i}`}
              </Button>
            ))}
          </ScrollArea>
          <Textarea
            testID="notes"
            accessibilityLabel="Notes"
            autoCapitalize="none"
            autoCorrect="off"
            value={notes()}
            onChange={({ value }) => notes.set(value)}
          />
          <Composer
            testID="composer"
            value={draft()}
            onValueChange={({ value }) => draft.set(value)}
            onSubmit={() => {
              add("send");
              draft.set([]);
            }}
          >
            <ComposerEditor placeholder="Send a note to acme" />
            <ComposerToolbar>
              {/* On a phone the toolbar covers the editor's row: this leaves the editor its part. */}
              <ComposerSpacer />
              <ComposerSubmit />
            </ComposerToolbar>
          </Composer>
        </AgentAppPage>
      </AgentApp>
    </Window>
  );
});
