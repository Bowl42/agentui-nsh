// Driver-inclusive mount plus app-owned 30Hz streaming: native TextView versus bounded native chunks, no driver clicks per update.
import { expect, open, test } from "nsh/test";
for (const count of [400, 500, 600, 1000, 2000, 5000, 20000])
  for (const renderer of [400, 600, 5000].includes(count) ? ["native", "auto"] : ["native", "chunks"])
    test(`code ${[400, 600, 5000].includes(count) ? "adoption" : count === 1000 || count === 2000 ? "threshold" : "renderer"} ${count} ${renderer}`, async () => {
      const started = performance.now();
      using app = await open("./code-lines.tsx", {
        width: 900,
        height: 700,
        storage: { count: String(count), renderer },
      });
      await app.waitFor("text:Code benchmark ready", { timeout: 60000 });
      const openMs = performance.now() - started;
      let completed = true;
      try {
        await app.waitFor("text:Stream complete", { timeout: 20000 });
      } catch (error) {
        if (!String(error).includes("never happened")) throw error;
        completed = false;
      }
      const result = JSON.parse(app.accessibility("id:report")!.name);
      if (completed) expect(result.chunks).toBe(90);
      console.log(`CODE_PERF ${JSON.stringify({ count, renderer, openMs, completed, ...result })}`);
    }, 120000);
