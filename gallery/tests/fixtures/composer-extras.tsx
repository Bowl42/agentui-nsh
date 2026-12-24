// Isolated gallery states for composer integration tests.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { Extras } from "../../pages/composer-extras";
mount(() => (
  <Window id="main" title="Composer states">
    <Extras />
  </Window>
));
