// Window-owned titlebar story fixture; fictional content matches the gallery.
import { mount } from "nsh";
import { titleBar, Window } from "nsh/desktop";
import { Text } from "agentui-nsh/ui";
import { ShellTitlebar } from "../../pages/shell-titlebar";
function NativeInset() {
  // Over the app, which fills the window as agentui's (`h-svh`): a probe after it is on screen.
  return (
    <Text testID="native-inset" class="absolute bottom-0 end-0">
      {String(titleBar().left)}
    </Text>
  );
}
mount(() => (
  <Window titleBar={{ style: "hidden" }} id="main" title="Shell titlebar" defaultSize={{ width: 1000, height: 800 }}>
    <ShellTitlebar />
    <NativeInset />
  </Window>
));
