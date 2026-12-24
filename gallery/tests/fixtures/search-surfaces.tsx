// Places source-preserving normalized highlights on the three agentui reading surfaces.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { SearchHighlight } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4 gap-4";
const surfaces = { background: "bg-background p-4", muted: "bg-muted p-4", card: "bg-card p-4" };
mount(() => (
  <Window id="search-surfaces" title="Search surfaces">
    <View class={rootClass}>
      <Each of={Object.keys(surfaces) as (keyof typeof surfaces)[]}>
        {(name) => (
          <View testID={name()} class={surfaces[name()]}>
            <SearchHighlight terms={["deploy"]} current={1}>
              Deploy the images, then ＤＥＰＬＯＹ the cache.
            </SearchHighlight>
          </View>
        )}
      </Each>
    </View>
  </Window>
));
