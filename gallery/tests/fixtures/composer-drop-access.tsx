// The app has no filesystem roots. Only the user-provided file should be readable.
import { lstat, readFile } from "fs/promises";
import { mount, signal, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, ComposerEditor } from "agentui/native";

mount(() => {
  const result = signal("");
  const status = signal("Waiting");
  const inspect = async (uri: string, action: string) => {
    try {
      const path = decodeURIComponent(new URL(uri).pathname);
      const { size } = await lstat(path);
      const bytes = await readFile(path);
      result.set(JSON.stringify({ size, bytes: Array.from(bytes) }));
    } catch (error) {
      result.set(String(error));
    }
    status.set(action);
  };
  return (
    <Window id="main" title="Dropped file">
      <View class="flex-1 p-4">
        <Composer
          attachable
          onDropFiles={({ drop }) => void inspect(drop.uris[0]!, "Finished")}
          onAddFiles={({ uris }) => void inspect(uris[0]!, "Added")}
        >
          <ComposerEditor />
        </Composer>
        <Text testID="result">{result()}</Text>
        <Text>{status()}</Text>
      </View>
    </Window>
  );
});
