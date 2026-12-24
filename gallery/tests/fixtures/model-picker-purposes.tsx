// General-purpose choices use invented models and caller-owned setting persistence.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ModelPicker, type ModelPurpose } from "agentui-nsh";
import { Button, Text } from "agentui-nsh/ui";
mount(() => {
  const purposes = signal<ModelPurpose[]>([
    {
      id: "images",
      label: "Images",
      value: "image-one",
      models: [
        { id: "image-one", label: "Image One" },
        { id: "image-two", label: "Image Two" },
      ],
      settings: [
        {
          id: "aspect",
          label: "Aspect",
          value: "3:2",
          options: [
            { value: "3:2", label: "3:2" },
            { value: "16:9", label: "16:9" },
          ],
        },
        {
          id: "size",
          label: "Size",
          value: "2k",
          options: [
            { value: "2k", label: "2K", hint: "Default" },
            { value: "4k", label: "4K" },
          ],
        },
      ],
    },
    { id: "video", label: "Video", value: "video-one", models: [{ id: "video-one", label: "Video One" }] },
    { id: "speech", label: "Speech", value: null, models: [], empty: <Button>Add a provider with speech</Button> },
  ]);
  const changed = signal("");
  return (
    <Window id="main" title="Model purposes">
      <View class="flex-1 p-4 justify-end gap-4">
        <Text>{changed()}</Text>
        <ModelPicker
          groups={[
            {
              id: "models",
              label: "Models",
              models: Array.from({ length: 8 }, (_, i) => ({
                id: `model-${i}`,
                label: `Model ${i}`,
                detail:
                  "A detailed model description that explains why this model does not support tools in this configuration",
              })),
            },
          ]}
          value="model-0"
          onValueChange={() => {}}
          purposes={purposes()}
          onPurposeChange={(purpose, model) => {
            purposes.set(purposes().map((item) => (item.id === purpose ? { ...item, value: model } : item)));
            changed.set(`${purpose}: ${model}`);
          }}
          onPurposeSettingChange={(purpose, setting, value) =>
            purposes.set(
              purposes().map((item) =>
                item.id === purpose
                  ? { ...item, settings: item.settings?.map((s) => (s.id === setting ? { ...s, value } : s)) }
                  : item,
              ),
            )
          }
          onManage={() => {}}
        />
      </View>
    </Window>
  );
});
