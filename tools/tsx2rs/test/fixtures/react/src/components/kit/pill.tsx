// Minimal inline tag fixture covering cva, Slot, and cn class merging.
import * as React from "react";
import { Slot } from "@radix-ui/react-slot";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "@/lib/utils";

const pillVariants = cva("inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-xs font-medium", {
  variants: {
    tone: {
      neutral: "border-transparent bg-muted text-foreground",
      accent: "border-transparent bg-primary text-primary-foreground",
      danger: "border-transparent bg-destructive text-white",
      hollow: "border-border text-foreground",
    },
  },
  defaultVariants: {
    tone: "neutral",
  },
});

function Pill({
  className,
  tone,
  asChild = false,
  ...rest
}: React.ComponentProps<"span"> & VariantProps<typeof pillVariants> & { asChild?: boolean }) {
  const Element = asChild ? Slot : "span";
  return <Element className={cn(pillVariants({ tone }), className)} {...rest} />;
}

export { Pill, pillVariants };
