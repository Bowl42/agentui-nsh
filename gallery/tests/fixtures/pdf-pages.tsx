// Explicit caller text pages exercise native PDF navigation and cross-page find without parsing binary files.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { PdfViewer } from "agentui-nsh";
const root = "flex-1";
mount(() => (
  <Window id="main" title="PDF pages">
    <View class={root}>
      <PdfViewer
        name="release-notes.pdf"
        details={["1.4 MB"]}
        pages={Array.from({ length: 4 }, (_, i) => ({
          width: 595,
          height: 842,
          ...(i === 0 ? { content: "Page 1\nComposer input\nThe composer queues a message." }
            : { text: `Page ${i + 1}\nComposer input\nThe composer queues a message.` }),
        }))}
      />
    </View>
  </Window>
));
