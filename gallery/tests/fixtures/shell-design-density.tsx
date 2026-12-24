// Desktop density fixture separates flat project pitch from tree group spacing.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { AgentAppSidebar, AgentApp } from "agentui-nsh";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <AgentApp
      children={null}
      sidebar={
        <AgentAppSidebar
          projects={[
            { id: "one", path: "~/code/one", count: 1 },
            { id: "two", path: "~/code/two", count: 2 },
            { id: "three", path: "~/code/three", count: 3 },
          ]}
        />
      }
    />
  </Window>
));
