// The TSX library's CoverPage and FieldDialog as agentui's composition (gallery/ui-faces.tsx
// exports them): CoverPage with its header, search, body and footer, and FieldDialog, from the
// Rust crate. What Rust cannot read is passed on: the shell's bottom inset (a TSX context) and
// the keyboard's height (a test's stand-in reaches JS only)..
import { keyboardFrame, platform } from "nsh";
import * as native from "agentui/native";
import { type CoverPageProps } from "../src/components/cover-page";
import { type FieldDialogProps } from "../src/components/field-dialog";

/** The TSX library's CoverPage over agentui's parts. */
export function CoverPageFace(props: CoverPageProps) {
  const id = () => props.testID ?? "cover-page";
  return (
    <native.CoverPage
      open={props.open}
      onOpenChange={(e) => props.onOpenChange(e.open)}
      onOpen={() => props.initialFocus?.()?.focus()}
      testID={props.testID}
      container={props.container}
      systemInsets={{
        top: props.systemInsets?.top,
        end: props.systemInsets?.end,
        bottom: props.systemInsets?.bottom,
      }}
      keyboard={keyboardFrame().height}
    >
      {props.header ?? (
        <native.CoverPageHeader testID={`${id()}:header`}>
          {props.start !== undefined ? (
            <native.CoverPageAction start>{props.start}</native.CoverPageAction>
          ) : (
            <native.CoverPageBack label={props.labels?.back ?? "Back"} />
          )}
          <native.CoverPageTitle text={props.title} />
          <native.CoverPageAction>{props.action}</native.CoverPageAction>
        </native.CoverPageHeader>
      )}
      {props.search !== undefined ? <native.CoverPageSearch>{props.search}</native.CoverPageSearch> : undefined}
      <native.CoverPageBody testID={`${id()}:body`}>{props.children}</native.CoverPageBody>
      {props.footer !== undefined ? <native.CoverPageFooter>{props.footer}</native.CoverPageFooter> : undefined}
    </native.CoverPage>
  );
}

/** The TSX library's FieldDialog: agentui's, its fields given the form's submit. */
export function FieldDialogFace(props: FieldDialogProps) {
  const submit = () => {
    if (props.canSave !== false && !props.pending) props.onSave();
  };
  return (
    <native.FieldDialog
      open={props.open}
      onOpenChange={(e) => props.onOpenChange(e.open)}
      onSave={() => props.onSave()}
      title={props.title}
      description={props.description}
      canSave={props.canSave !== false}
      pending={props.pending}
      labels={{ save: props.labels?.save ?? "Save", cancel: props.labels?.cancel ?? "Cancel" }}
      keyboard={keyboardFrame().height}
      idiom={platform.idiom}
    >
      {props.children(submit)}
    </native.FieldDialog>
  );
}
