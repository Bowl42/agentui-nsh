// A compound component, for the core's tests: a context of optional
// callbacks made by a memo and given by React 19's `<LampContext value>`,
// read through a hook that throws outside it; a part wrapping another part
// that reads it; labels indexed by the state; a CSS variable its style sets
// and its parts' classes read; classes and an element held in consts.
import * as React from "react";

import { cn } from "@/lib/utils";

type LampState = "off" | "dim" | "on";

type LampLabels = {
  off: string;
  dim: string;
  on: string;
  /** The switch's name. */
  toggle: string;
};

const defaultLampLabels: LampLabels = {
  off: "Off",
  dim: "Dim",
  on: "On",
  toggle: "Toggle",
};

type LampContext = {
  state: LampState;
  onToggle: ((on: boolean) => void) | undefined;
  onReset: (() => void) | undefined;
  labels: LampLabels;
};

const LampContext = React.createContext<LampContext | null>(null);

function useLamp(part: string) {
  const context = React.useContext(LampContext);
  if (!context) throw new Error(`${part} must be used within Lamp`);
  return context;
}

export function Lamp({
  state,
  level = 0,
  onToggle,
  onReset,
  labels: labelsProp,
  className,
  style,
  ...props
}: React.ComponentProps<"div"> & {
  state: LampState;
  level?: number;
  onToggle?: (on: boolean) => void;
  onReset?: () => void;
  labels?: Partial<LampLabels>;
}) {
  const labels = React.useMemo(() => ({ ...defaultLampLabels, ...labelsProp }), [labelsProp]);
  const context = React.useMemo(() => ({ state, onToggle, onReset, labels }), [state, onToggle, onReset, labels]);
  const glow = Math.min(1, Math.max(0, level));
  return (
    <LampContext value={context}>
      <div
        data-slot="lamp"
        style={{ "--lamp-glow": glow, ...style } as React.CSSProperties}
        className={cn("flex items-center gap-2 whitespace-nowrap mask-t-from-50%", className)}
        {...props}
      />
    </LampContext>
  );
}

export function LampBulb({ className, ...props }: React.ComponentProps<"div">) {
  const { state, onReset, labels } = useLamp("LampBulb");
  const resets = state === "on" && onReset !== undefined;
  const box = cn("relative size-8 rounded-full", className);
  const halo = <span aria-hidden className="absolute inset-0 rounded-full bg-foreground scale-[calc(1+var(--lamp-glow)*0.5)] opacity-10" />;
  return resets ? (
    <button type="button" data-slot="lamp-bulb" aria-label={labels.on} onClick={onReset} className={box}>
      {halo}
    </button>
  ) : (
    <div data-slot="lamp-bulb" className={box} {...props}>
      {halo}
      <span>{labels[state]}</span>
    </div>
  );
}

function LampButton({ pressed, className, ...props }: React.ComponentProps<"button"> & { pressed?: boolean }) {
  const { state } = useLamp("LampButton");
  return (
    <button
      type="button"
      data-slot="lamp-button"
      aria-pressed={pressed}
      className={cn("rounded-full", state === "off" && "opacity-50", className)}
      {...props}
    />
  );
}

export function LampSwitch(props: React.ComponentProps<typeof LampButton>) {
  const { state, onToggle, labels } = useLamp("LampSwitch");
  return <LampButton aria-label={labels.toggle} pressed={state !== "off"} onClick={() => onToggle?.(state === "off")} {...props} />;
}

export { LampButton };
