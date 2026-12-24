// Native shell fixture for empty navigation and project-independent creation.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ShellNavigation } from "../../pages/shell-navigation";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <ShellNavigation />
  </Window>
));
