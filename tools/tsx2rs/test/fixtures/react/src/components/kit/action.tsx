// Minimal variant + polymorphic Slot fixture for compiler tests.
import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const actionVariants = cva(
  "inline-flex items-center justify-center gap-1.5 rounded-sm font-medium disabled:opacity-50",
  {
    variants: {
      kind: {
        solid: "bg-primary text-primary-foreground hover:bg-primary/85",
        subtle: "bg-muted text-foreground hover:bg-muted/80",
        bordered: "border bg-background text-foreground hover:bg-muted",
        plain: "text-foreground hover:bg-muted",
      },
      scale: {
        compact: "h-7 px-2.5 text-xs",
        regular: "h-8 px-3 text-sm",
        large: "h-10 px-4 text-sm",
        square: "size-8",
      },
    },
    defaultVariants: {
      kind: "solid",
      scale: "regular",
    },
  },
);

function Action({
  className,
  kind,
  scale,
  asChild = false,
  ...rest
}: React.ComponentProps<"button"> & VariantProps<typeof actionVariants> & { asChild?: boolean }) {
  const Element = asChild ? Slot : "button";
  return <Element className={cn(actionVariants({ kind, scale, className }))} {...rest} />;
}

export { Action, actionVariants };
