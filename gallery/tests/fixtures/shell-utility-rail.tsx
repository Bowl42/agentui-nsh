// Native source utility rail viewport.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellUtilityRail } from "../../pages/shell-utility-rail";
mount(() => (
  <Window id="main" defaultSize={{ width: 690, height: 880 }}>
    <ShellUtilityRail />
  </Window>
));
