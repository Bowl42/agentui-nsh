// Host chrome is explicit; a pane that starts below it must not add its insets again.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { CoverPage } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const opened = signal(false),
    pane = signal(false);
  return (
    <Window id="main" title="Cover system row">
      <View class="p-4 gap-4">
        <Button onPress={() => opened.set(true)}>Open page</Button>
        <Button onPress={() => pane.set(true)}>Use pane</Button>
        <CoverPage
          testID="cover"
          open={opened()}
          onOpenChange={opened.set}
          title="Add people"
          systemInsets={{ top: 24, end: 96 }}
          container={pane() ? { x: 100, y: 80, width: 290, height: 600 } : undefined}
          action={<Button onPress={() => opened.set(false)}>Done</Button>}
        >
          <Text>Teammate 1</Text>
        </CoverPage>
      </View>
    </Window>
  );
});
