// Native window fixture for page tabs on the content start line.
import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { PageTabsStories } from "../../pages/page-tabs-stories";
mount(() => (
  <Window id="main" defaultSize={{ width: 1000, height: 800 }}>
    <PageTabsStories />
  </Window>
));
