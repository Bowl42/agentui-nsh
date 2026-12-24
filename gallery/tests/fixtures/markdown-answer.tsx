// Exercises the source mixed answer with synthetic cache prose and nested lists.
import { mount, View, Scroll } from "nsh";
import { Window } from "nsh/desktop";
import { Markdown } from "agentui-nsh";
const rootClass = "flex-1 bg-background p-4";
const laneClass = "w-144";
mount(() => (
  <Window id="answer" title="Mixed answer">
    <Scroll class={rootClass}>
      <View class={laneClass}>
        <Markdown testID="answer">
          {
            'I checked the new cache against acme sample traffic: hit rates match what the benchmark predicted.\n\n**What it covers**\n\n- **Keys**:\n  - Everything the old cache keyed on still works: the path, the query, the accepted language and the encoding. This line is long on purpose, to show where it starts again once it wraps.\n  - What only the new one can key on:\n    - a version per deploy, so a release clears it;\n    - the user\'s plan, for pages that differ by plan;\n    - the region a request came from.\n- **Limits**: size, entry count and age, plus a cap per route.\n- **Eviction**: least recently used, the same for every route.\n\n## What it can\'t do yet\n\n1. **Partial invalidation.** Clearing one route clears the whole cache.\n2. **Stale while revalidating.** A miss always waits for the origin.\n\nThe change is in `src/cache/config.ts`:\n\n```ts\nexport const cache = { key: ["path", "query", "deploy"], maxAge: 300 }\n```\n\nIt ships with the next release, after the staging run.'
          }
        </Markdown>
      </View>
    </Scroll>
  </Window>
));
