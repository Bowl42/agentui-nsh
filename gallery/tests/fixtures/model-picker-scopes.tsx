// Tests use the real gallery scope/place page.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ScopedModels } from "../../pages/model-picker-scopes";
mount(() => (
  <Window id="main" title="Scoped models">
    <ScopedModels />
  </Window>
));
