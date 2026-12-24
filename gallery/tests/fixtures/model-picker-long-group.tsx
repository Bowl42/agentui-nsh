// Long model group preserves the footer while keyboard navigation scrolls its results.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { ScopedModels } from "../../pages/model-picker-scopes";
mount(() => (
  <Window id="main" defaultSize={{ width: 800, height: 640 }}>
    <ScopedModels longGroup />
  </Window>
));
