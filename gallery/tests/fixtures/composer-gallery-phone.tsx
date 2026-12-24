// Uses the real gallery page in a phone viewport, including safe-area padding.
import { mount, safeArea, Scroll, View } from "nsh";
import { Window } from "nsh/desktop";
import { page } from "../../pages/composer";
import { PhoneMetrics } from "./phone-metrics";
mount(() => (
  <Window id="main" title="Composer phone gallery">
    <View class="flex-1 bg-background" style={{ paddingTop: safeArea().top, paddingBottom: safeArea().bottom }}>
      <PhoneMetrics />
      <Scroll testID="composer-gallery-scroll" class="flex-1">
        <View class="p-4">{page.render()}</View>
      </Scroll>
    </View>
  </Window>
));
