// Compares native Markdown code spans with an unpadded monospace reference and wrapped code.
import { mount, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
import { TextView } from "nsh/base";
import { textSize } from "agentui-nsh/ui";
const probeClass = "self-start";
const referenceProseClass = "text-(length:--text-base) leading-(--leading-display)";
const referenceCodeClass = `font-mono px-0 py-0 ${textSize["2sm"]}`;
const rootClass = "flex-1 bg-background p-4 gap-4";
const narrowClass = "w-64";
mount(() => (
  <Window id="inline-code" title="Inline code">
    <Scroll class={rootClass}>
      <Markdown testID="short">{"The sample passes on `linux-box`, then continues."}</Markdown>
      <Markdown class={probeClass} testID="code-probe">
        {"`linux-box`"}
      </Markdown>
      <TextView
        testID="unpad"
        class={probeClass}
        markdown={"`linux-box`"}
        classes={{ paragraph: referenceProseClass, code: referenceCodeClass }}
      />
      <View class={narrowClass}>
        <Markdown testID="wrapped">
          {"A plain link, then `inline code`, continue.\n\nUse `" + "acme/packages/cache/".repeat(8) + "` here."}
        </Markdown>
      </View>
    </Scroll>
  </Window>
));
