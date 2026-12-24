// Placeholder sizes, for the back end's tests: a component's `data-size={size}`
// on another that takes a `size`, passed on where its values are the other's,
// its own where they are not (agentui's ViewerFilter on InputGroup).
import type { ReactNode } from "react";

import { cn } from "@/lib/utils";

function Frame({ size = "default", className, children }: { size?: "default" | "lg"; className?: string; children?: ReactNode }) {
  return (
    <div data-size={size} className={cn("flex h-8 items-center data-[size=lg]:h-11", className)}>
      {children}
    </div>
  );
}

export function WideBox({ size = "default", children }: { size?: "default" | "lg"; children?: ReactNode }) {
  return <Frame data-size={size}>{children}</Frame>;
}

export function SmallBox({ size = "default", children }: { size?: "default" | "sm"; children?: ReactNode }) {
  return (
    <Frame data-size={size} className="h-7 data-[size=sm]:h-6">
      {children}
    </Frame>
  );
}
