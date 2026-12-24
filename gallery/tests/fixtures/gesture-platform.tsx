import { mount, platform, Text } from "nsh";
import { Window } from "nsh/desktop";

mount(() => (
  <Window id="main" title="Gesture platform">
    <Text testID="os">{platform.os}</Text>
  </Window>
));
