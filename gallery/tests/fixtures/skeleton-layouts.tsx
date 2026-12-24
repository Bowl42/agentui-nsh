// Renders real controls beside silent skeletons for geometry and theme comparisons.
import { mount, View, Storage } from "nsh";
import { Window } from "nsh/desktop";
import { SkeletonItems, SkeletonFields } from "../../pages/skeleton-layouts";
const rootClass = "flex-1 bg-background p-4 gap-4";
Storage.getItem("kind").then((kind) =>
  mount(() => (
    <Window id="skeleton-layouts" title="Skeleton layouts">
      <View class={rootClass}>
        <If when={kind === "fields"} else={<SkeletonItems />}>
          <SkeletonFields />
        </If>
      </View>
    </Window>
  )),
);
