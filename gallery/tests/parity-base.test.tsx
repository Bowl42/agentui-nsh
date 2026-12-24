// Base Rust UI primitives verified directly against agentui (af666c4) values:
// Button (src/components/ui/button.tsx), Badge (badge.tsx), Separator (separator.tsx),
// Spinner, Item, and the agentui type scale (styles/index.css) in light and dark.
import { test, open, expect, type App } from "nsh/test";

const fixture = "fixtures/parity-base.tsx";
const buttonVariants = ["default", "secondary", "outline", "ghost", "destructive", "link"] as const;
const buttonSizes = [
  ["xs", 24],
  ["sm", 28],
  ["default", 32],
  ["lg", 36],
] as const;
const badgeVariants = [
  "default",
  "secondary",
  "destructive",
  "success",
  "warning",
  "info",
  "outline",
  "ghost",
  "link",
] as const;
const textScale = [
  ["2xs", 11, 16],
  ["xs", 12, 16],
  ["2sm", 13, 20],
  ["sm", 14, 20],
  ["md", 15, 24],
  ["base", 16, 24],
  ["lg", 18, 28],
  ["display", 22, 28],
  ["readout", 32, 40],
] as const;
const spinnerPoints = [
  ["xs", 12],
  ["sm", 14],
  ["md", 16],
  ["lg", 20],
  ["xl", 24],
  ["2xl", 32],
] as const;

const probeBg = (app: App, name: string) => app.viewStyle(`id:probe:bg:${name}`)?.backgroundColor;
const probeInk = (app: App, name: string) => app.spanStyle(`id:probe:ink:${name} >> text:Ink ${name}`).color;

for (const colorScheme of ["light", "dark"] as const) {
  const dark = colorScheme === "dark";

  test(`base components match agentui af666c4 at rest in ${colorScheme}`, async () => {
    const app = await open(fixture, { platform: "macos", colorScheme, width: 1600, height: 1000 });
    // agentui button.tsx (af666c4): heights h-6/h-7/h-8/h-9, rest fills and disabled rules.
    const buttonRestBg = {
      default: probeBg(app, "primary"),
      secondary: probeBg(app, "secondary"),
      outline: dark ? undefined : probeBg(app, "background"),
      ghost: undefined,
      destructive: probeBg(app, dark ? "destructive-20" : "destructive-10"),
      link: undefined,
    };
    for (const variant of buttonVariants) {
      for (const [size, height] of buttonSizes) {
        const id = `id:rs:button:${variant}:${size}`;
        expect({ id, height: app.layout(id)?.height }).toEqual({ id, height });
        expect({ id, bg: app.viewStyle(id)?.backgroundColor }).toEqual({ id, bg: buttonRestBg[variant] });
        expect({ id, opacity: app.viewStyle(id)?.opacity }).toEqual({ id, opacity: 1 });
        expect(app.accessibility(id)?.role).toBe("button");
        expect(app.accessibility(id)?.name).toBe("Save");
        expect(app.accessibility(id)?.disabled).toBe(false);
      }
      // Disabled default button uses bg-muted at opacity 1; other variants dim to opacity 0.5 (button.tsx:14).
      const dis = `id:rs:button:${variant}:disabled`;
      expect(app.layout(dis)?.height).toBe(32);
      expect(app.accessibility(dis)?.role).toBe("button");
      expect(app.accessibility(dis)?.disabled).toBe(true);
      expect({ dis, opacity: app.viewStyle(dis)?.opacity }).toEqual({ dis, opacity: variant === "default" ? 1 : 0.5 });
      if (variant === "default") {
        expect(app.viewStyle(dis)?.backgroundColor).toBe(probeBg(app, "muted"));
      } else {
        expect(app.viewStyle(dis)?.backgroundColor).toBe(buttonRestBg[variant]);
      }
      // IconButton default size is size-8 (32x32) with its variant fill and accessible name.
      const icon = `id:rs:icon:${variant}`;
      expect([app.layout(icon)?.width, app.layout(icon)?.height]).toEqual([32, 32]);
      expect(app.viewStyle(icon)?.backgroundColor).toBe(buttonRestBg[variant]);
      expect(app.accessibility(icon)?.role).toBe("button");
      expect(app.accessibility(icon)?.name).toBe("Copy");
    }

    // agentui badge.tsx (af666c4): h-5 (20pt) and variant surface fills.
    const badgeRestBg = {
      default: probeBg(app, "primary"),
      secondary: probeBg(app, "secondary"),
      destructive: probeBg(app, dark ? "destructive-20" : "destructive-10"),
      success: probeBg(app, dark ? "success-20" : "success-10"),
      warning: probeBg(app, dark ? "warning-20" : "warning-10"),
      info: probeBg(app, dark ? "info-20" : "info-10"),
      outline: undefined,
      ghost: undefined,
      link: undefined,
    };
    for (const variant of badgeVariants) {
      const id = `id:rs:badge:${variant}`;
      expect({ id, height: app.layout(id)?.height }).toEqual({ id, height: 20 });
      expect({ id, bg: app.viewStyle(id)?.backgroundColor }).toEqual({ id, bg: badgeRestBg[variant] });
      const press = `id:rs:badge:${variant}:press`;
      expect({ press, height: app.layout(press)?.height }).toEqual({ press, height: 20 });
      expect({ press, bg: app.viewStyle(press)?.backgroundColor }).toEqual({ press, bg: badgeRestBg[variant] });
      expect(app.accessibility(press)?.role).toBe("button");
      expect(app.accessibility(press)?.name).toBe("Open");
    }

    // agentui separator.tsx (af666c4): h-px (1pt) horizontal bar with bg-border.
    expect(app.layout("id:rs:separator")?.height).toBe(1);
    expect(app.viewStyle("id:rs:separator")?.backgroundColor).toBe(probeBg(app, "border"));

    // ItemGroup + Item variants/sizes.
    expect(app.layout("id:rs:items")?.height).toBeGreaterThan(0);
    for (const variant of ["outline", "muted"] as const) {
      for (const size of ["sm", "compact"] as const) {
        const id = `id:rs:item:${variant}:${size}`;
        expect(app.layout(id)?.height).toBeGreaterThan(0);
        if (variant === "muted") {
          expect(app.accessibility(id)?.role).toBe("button");
          expect(app.viewStyle(id)?.backgroundColor).toBe(size === "sm" ? probeBg(app, "muted") : undefined);
        }
      }
      expect(app.layout(`id:rs:item:${variant}:sm`)!.height).toBeGreaterThan(
        app.layout(`id:rs:item:${variant}:compact`)!.height,
      );
    }
  });

  test(`buttons and badges match agentui af666c4 hover fills in ${colorScheme}`, async () => {
    const app = await open(fixture, { platform: "macos", colorScheme, width: 1600, height: 1000 });
    const restBg = (id: string) => app.viewStyle(`id:${id}`)?.backgroundColor;
    // Buttons + IconButtons (agentui button.tsx:14-27, af666c4).
    for (const variant of buttonVariants) {
      const targets = [...buttonSizes.map(([s]) => `rs:button:${variant}:${s}`), `rs:icon:${variant}`];
      for (const id of targets) {
        const before = restBg(id);
        await app.hover(`id:${id}`);
        const after = restBg(id);
        if (variant === "default") expect({ id, after }).toEqual({ id, after: probeBg(app, "primary-hover") });
        else if (variant === "outline") expect({ id, after }).toEqual({ id, after: probeBg(app, "muted") });
        else if (variant === "ghost")
          expect({ id, after }).toEqual({ id, after: probeBg(app, dark ? "muted-50" : "muted") });
        else if (variant === "destructive")
          expect({ id, after }).toEqual({ id, after: probeBg(app, dark ? "destructive-30" : "destructive-20") });
        else if (variant === "secondary") {
          expect(after).toBeTruthy();
          expect(after).not.toBe(before);
        } else {
          expect({ id, after }).toEqual({ id, after: undefined });
        }
      }
    }
    // Badges (agentui badge.tsx:10-27, af666c4): only ghost fills on hover; [a]:hover does not apply to <button>.
    for (const variant of badgeVariants) {
      for (const id of [`rs:badge:${variant}`, `rs:badge:${variant}:press`]) {
        const before = restBg(id);
        await app.hover(`id:${id}`);
        const after = restBg(id);
        if (variant === "ghost") {
          expect({ id, after }).toEqual({ id, after: probeBg(app, dark ? "muted-50" : "muted") });
        } else {
          expect({ id, after }).toEqual({ id, after: before });
        }
      }
    }
  });

  test(`text sizes, tones, spinners and button inks match agentui af666c4 in ${colorScheme}`, async () => {
    const app = await open(fixture, { platform: "macos", colorScheme, width: 1600, height: 1000 });
    for (const [size, fontSize, lineHeight] of textScale) {
      const style = app.spanStyle(`text:Size ${size} rs`);
      expect({ size, fontSize: style.fontSize, lineHeight: style.lineHeight }).toEqual({ size, fontSize, lineHeight });
      expect(app.layout(`id:rs:text:${size}`)?.height).toBe(lineHeight);
    }
    for (const [size, pt] of spinnerPoints) {
      const box = app.layout(`label:Loading ${size} rs`);
      expect({ size, box: [box?.width, box?.height] }).toEqual({ size, box: [pt, pt] });
    }
    for (const tone of ["default", "muted", "subtle", "destructive", "success", "warning", "info"] as const) {
      const style = app.spanStyle(`text:Tone ${tone} rs`);
      expect({ tone, color: style.color, weight: style.fontWeight }).toEqual({
        tone,
        color: probeInk(app, tone),
        weight: 500,
      });
    }
    const buttonInks = {
      default: probeInk(app, "primary-foreground"),
      secondary: probeInk(app, "secondary-foreground"),
      outline: probeInk(app, "default"),
      ghost: probeInk(app, "default"),
      destructive: probeInk(app, "destructive"),
      link: probeInk(app, "primary"),
    };
    for (const variant of buttonVariants) {
      const style = app.spanStyle(`id:rs:button:${variant}:default >> text:Save`);
      expect({ variant, color: style.color, fontSize: style.fontSize, weight: style.fontWeight }).toEqual({
        variant,
        color: buttonInks[variant],
        fontSize: 14,
        weight: 500,
      });
    }
  });
}
