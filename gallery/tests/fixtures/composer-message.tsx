// Runs the read-only gallery message as an isolated test window.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ComposerMessageDemo } from "../../pages/composer-message";
mount(() => (
  <Window id="main" title="Sent message">
    <ComposerMessageDemo />
  </Window>
));
