// Native touch form reports actual focus events and caller-owned save state.
import { PhoneMetrics } from "./phone-metrics";
import { mount, signal, View } from "nsh";
import type { InputRef } from "agentui/native";
import { Window } from "nsh/desktop";
import { FieldDialog } from "agentui-nsh";
import { Button, Input, Text } from "agentui-nsh/ui";
mount(() => {
  const opened = signal(false),
    draft = signal("Release notes"),
    saved = signal(""),
    focused = signal(false);
  let field: InputRef | undefined;
  return (
    <Window id="main" title="Field phone">
      <View class="flex-1 bg-background">
        <PhoneMetrics />
        <Button testID="rename" onPress={() => opened.set(true)}>
          Rename
        </Button>
        <Text>{saved()}</Text>
        <FieldDialog
          open={opened()}
          onOpenChange={opened.set}
          title="Rename conversation"
          initialFocus={() => field}
          onSave={() => {
            saved.set(draft());
            opened.set(false);
          }}
        >
          {() => (
            <>
              <Input
                ref={(ref) => {
                  field = ref;
                }}
                testID="name"
                accessibilityLabel="Name"
                value={draft()}
                onValueChange={(e) => draft.set(e.value)}
                onFocus={() => focused.set(true)}
              />
              <Text>{focused() ? "Field focused" : "Field not focused"}</Text>
            </>
          )}
        </FieldDialog>
      </View>
    </Window>
  );
});
