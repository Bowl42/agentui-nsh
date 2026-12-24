// Runs the gallery demo as an isolated native test window.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerRowsDemo } from "../../pages/composer-rows";
mount(() => (
  <Window id="main" title="Attachment rows">
    <ComposerRowsDemo />
  </Window>
));
