// Minimal plain layout container fixture with no primitives or blockers.
import * as React from "react";
import { cn } from "@/lib/utils";

function Frame({ className, ...rest }: React.ComponentProps<"div">) {
  return <div className={cn("flex flex-col gap-3 rounded-lg border bg-card p-4 text-card-foreground", className)} {...rest} />;
}

function FrameHead({ className, ...rest }: React.ComponentProps<"div">) {
  return <div className={cn("flex flex-col gap-1", className)} {...rest} />;
}

function FrameHeading({ className, ...rest }: React.ComponentProps<"div">) {
  return <div className={cn("text-sm font-semibold", className)} {...rest} />;
}

function FrameSubtext({ className, ...rest }: React.ComponentProps<"div">) {
  return <div className={cn("text-xs text-muted-foreground", className)} {...rest} />;
}

function FrameBody({ className, ...rest }: React.ComponentProps<"div">) {
  return <div className={cn("flex flex-col gap-2", className)} {...rest} />;
}

function FrameFoot({ className, ...rest }: React.ComponentProps<"div">) {
  return <div className={cn("flex flex-row items-center justify-end gap-2", className)} {...rest} />;
}

export { Frame, FrameHead, FrameHeading, FrameSubtext, FrameBody, FrameFoot };
