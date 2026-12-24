// Runs parseCsv checks inside the app host where agentui/native is registered.
import { mount, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { parseCsv } from "agentui-nsh";

mount(() => {
  const rows = parseCsv('name,value\r\n"acme, inc","line 1\nline 2"\r\n"a""b",2');
  return (
    <Window id="main" title="CSV helper">
      <View class="flex-1">
        <Text testID="result">{JSON.stringify(rows)}</Text>
      </View>
    </Window>
  );
});
