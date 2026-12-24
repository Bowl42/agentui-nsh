// Minimal overlay/modal fixture covering Radix Dialog primitives and controlled open state.
import * as React from "react";
import * as DialogPrimitive from "@radix-ui/react-dialog";
import { XIcon } from "lucide-react";
import { cn } from "@/lib/utils";

function Modal({
  open,
  defaultOpen,
  onOpenChange,
  children,
}: {
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  children?: React.ReactNode;
}) {
  return (
    <DialogPrimitive.Root open={open} defaultOpen={defaultOpen} onOpenChange={onOpenChange}>
      {children}
    </DialogPrimitive.Root>
  );
}

function ModalTrigger({ ...rest }: React.ComponentProps<typeof DialogPrimitive.Trigger>) {
  return <DialogPrimitive.Trigger {...rest} />;
}

function ModalBackdrop({ className, ...rest }: React.ComponentProps<typeof DialogPrimitive.Overlay>) {
  return <DialogPrimitive.Overlay className={cn("fixed inset-0 z-40 bg-black/40", className)} {...rest} />;
}

function ModalPanel({
  className,
  children,
  dismissible = true,
  ...rest
}: React.ComponentProps<typeof DialogPrimitive.Content> & { dismissible?: boolean }) {
  return (
    <DialogPrimitive.Portal>
      <ModalBackdrop />
      <DialogPrimitive.Content
        className={cn("z-50 flex w-full max-w-md flex-col gap-3 rounded-lg border bg-background p-5", className)}
        {...rest}
      >
        {children}
        {dismissible && (
          <DialogPrimitive.Close className="absolute top-3 right-3 rounded-sm opacity-75 hover:opacity-100">
            <XIcon />
            <span className="sr-only">Dismiss</span>
          </DialogPrimitive.Close>
        )}
      </DialogPrimitive.Content>
    </DialogPrimitive.Portal>
  );
}

function ModalHeading({ className, ...rest }: React.ComponentProps<typeof DialogPrimitive.Title>) {
  return <DialogPrimitive.Title className={cn("text-base font-semibold", className)} {...rest} />;
}

function ModalSummary({ className, ...rest }: React.ComponentProps<typeof DialogPrimitive.Description>) {
  return <DialogPrimitive.Description className={cn("text-sm text-muted-foreground", className)} {...rest} />;
}

export { Modal, ModalTrigger, ModalBackdrop, ModalPanel, ModalHeading, ModalSummary };
