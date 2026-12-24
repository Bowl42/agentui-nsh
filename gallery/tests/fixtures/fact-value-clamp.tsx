import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Fact, FactList } from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => (
  <Window id="fact-value-clamp" title="Fact value clamp">
    <View class="p-4 bg-background">
      <FactList>
        <Fact label="Folder" class="max-w-64">
          ~/code/app/a/long/synthetic/project/directory/for/testing/clamp
        </Fact>
        <Fact label="Nested" class="max-w-64">
          <Text size="2sm" class="line-clamp-1">~/code/app/another/long/synthetic/project/directory/path</Text>
        </Fact>
        <Fact label="Spent">$1.20</Fact>
      </FactList>
    </View>
  </Window>
));
