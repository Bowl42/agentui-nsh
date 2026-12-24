// A far-away selection stays caller-owned across every file presentation.
import { mount, View, signal } from "nsh";
import { Window } from "nsh/desktop";
import { FilesViewer } from "agentui-nsh";
const root = "flex-1";
const files = Array.from({ length: 500 }, (_, i) => ({
  id: `file-${i}`,
  name: `file-${String(i).padStart(3, "0")}.txt`,
  size: 100 + i,
}));
mount(() => {
  const selected = signal("file-480");
  return (
    <Window id="main" title="Selection reveal">
      <View class={root}>
        <FilesViewer name="acme" files={files} selected={selected()} onSelect={(f) => selected.set(f.id)} />
      </View>
    </Window>
  );
});
