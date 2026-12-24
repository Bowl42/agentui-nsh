// Runs the gallery demo as an isolated native test window.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerLinksDemo } from "../../pages/composer-links";
mount(() => (
  <Window id="main" title="Pasted links">
    <ComposerLinksDemo />
  </Window>
));
