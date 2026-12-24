// Minimal popup menu fixture covering Radix DropdownMenu primitives, controlled state, and union props.
import * as React from "react";
import * as MenuPrimitive from "@radix-ui/react-dropdown-menu";
import { CheckIcon } from "lucide-react";
import { cn } from "@/lib/utils";

function PopupMenu({ open, onOpenChange, children }: React.ComponentProps<typeof MenuPrimitive.Root>) {
  return (
    <MenuPrimitive.Root open={open} onOpenChange={onOpenChange}>
      {children}
    </MenuPrimitive.Root>
  );
}

function PopupMenuTrigger({ ...rest }: React.ComponentProps<typeof MenuPrimitive.Trigger>) {
  return <MenuPrimitive.Trigger {...rest} />;
}

function PopupMenuList({
  className,
  offset = 6,
  ...rest
}: Omit<React.ComponentProps<typeof MenuPrimitive.Content>, "sideOffset"> & { offset?: number }) {
  return (
    <MenuPrimitive.Portal>
      <MenuPrimitive.Content
        sideOffset={offset}
        className={cn("z-50 min-w-36 rounded-md border bg-popover p-1 text-popover-foreground", className)}
        {...rest}
      />
    </MenuPrimitive.Portal>
  );
}

function PopupMenuEntry({
  className,
  inset,
  intent = "normal",
  ...rest
}: React.ComponentProps<typeof MenuPrimitive.Item> & {
  inset?: boolean;
  intent?: "normal" | "danger";
}) {
  return (
    <MenuPrimitive.Item
      data-intent={intent}
      className={cn(
        "flex items-center gap-2 rounded-sm px-2 py-1 text-sm focus:bg-muted data-[intent=danger]:text-destructive",
        inset && "pl-7",
        className,
      )}
      {...rest}
    />
  );
}

function PopupMenuToggle({
  className,
  children,
  checked = false,
  ...rest
}: React.ComponentProps<typeof MenuPrimitive.CheckboxItem> & { checked?: boolean }) {
  return (
    <MenuPrimitive.CheckboxItem
      className={cn("relative flex items-center gap-2 rounded-sm py-1 pr-2 pl-7 text-sm focus:bg-muted", className)}
      checked={checked}
      {...rest}
    >
      <span className="absolute left-2 flex size-3.5 items-center justify-center">
        <MenuPrimitive.ItemIndicator>
          <CheckIcon className="size-3.5" />
        </MenuPrimitive.ItemIndicator>
      </span>
      {children}
    </MenuPrimitive.CheckboxItem>
  );
}

function PopupMenuRule({ className, ...rest }: React.ComponentProps<typeof MenuPrimitive.Separator>) {
  return <MenuPrimitive.Separator className={cn("my-1 h-px bg-border", className)} {...rest} />;
}

export { PopupMenu, PopupMenuTrigger, PopupMenuList, PopupMenuEntry, PopupMenuToggle, PopupMenuRule };
