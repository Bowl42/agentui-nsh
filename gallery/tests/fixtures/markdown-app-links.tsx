// Passes application links to caller-rendered native chips while blocking unlisted protocols.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { Chip, Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
mount(() => (
  <Window id="app-links" title="Application links">
    <View class={rootClass}>
      <Markdown
        linkProtocols={["acme"]}
        renderLink={(link) => (
          <View testID={link.url} role="group" accessibilityLabel={link.text}>
            <Chip>{link.text}</Chip>
          </View>
        )}
      >
        {
          "See [the release thread](acme://conversation/sample) and [the reviewer](acme://agent/sam), not [this](other://x)."
        }
      </Markdown>
    </View>
  </Window>
));
