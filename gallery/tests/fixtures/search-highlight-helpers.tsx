// Runs textMatches checks inside the app host where agentui/native is registered.
import { mount, Text, View } from "nsh";
import { Window } from "nsh/desktop";
import { textMatches } from "agentui-nsh";

mount(() => {
  const result = {
    accents: textMatches("Café café", ["CAFÉ"]),
    overlap: textMatches("aaa", ["aa", "a"]),
    empty: textMatches("anything", [" ", ""]),
  };
  return (
    <Window id="main" title="Search highlight helpers">
      <View class="flex-1">
        <Text testID="result">{JSON.stringify(result)}</Text>
      </View>
    </Window>
  );
});
