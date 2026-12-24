// Exposes real window, safe-area and keyboard bounds to phone fixture assertions.
import { View, windowSize, safeArea, keyboardFrame } from "nsh";
export function PhoneMetrics() {
  return (
    <View
      testID="phone-metrics"
      class="absolute size-px opacity-0"
      accessible
      accessibilityLabel={JSON.stringify({ window: windowSize(), safe: safeArea(), keyboard: keyboardFrame() })}
    />
  );
}
