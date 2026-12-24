// The TSX library's single ComposerSelect (items as data) as agentui's
// composition (gallery/ui-faces.tsx exports it): ComposerSelect, its trigger
// and value, its content, its list and an item per entry, all from the Rust
// crate. The TSX library's ComposerModePicker and ComposerOptionButton are
// agentui's too., "ComposerSelect".
import { type JSX, signal } from "nsh";
import * as native from "agentui/native";
import {
  type ComposerSelectOption,
  type ComposerSelectProps,
  type ComposerModePicker as TsxComposerModePicker,
} from "../src/components/composer-select";
import { type ButtonProps } from "../src/ui/button";

type ModePickerProps = Parameters<typeof TsxComposerModePicker>[0];

/** The TSX library's ComposerSelect over agentui's parts. */
export function ComposerSelectFace(props: ComposerSelectProps) {
  const current = () => props.items.find((item) => item.value === props.value);
  const shown = () => props.valueLabel ?? current()?.label ?? props.title;
  // The TSX library's `searchable` says it outright; else agentui's `searchFrom`.
  const searchFrom = () => (props.searchable === true ? 0 : props.searchable === false ? 1e9 : (props.searchFrom ?? 10));
  // A disabled select does not open, as the TSX library's.
  const own = signal(props.defaultOpen ?? false);
  return (
    <native.ComposerSelect
      value={props.value ?? undefined}
      open={props.open ?? own()}
      onValueChange={(e) => props.onValueChange?.(e.value)}
      onOpenChange={(e) => {
        if (props.disabled && e.open) return;
        own.set(e.open);
        props.onOpenChange?.(e.open, e.reason);
      }}
    >
      <native.ComposerSelectTrigger
        testID={props.testID}
        class={props.class}
        field={props.field}
        chevron={props.chevron !== false}
        disabled={props.disabled}
        destructive={current()?.tone === "destructive"}
        accessibilityLabel={props.label ?? `${props.title}: ${shown()}`}
      >
        {current()?.icon ? <native.Icon name={current()!.icon!} size="sm" /> : undefined}
        <native.ComposerSelectValue text={shown()} />
        {props.triggerEnd}
      </native.ComposerSelectTrigger>
      <native.ComposerSelectContent
        title={props.title}
        doneLabel={props.labels?.done}
        testID={props.testID ? `${props.testID}:content` : undefined}
        footer={props.footer}
      >
        {props.header}
        <native.ComposerSelectList
          accessibilityLabel={props.title}
          searchFrom={searchFrom()}
          search={props.query}
          onSearchChange={(e) => props.onQueryChange?.(e.search)}
          labels={{ search: props.labels?.search ?? "Search", empty: props.labels?.empty ?? "No matches" }}
        >
          <Each of={props.items} key={(item) => item.value}>
            {(item) => <SelectItem item={item()} testID={props.testID} />}
          </Each>
        </native.ComposerSelectList>
        {props.children}
        {props.loading ? <native.Spinner /> : undefined}
      </native.ComposerSelectContent>
    </native.ComposerSelect>
  );
}

function SelectItem(props: { item: ComposerSelectOption; testID?: string }) {
  const item = () => props.item;
  return (
    <native.ComposerSelectItem
      value={item().value}
      text={item().children === undefined ? item().label : undefined}
      description={item().description ?? item().disabledReason}
      detail={item().detail}
      keywords={[...(item().keywords ?? []), ...(item().group ? [item().group!] : [])]}
      disabled={item().disabled || !!item().disabledReason}
      pinned={item().pinned}
      destructive={item().tone === "destructive"}
      tickTestID={props.testID ? `${props.testID}:tick:${item().value}` : undefined}
      icon={item().icon ? <native.Icon name={item().icon!} /> : undefined}
    >
      {item().children}
    </native.ComposerSelectItem>
  );
}

/** The TSX library's ComposerModePicker: agentui's, its label a function the face calls. */
export function ComposerModePickerFace(props: ModePickerProps) {
  const current = () => props.modes.find((mode) => mode.value === props.value);
  const shown = () => current()?.label ?? props.value ?? "";
  const title = () => props.title ?? "Permissions";
  return (
    <native.ComposerSelect
      value={props.value ?? undefined}
      open={props.open}
      onValueChange={(e) => props.onValueChange?.(e.value)}
      onOpenChange={(e) => {
        if (props.disabled && e.open) return;
        props.onOpenChange?.(e.open, e.reason);
      }}
    >
      <native.ComposerSelectTrigger
        testID={props.testID}
        class={props.class}
        chevron={props.chevron !== false}
        disabled={props.disabled}
        destructive={current()?.tone === "destructive"}
        accessibilityLabel={props.label ? props.label(shown()) : `Permissions: ${shown()}`}
      >
        {current()?.icon ? <native.Icon name={current()!.icon!} size="sm" /> : undefined}
        <native.ComposerSelectValue text={shown()} />
      </native.ComposerSelectTrigger>
      <native.ComposerSelectContent
        title={title()}
        doneLabel={props.doneLabel}
        class="w-84"
        testID={props.testID ? `${props.testID}:content` : undefined}
        footer={props.footer}
      >
        <native.ComposerSelectList accessibilityLabel={title()}>
          <Each of={props.modes} key={(mode) => mode.value}>
            {(mode) => <SelectItem item={mode()} testID={props.testID} />}
          </Each>
        </native.ComposerSelectList>
      </native.ComposerSelectContent>
    </native.ComposerSelect>
  );
}

/** The TSX library's ComposerOptionButton: agentui's, its icon and spinner as children. */
export function ComposerOptionButtonFace(
  props: Partial<ButtonProps> & { chevron?: boolean; pressed?: boolean; children?: JSX.Element },
) {
  return (
    <native.ComposerOptionButton
      testID={props.testID}
      pressed={props.pressed}
      class={props.class}
      chevron={props.chevron || props.iconEnd === "ArrowDown01"}
      disabled={props.disabled || props.loading}
      accessibilityLabel={props.accessibilityLabel}
      onPress={() => props.onPress?.()}
    >
      {props.loading || props.showSpinner ? (
        <native.Spinner />
      ) : props.icon ? (
        <native.Icon name={props.icon} size="sm" />
      ) : undefined}
      {props.children}
      {props.iconEnd && props.iconEnd !== "ArrowDown01" ? <native.Icon name={props.iconEnd} size="sm" /> : undefined}
    </native.ComposerOptionButton>
  );
}
