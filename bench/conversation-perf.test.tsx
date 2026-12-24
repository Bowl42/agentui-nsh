// Measures native conversation open, streaming, scrolling and history insertion; timings include test-driver settlement.
import { expect, open, test } from "nsh/test";
const scenarios = [false, true].flatMap((immutable) =>
  [200, 1000, 5000].map((count) => ({ count, immutable, agentTurns: false, estimate: 120, longReply: false })),
);
scenarios.push({ count: 5000, immutable: true, agentTurns: true, estimate: 120, longReply: false });
scenarios.push({ count: 5000, immutable: false, agentTurns: false, estimate: 320, longReply: false });
scenarios.push({ count: 5000, immutable: true, agentTurns: false, estimate: 120, longReply: true });
for (const { count, immutable, agentTurns, estimate, longReply } of scenarios) {
  test(`conversation performance ${count} ${immutable ? "immutable" : "local"}${agentTurns ? " agent-turn" : ""}${estimate === 320 ? " estimate-320" : ""}${longReply ? " long-reply" : ""}`, async () => {
    const started = performance.now();
    const app = await open("./conversation-perf.tsx", {
      width: 900,
      height: 700,
      storage: {
        count: String(count),
        immutable: String(immutable),
        agentTurns: String(agentTurns),
        estimate: String(estimate),
        longReply: String(longReply),
      },
    });
    const openMs = performance.now() - started;
    await app.press("Report");
    const read = () => JSON.parse(app.texts().find((t) => t.startsWith('{"count"'))!);
    const initial = read();
    await app.press("Stream");
    await app.wait(3400);
    await app.press("Report");
    const streaming = read();
    const scrollStart = performance.now();
    for (let i = 0; i < 8; i++) await app.scroll("id:viewport", -600);
    const scrollMs = performance.now() - scrollStart;
    await app.press("Report");
    const scrolling = read();
    const prependStart = performance.now();
    await app.press("Prepend");
    const prependMs = performance.now() - prependStart;
    console.log(
      `PERF ${JSON.stringify({ count, immutable, agentTurns, estimate, longReply, openMs, initial, streaming, scrollMs, scrolling, prependMs })}`,
    );
    expect(streaming.chunks).toBe(90);
    expect(streaming.mounts).toBe(initial.mounts);
    expect(streaming.evaluations - initial.evaluations).toBe(90);
    expect(initial.live).toBeLessThan(100);
  }, 120000);
}
