// Mixed filename lengths exercise intrinsic chip measurement and bounded truncation.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Composer, type ComposerValue } from "agentui-nsh";
const value: ComposerValue = [
  { type: "attachment", id: "short", name: "a.txt" },
  { type: "attachment", id: "long", name: "a-very-long-attachment-filename-that-must-truncate-at-the-chip-limit.pdf" },
  ...Array.from({ length: 5 }, (_, i) => ({ type: "attachment" as const, id: `extra-${i}`, name: `notes-${i}.pdf` })),
  "Review",
];
mount(() => (
  <Window id="main" title="Chip widths">
    <View class="p-4">
      <Composer value={value} onValueChange={() => {}} onSubmit={() => {}} attachmentVariant="chip" oneLine={false} />
    </View>
  </Window>
));
