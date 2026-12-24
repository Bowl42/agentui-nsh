// Twelve caller-owned queue rows exercise selection, inline editing and phone presentation.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerQueue, type QueuedMessage } from "agentui-nsh";
mount(() => {
  const items = signal<QueuedMessage[]>(
    Array.from({ length: 12 }, (_, i) => ({ id: String(i + 1), text: `Queued draft ${i + 1}` })),
  );
  return (
    <Window id="main" title="Queue manager">
      <View class="flex-1 p-4">
        <ComposerQueue
          items={items()}
          onUpdate={(id, text) => items.set(items().map((item) => (item.id === id ? { ...item, text } : item)))}
          onRemove={(id) => items.set(items().filter((item) => item.id !== id))}
          onReorder={(ids) => items.set(ids.map((id) => items().find((item) => item.id === id)!))}
        />
      </View>
    </Window>
  );
});
