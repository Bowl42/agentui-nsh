// Desktop host for caller-owned change selection and pane retention.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellChangesScreen } from "../../pages/shell-changes-screen";
mount(() => (
  <Window id="main" defaultSize={{ width: 1280, height: 900 }}>
    <ShellChangesScreen />
  </Window>
));
