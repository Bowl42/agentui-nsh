import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { Dialog, DialogHeader, DialogTitle } from "agentui-nsh/ui";
mount(() => (
  <Window id="backdrop-tint" title="Backdrop tint">
    <Dialog open testID="dlg">
      <DialogHeader>
        <DialogTitle>Backdrop check</DialogTitle>
      </DialogHeader>
    </Dialog>
  </Window>
));
