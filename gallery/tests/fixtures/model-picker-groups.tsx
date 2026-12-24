// Provider metadata, model families and further pages supplied by the app.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker, type ModelGroup } from "agentui-nsh";
import { Button, Text, Icon } from "agentui-nsh/ui";
mount(() => {
  const mode = signal("normal"),
    value = signal<string | null>("alpha"),
    events = signal("");
  const log = (v: string) => events.set(events() ? events() + "|" + v : v);
  const groups = (): ModelGroup[] => [
    {
      id: "first",
      label: "Acme",
      section: "Official",
      icon: <Icon name="AiBrain01" />,
      labelEnd: (
        <Text testID="usage-end" size="xs" tone="warning">
          82%
        </Text>
      ),
      header: (
        <View>
          <Text>Acme plan</Text>
          <Text>Usage this week</Text>
          <Text>Resets Monday</Text>
        </View>
      ),
      models: [
        { id: "alpha", label: "Alpha", section: mode() === "families" ? "Large" : undefined },
        { id: "beta", label: "Beta", section: mode() === "families" ? "Small" : undefined },
        { id: "alpha-old", label: "Alpha old", section: mode() === "families" ? "Large" : undefined },
        { id: "latest", label: "Latest" },
      ],
    },
    {
      id: "second",
      label: "Acme",
      section: "Local",
      sectionIcon: (
        <View testID="section-icon" class="size-3.5">
          <Icon name="Settings01" size="sm" />
        </View>
      ),
      header: <Text>Local plan</Text>,
      models: Array.from({ length: 10 }, (_, i) => ({ id: "local-" + i, label: "Local " + i })),
    },
  ];
  return (
    <Window id="main" title="Model groups">
      <View class="p-4 gap-4">
        <View class="flex-row gap-2">
          <Button onPress={() => mode.set("families")}>Families</Button>
          <Button onPress={() => mode.set("flat")}>Flat</Button>
          <Button onPress={() => mode.set("loading")}>Loading page</Button>
          <Button onPress={() => value.set("local-2")}>Choose local</Button>
        </View>
        <ModelPicker
          testID="groups"
          groups={groups()}
          value={value()}
          onValueChange={(v) => {
            value.set(v);
            log("model:" + v);
          }}
          showGroupIcon
          groupLimit={6}
          customInput={mode() !== "flat"}
          searchFrom={mode() === "flat" ? 100 : 0}
          triggerEnd={<View testID="trigger-end" class="size-3 rounded-full bg-warning" />}
          onCustomModel={
            mode() === "flat" ? undefined : (id, at) => log("custom:" + id + ":" + at.group + ":" + (at.page ?? "main"))
          }
          onManage={() => log("manage")}
          header={<Text>Usage header</Text>}
          pages={[
            {
              id: "desktop",
              label: "Desktop",
              loading: mode() === "loading",
              groups:
                mode() === "loading"
                  ? []
                  : [
                      { id: "desk-one", label: "Desk", models: [{ id: "desk-alpha", label: "Desk Alpha" }] },
                      { id: "desk-two", label: "Qwen", models: [{ id: "qwen", label: "Qwen coder" }] },
                    ],
            },
          ]}
          onPageChange={(p) => log("page:" + (p ?? "main"))}
        />
        <Text testID="events">{events()}</Text>
      </View>
    </Window>
  );
});
