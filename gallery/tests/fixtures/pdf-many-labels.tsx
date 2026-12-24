import { mount } from "nsh";
import { Window } from "nsh/desktop";
import { PdfViewer } from "agentui-nsh";

const pages = Array.from({ length: 137 }, () => ({ width: 300, height: 400, text: "Notes" }));
const labels = { pageName: (page: number, count: number) => `Sheet ${page} of ${count}` };

mount(() => (
  <Window id="main" title="Page labels">
    <PdfViewer name="notes.pdf" pages={pages} labels={labels} />
  </Window>
));
