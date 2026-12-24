// Native window fixture for project selection through a nested folder dialog.
import { mount, View } from "nsh";
import { Window } from "nsh/desktop";
import { ProjectFolderStory } from "../../pages/project-folder-story";
const frame = "p-8 gap-4";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <View class={frame}>
      <ProjectFolderStory />
    </View>
  </Window>
));
