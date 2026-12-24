// Exercises source-format conversion and normalized data search inside the native runtime.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  tableToCsv,
  tableToTsv,
  tableToMarkdown,
  tableToHtml,
  findConversationMatches,
  messageSections,
} from "agentui-nsh";
import { Text } from "agentui-nsh/ui";
mount(() => (
  <Window id="main" title="Conversation data checks">
    <View>
      <Text>
        {JSON.stringify({
          csv: tableToCsv(
            ["Name", "Count"],
            [
              ["a,b", 'a"b'],
              ["line\nbreak", "2"],
            ],
          ),
          tsv: tableToTsv(["Name"], [["a\tb"]]),
          markdown: tableToMarkdown(["Name", "Count"], [["a|b"], ["line\nbreak", "2"]]),
          html: tableToHtml(["<Name>"], [["a&b"]]),
          capped: (() => {
            const result = findConversationMatches([{ id: "one", text: "acme ".repeat(1001) }], "acme");
            return { length: result.matches.length, more: result.more };
          })(),
          normalized: findConversationMatches([{ id: "wide", text: "ＡＣＭＥ" }], "acme"),
          sections: messageSections("# Summary\n\n```text\n# Code\n```\n\n## Details").map((s) => s.title),
        })}
      </Text>
    </View>
  </Window>
));
