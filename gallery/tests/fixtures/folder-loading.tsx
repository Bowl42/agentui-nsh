// Source Loading keeps the unloaded root's path compact above the loading viewer.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { FolderPicker } from "agentui-nsh";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <FolderPicker
      open
      onOpenChange={() => {}}
      folder={{ id: "~", name: "Home", directory: true }}
      onChoose={() => {}}
    />
  </Window>
));
