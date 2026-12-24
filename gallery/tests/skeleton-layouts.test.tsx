// Source Items and Fields plays: equal real/placeholder boxes and silent skeleton descendants.
import { expect, open, test } from "nsh/test";
import { isHeadless } from "./target";
for (const kind of ["items", "fields"])
  for (const scheme of ["light", "dark"] as const)
    test(`${kind} skeletons reserve real control heights in ${scheme}`, async () => {
      using app = await open("./fixtures/skeleton-layouts.tsx", {
        platform: "macos",
        width: 800,
        height: 1000,
        storage: { kind },
      });
      await app.setColorScheme(scheme);
      for (const id of kind === "items"
        ? ["default", "sm", "xs", "compact", "image", "title"]
        : ["name", "host", "sync", "port"]) {
        const real = app.layout(`id:real:${id}`)!;
        const skeleton = app.layout(`id:placeholder:${id}`)!;
        expect(skeleton.height).toBe(real.height);
        expect(app.accessibility(`id:placeholder:${id}`)?.name).toBe("");
        expect(app.count(`id:placeholder:${id} >> role:textbox`)).toBe(0);
        expect(app.count(`id:placeholder:${id} >> role:switch`)).toBe(0);
      }
      if (kind === "items") expect(app.accessibility("role:group[Loading projects]")?.name).toBe("Loading projects");
      if (!(await isHeadless())) {
        await app.wait(350);
        await app.screenshot(`out/skeleton-layouts-${kind}-${scheme}.png`);
      }
    });
