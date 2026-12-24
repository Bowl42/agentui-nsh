// Exercises native inline chip/punctuation boxes and decorative icons without replacing normal link wrapping.
import { mount, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { Chip, Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
const narrowClass = "w-64";
const iconClass = "size-full bg-muted-foreground rounded-(--radius-xs)";
mount(() => (
  <Window id="main" title="Inline Markdown adornments">
    <Scroll class={rootClass}>
      <View class={narrowClass}>
        <Markdown
          testID="chips"
          mode="streaming"
          linkIsChip={(url) => url.endsWith("spec.pdf")}
          renderLink={(link) => <Chip>{link.text}</Chip>}
        >
          {
            "For the full instructions see [spec.pdf](https://example.com/spec.pdf).\n\nA [plain link](https://example.com/plain), then `inline code`, continue."
          }
        </Markdown>
      </View>
      <Markdown testID="icons" linkIcon={() => <View class={iconClass} />}>
        {
          "詳しくは[公式ドキュメント](https://example.com/docs)を参照し、https://example.com/api を開いてください。\n\nSee [the guide](https://example.com/guide) first."
        }
      </Markdown>
    </Scroll>
  </Window>
));
