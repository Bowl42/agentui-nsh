// The TSX faces of Rust components (docs/porting-rust.md, "TSX faces"): what
// Rust cannot see of TSX props (whether a handler is given, whether children
// are a string, a JSX prop it must place inside a nested component) turned
// into props it can. scripts/index.ts exports these in place of the crate's.
import {
  announce,
  type Bounds,
  cleanup,
  Clipboard,
  colorScheme,
  computed,
  context,
  effect,
  Image,
  type InputRef,
  type JSX,
  keyboardFrame,
  type KeyEvent,
  keymap,
  lifecycle,
  platform,
  reduceMotion,
  safeArea,
  Scroll,
  type ScrollEvent,
  type ScrollRef,
  ShaderEffect,
  signal,
  split,
  Text as BaseText,
  token,
  View,
  type VideoRef,
  type ViewRef,
  type WheelEvent,
  windowSize,
} from "nsh";
import * as native from "agentui/native";
import {
  Button as BaseButton,
  Input as BaseInput,
  type InputProps as BaseInputProps,
  Link as BaseLink,
  type LinkProps as BaseLinkProps,
  type OpenChangeReason,
  Popover as BasePopover,
  Sheet as BaseSheet,
  type SheetProps as BaseSheetProps,
  Toolbar as BaseToolbar,
} from "nsh/base";
import { diffFiles as tsxDiffFiles, wordsIn } from "agentui/native";
import type { Clamp as TsxClamp } from "../src/components/clamp";
import type { ImageMark as TsxImageMark } from "../src/components/image-editor";
import type {
  MessageLink as TsxMessageLink,
  MessageMention as TsxMessageMention,
  UserMessage as TsxUserMessage,
  UserMessageText as TsxUserMessageText,
} from "../src/components/user-message";
import type { CopyButton as TsxCopyButton } from "../src/components/copy-button";
import type { ConversationFind as TsxConversationFind } from "../src/components/conversation-find";
import type { ConversationMinimap as TsxConversationMinimap } from "../src/components/conversation-minimap";
import type {
  SelectionActions as TsxSelectionActions,
  SelectionActionsSelection as TsxSelection,
} from "../src/components/selection-actions";
import type { ToolCallData as TsxToolCallData } from "../src/components/tool-call-data";
import type { CodeBlock as TsxCodeBlock } from "../src/ui/code-block";
import type { DiffFile as TsxDiffFile } from "../src/components/diff-block";
import { type Markdown as TsxMarkdown } from "../src/components/markdown";
import type { MessageError as TsxMessageError } from "../src/components/message-error";
import type { MessageOutline as TsxMessageOutline } from "../src/components/message-outline";
import type { MessageReader as TsxMessageReader } from "../src/components/message-reader";
import { type MarkdownHandle, type MarkdownHeading } from "../src/internal/markdown-headings";
import {
  type MessageScrollerButton as TsxMessageScrollerButton,
  type MessageScrollerHandle as TsxMessageScrollerHandle,
  type MessageScrollerNear as TsxMessageScrollerNear,
  type MessageScrollerPart as TsxMessageScrollerPart,
  type MessageScrollerPosition as TsxMessageScrollerPosition,
  type MessageScrollerProps as TsxMessageScrollerProps,
} from "../src/ui/message-scroller";
import {
  type AgentToolCall as TsxAgentToolCall,
  type AgentTurnLabels as TsxAgentTurnLabels,
  type AgentTurnPart as TsxAgentTurnPart,
  type AgentTurnProps as TsxAgentTurnProps,
  type AgentTurnResult as TsxAgentTurnResult,
  type AgentTurnStep as TsxAgentTurnStep,
  type AgentTurnTarget as TsxAgentTurnTarget,
} from "../src/components/agent-turn";
import { type PlanCardProps as TsxPlanCardProps } from "../src/components/plan-card";
import type {
  BrowserProps as TsxBrowserProps,
  BrowserPage as TsxBrowserPage,
  BrowserState as TsxBrowserState,
  BrowserTab as TsxBrowserTab,
  BrowserContent as TsxBrowserContent,
} from "../src/components/browser";
import type {
  BrowserRemote as TsxBrowserRemote,
  BrowserRemoteInput as TsxBrowserRemoteInput,
} from "../src/components/browser-remote";
import type {
  MediaGalleryLabels as TsxMediaGalleryLabels,
  MediaImage as TsxMediaImage,
  MediaItem as TsxMediaItem,
} from "../src/components/media-gallery";
const InvertedTextContext = context<boolean>(false);
const TurnMediaContext = context<
  | {
      columnWidth: () => number;
      reportWidth: (width: number | undefined) => void;
    }
  | undefined
>(undefined);
const RequestQuestionnaireLayout = context(false);
import {
  type AgentRequestProps as TsxAgentRequestProps,
  type AgentRequestReview as TsxAgentRequestReview,
} from "../src/components/agent-request";
import { ComposerFace, ComposerMessageFace, ComposerTakeoverFace } from "./composer-face";
import { ComposerModePickerFace, ComposerOptionButtonFace, ComposerSelectFace } from "./composer-select-face";
import { CoverPageFace, FieldDialogFace } from "./cover-page-face";
import { FolderPickerFace } from "./folder-picker-face";
import { ModelPickerFace } from "./model-picker-face";
import {
  AgentAppConversationListFace,
  AgentAppConversationRowFace,
  AgentAppConversationsFace,
  AgentAppProjectFace,
  AgentAppAreaSidebarFace,
  AgentAppPageFace,
  AgentAppRailBrandFace,
  AgentAppSidebarTitleFace,
  AgentAppRailItemFace,
  AgentAppSidebarFace,
  ComposerContextFace,
  FoldProviderFace,
  ProjectPickerFace,
  useFoldFace,
  useFoldStoreFace,
  useSetFoldFace,
} from "./shell-face";
import { type ComposerQueueProps as TsxComposerQueueProps } from "../src/components/composer-queue";
import { type UsageMeterBreakdown as TsxUsageMeterBreakdown } from "../src/components/usage-meter";

type Native<T extends (props: never) => unknown> = Parameters<T>[0];

export function Badge(props: Omit<Native<typeof native.Badge>, "pressable">) {
  return <native.Badge {...props} pressable={props.onPress !== undefined} />;
}

// SidebarMenuButton: agentui's renders a `<button>` unless given another element (an address
// makes it a link), so it is pressable by default: a DropdownMenu's trigger or a row the app
// presses.
export function SidebarMenuButton(props: Native<typeof native.SidebarMenuButton>) {
  return <native.SidebarMenuButton {...props} pressable={props.pressable ?? props.href === undefined} />;
}
export function Item(props: Omit<Native<typeof native.Item>, "pressable">) {
  return <native.Item {...props} pressable={props.onPress !== undefined} />;
}

export function ItemTitle(
  props: Omit<Native<typeof native.ItemTitle>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.ItemTitle testID={props.testID} class={props.class} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.ItemTitle>
  );
}

export function Label(props: Omit<Native<typeof native.Label>, "text" | "children"> & { children?: JSX.Element }) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.Label
      testID={props.testID}
      class={props.class}
      htmlFor={props.htmlFor}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.Label>
  );
}

// FieldLabel is agentui's Label in a field: string children are its `text`, the name it gives.
export function FieldLabel(
  props: Omit<Native<typeof native.FieldLabel>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.FieldLabel
      testID={props.testID}
      class={props.class}
      htmlFor={props.htmlFor}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.FieldLabel>
  );
}

// A FieldLegend names its FieldSet (HTML's legend): string children are its `text`.
export function FieldLegend(
  props: Omit<Native<typeof native.FieldLegend>, "text" | "children"> & { children?: JSX.Element },
) {
  const [, rest] = split(props, ["children"]);
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.FieldLegend {...rest} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.FieldLegend>
  );
}

// base-ui's `initialFocus` (a function returning the element to focus): the ref is TSX's, so the
// face focuses it as the Rust popup says it is shown (its `Open`, nsh-base Popover's idiom).
// Also supports the TSX library's `title`, `description`, and lazy function children.
export function Popover(
  props: Omit<Native<typeof native.Popover>, "children"> & {
    initialFocus?: () => { focus(): void } | null | undefined;
    title?: string;
    description?: string;
    children?: JSX.Element | (() => JSX.Element);
  },
) {
  const [, rest] = split(props, ["initialFocus", "onOpen", "title", "description", "children"]);
  const body = () => (typeof props.children === "function" ? props.children() : props.children);
  return (
    <native.Popover
      {...rest}
      onOpen={() => {
        props.initialFocus?.()?.focus();
        props.onOpen?.();
      }}
    >
      <If when={props.title !== undefined || props.description !== undefined} else={body()}>
        <Scroll testID={props.testID ? `${props.testID}:body` : undefined} class="min-h-0 shrink">
          <View role="dialog" accessibilityLabel={props.title} accessibilityDescription={props.description} class="gap-2">
            {body()}
          </View>
        </Scroll>
      </If>
    </native.Popover>
  );
}

export function PopoverTitle(
  props: Omit<Native<typeof native.PopoverTitle>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.PopoverTitle testID={props.testID} class={props.class} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.PopoverTitle>
  );
}

export function PopoverDescription(
  props: Omit<Native<typeof native.PopoverDescription>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.PopoverDescription
      testID={props.testID}
      class={props.class}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.PopoverDescription>
  );
}

// A Dialog's (AlertDialog's) `initialFocus`, as a Popover's: focused as the Rust dialog says it is shown.
// Also supports the TSX library's `title`/`description` shorthand (defaultOpen true when mounted without `open`/`trigger`).
export function Dialog(
  props: Native<typeof native.Dialog> & {
    initialFocus?: () => { focus(): void } | null | undefined;
    title?: string;
    description?: string;
    showCloseButton?: boolean;
    labels?: { close?: string };
    closeLabel?: string;
  },
) {
  const [, rest] = split(props, [
    "initialFocus",
    "onOpen",
    "title",
    "description",
    "showCloseButton",
    "labels",
    "closeLabel",
    "children",
    "defaultOpen",
  ]);
  const hasTitle = props.title !== undefined;
  return (
    <native.Dialog
      {...rest}
      defaultOpen={props.defaultOpen ?? (hasTitle && props.open === undefined && props.trigger === undefined ? true : undefined)}
      showCloseButton={props.showCloseButton}
      closeLabel={props.closeLabel ?? props.labels?.close}
      onOpen={() => {
        props.initialFocus?.()?.focus();
        props.onOpen?.();
      }}
    >
      <If when={hasTitle}>
        <native.DialogHeader>
          <native.DialogTitle text={props.title} />
          <If when={props.description !== undefined}>
            <native.DialogDescription text={props.description} />
          </If>
        </native.DialogHeader>
      </If>
      {props.children}
    </native.Dialog>
  );
}

export function AlertDialog(
  props: Native<typeof native.AlertDialog> & { initialFocus?: () => { focus(): void } | null | undefined },
) {
  const [, rest] = split(props, ["initialFocus", "onOpen"]);
  return (
    <native.AlertDialog
      {...rest}
      onOpen={() => {
        props.initialFocus?.()?.focus();
        props.onOpen?.();
      }}
    />
  );
}

export function DialogTitle(
  props: Omit<Native<typeof native.DialogTitle>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.DialogTitle testID={props.testID} class={props.class} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.DialogTitle>
  );
}

export function DialogDescription(
  props: Omit<Native<typeof native.DialogDescription>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.DialogDescription
      testID={props.testID}
      class={props.class}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.DialogDescription>
  );
}

export function AlertDialogTitle(
  props: Omit<Native<typeof native.AlertDialogTitle>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.AlertDialogTitle
      testID={props.testID}
      class={props.class}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.AlertDialogTitle>
  );
}

export function AlertDialogDescription(
  props: Omit<Native<typeof native.AlertDialogDescription>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.AlertDialogDescription
      testID={props.testID}
      class={props.class}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.AlertDialogDescription>
  );
}

const dialogShadow = {
  light: "0 2px 4px oklch(0.205 0 0 / 5%), 0 24px 64px -8px oklch(0.205 0 0 / 22%)",
  dark: "0 24px 64px -8px oklch(0 0 0 / 60%)",
} as const;

export function Sheet(
  props: Native<typeof native.Sheet> & {
    initialFocus?: () => { focus(): void } | null | undefined;
    title?: string;
    contentSpacing?: "default" | "none";
    size?: "default" | "tall" | "full" | "edge";
    topInset?: number;
    blurBackdrop?: boolean;
    responsiveFooter?: boolean;
    showCloseButton?: boolean;
    labels?: { close?: string };
    closeLabel?: string;
    grabber?: boolean;
    footer?: JSX.Element;
    detents?: BaseSheetProps["detents"];
    detent?: BaseSheetProps["detent"];
    defaultDetent?: BaseSheetProps["defaultDetent"];
    onDetentChange?: BaseSheetProps["onDetentChange"];
    onClose?: BaseSheetProps["onClose"];
    onCancel?: BaseSheetProps["onCancel"];
    closeOnEscape?: boolean;
    closeOnBackdropPress?: boolean;
    closeOnSwipe?: boolean;
  },
) {
  const portSheet =
    props.size !== undefined ||
    props.topInset !== undefined ||
    props.contentSpacing !== undefined ||
    props.title !== undefined;
  if (!portSheet) {
    const [, rest] = split(props, ["initialFocus", "onOpen"]);
    return (
      <native.Sheet
        {...rest}
        onOpen={() => {
          props.initialFocus?.()?.focus();
          props.onOpen?.();
        }}
      />
    );
  }
  const internalOpen = signal(props.defaultOpen ?? false);
  const changeOpen = (event: { open: boolean; reason?: unknown }) => {
    if (props.open === undefined || props.open === null) internalOpen.set(event.open);
    props.onOpenChange?.(event as never);
  };
  const backdrop = platform.os === "macos" ? "bg-overlay" : "bg-overlay backdrop-blur-xs";
  const panelClass = () =>
    [
      "bg-popover",
      props.contentSpacing === "none" ? "gap-0 p-0" : "gap-4 p-4",
      props.side === "bottom" || props.side === "top" ? "rounded-(--radius-xl)" : "w-96 max-w-full",
      props.class ?? "",
      props.size === "edge" ? "w-full max-w-full m-0 rounded-none" : "",
    ].join(" ");
  return (
    <BaseSheet
      open={props.open ?? internalOpen()}
      onOpenChange={changeOpen}
      onOpen={() => {
        props.initialFocus?.()?.focus();
        props.onOpen?.();
      }}
      onClose={props.onClose}
      onCancel={props.onCancel}
      closeOnEscape={props.closeOnEscape}
      closeOnBackdropPress={props.closeOnBackdropPress}
      closeOnSwipe={props.closeOnSwipe}
      detents={props.detents}
      detent={props.detent}
      defaultDetent={props.defaultDetent}
      onDetentChange={props.onDetentChange}
      testID={props.testID ?? undefined}
      side={props.side ?? "right"}
      accessibilityLabel={props.title}
      grabber={props.grabber}
      grabberAccessibilityLabel="Resize sheet"
      grabberClass={
        props.size
          ? "w-9 h-1.25 my-2 self-center rounded-(--radius-sm) bg-muted"
          : "w-9 h-1 my-2 self-center rounded-(--radius-sm) bg-muted"
      }
      popupClass={panelClass()}
      popupStyle={{
        boxShadow: dialogShadow[colorScheme()],
        ...(props.size !== "edge" && props.side !== "bottom" && props.side !== "top" && props.topInset !== undefined
          ? { marginTop: props.topInset }
          : {}),
        ...(props.size === "edge"
          ? {
              width: windowSize().width,
              height: windowSize().height,
              maxHeight: windowSize().height,
              paddingBottom: safeArea().bottom,
            }
          : props.size && (props.side === "bottom" || props.side === "top")
            ? {
                maxHeight: Math.max(
                  0,
                  windowSize().height -
                    (props.size === "default" ? 96 : Math.max(props.topInset ?? 16, safeArea().top)),
                ),
                ...(props.size === "full"
                  ? { height: Math.max(0, windowSize().height - Math.max(props.topInset ?? 16, safeArea().top)) }
                  : {}),
                paddingBottom: Math.max(16, safeArea().bottom),
              }
            : {}),
      }}
      backdropClass={props.blurBackdrop === false ? "bg-overlay" : backdrop}
      footer={
        props.footer ? (
          <View
            class={`gap-2 pt-4 shrink-0 ${props.responsiveFooter && windowSize().height <= 480 ? "flex-row-reverse justify-start" : ""}`}
          >
            {props.footer}
          </View>
        ) : undefined
      }
    >
      {props.children}
      <If when={props.showCloseButton !== false}>
        <native.DialogCloseButton
          label={props.labels?.close ?? props.closeLabel}
          onPress={() => changeOpen({ open: false, reason: "cancel" })}
        />
      </If>
    </BaseSheet>
  );
}

export function SheetTitle(
  props: Omit<Native<typeof native.SheetTitle>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.SheetTitle testID={props.testID} class={props.class} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.SheetTitle>
  );
}

export function SheetDescription(
  props: Omit<Native<typeof native.SheetDescription>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.SheetDescription
      testID={props.testID}
      class={props.class}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.SheetDescription>
  );
}

export function Drawer(
  props: Native<typeof native.Drawer> & { initialFocus?: () => { focus(): void } | null | undefined },
) {
  const [, rest] = split(props, ["initialFocus", "onOpen"]);
  return (
    <native.Drawer
      {...rest}
      onOpen={() => {
        props.initialFocus?.()?.focus();
        props.onOpen?.();
      }}
    />
  );
}

export function DrawerTitle(
  props: Omit<Native<typeof native.DrawerTitle>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.DrawerTitle testID={props.testID} class={props.class} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.DrawerTitle>
  );
}

export function DrawerDescription(
  props: Omit<Native<typeof native.DrawerDescription>, "text" | "children"> & { children?: JSX.Element },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.DrawerDescription
      testID={props.testID}
      class={props.class}
      text={plain() ? String(props.children) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.DrawerDescription>
  );
}

// base-ui's slider value is a number or a list (one per thumb): the Rust slider's is a list, so the
// face takes either and reports a number for a single thumb, as base-ui does.
export function Slider(
  props: Omit<Native<typeof native.Slider>, "value" | "defaultValue" | "onValueChange" | "onValueCommitted"> & {
    value?: number | readonly number[];
    defaultValue?: number | readonly number[];
    onValueChange?: (e: { value: number | number[] }) => void;
    onValueCommitted?: (e: { value: number | number[] }) => void;
  },
) {
  const [, rest] = split(props, ["value", "defaultValue", "onValueChange", "onValueCommitted"]);
  const list = (v: number | readonly number[] | undefined) =>
    v === undefined ? undefined : typeof v === "number" ? [v] : [...v];
  const out = (v: number[]) => (v.length === 1 ? v[0] : v);
  return (
    <native.Slider
      {...rest}
      value={list(props.value)}
      defaultValue={list(props.defaultValue)}
      onValueChange={(e) => props.onValueChange?.({ value: out(e.value) })}
      onValueCommitted={(e) => props.onValueCommitted?.({ value: out(e.value) })}
    />
  );
}

// agentui's `description` (a line under the label, what screen readers read after its name,
// `aria-describedby`, and kept out of the name, `aria-hidden`): Rust cannot read a slot's text, so
// a string description is also the item's accessibility description, and its name is the text of
// its string children. Also routes TSX `role="menuitemcheckbox"` items to Rust DropdownMenuCheckboxItem.
export function DropdownMenuItem(
  props: Omit<Native<typeof native.DropdownMenuItem>, "description"> & {
    description?: JSX.Element;
    role?: string;
    checked?: boolean;
    onSelect?: () => void;
  },
) {
  const [, rest] = split(props, ["description", "accessibilityLabel", "role", "checked"]);
  if (props.role === "menuitemcheckbox") {
    return (
      <native.DropdownMenuCheckboxItem
        {...(rest as unknown as Native<typeof native.DropdownMenuCheckboxItem>)}
        checked={props.checked}
        onCheckedChange={() => props.onSelect?.()}
      />
    );
  }
  const plain = () => (typeof props.description === "string" ? props.description : undefined);
  const label = () => {
    if (props.accessibilityLabel !== undefined || props.description === undefined) return props.accessibilityLabel;
    const kids = ([] as unknown[]).concat(props.children);
    const words = kids.filter((k): k is string | number => typeof k === "string" || typeof k === "number");
    return words.length ? words.map(String).join(" ").trim() : undefined;
  };
  return (
    <native.DropdownMenuItem
      {...rest}
      accessibilityLabel={label()}
      accessibilityDescription={plain()}
      description={plain() !== undefined ? <BaseText>{plain()}</BaseText> : props.description}
    />
  );
}

// A submenu's row is made by its Content (nsh-base's submenu takes it as its trigger), where
// its children cannot go: string children are its `text`.
export function DropdownMenuSubTrigger(
  props: Omit<Native<typeof native.DropdownMenuSubTrigger>, "text" | "children"> & { children?: JSX.Element },
) {
  const [, rest] = split(props, ["children"]);
  return <native.DropdownMenuSubTrigger {...rest} text={String(props.children ?? "")} />;
}

// The renderer belongs to the trigger even though Content places its row.
export function ContextMenuSubTrigger(
  props: Omit<Native<typeof native.ContextMenuSubTrigger>, "text" | "children" | "renderLabel"> & { children?: JSX.Element },
) {
  const [, rest] = split(props, ["children"]);
  const label = computed(() => props.children);
  const plain = () => typeof label() === "string" || typeof label() === "number";
  const render = () => (
    <View class="flex-row items-center gap-2">
      {([label()] as JSX.Element[]).flat().map((child) =>
        typeof child === "string" || typeof child === "number" ? <BaseText>{child}</BaseText> : child,
      )}
    </View>
  );
  return <native.ContextMenuSubTrigger {...rest} text={plain() ? String(label()) : undefined} renderLabel={plain() ? undefined : render} />;
}

// The TSX library's tooltip: given as its trigger's `tooltip`, string children or a `content`
// element, a `placement` (agentui's `side`).
export function Tooltip(
  props: Omit<Native<typeof native.Tooltip>, "side" | "children"> & {
    children?: JSX.Element;
    content?: JSX.Element;
    placement?: Native<typeof native.Tooltip>["side"];
  },
) {
  const [, rest] = split(props, ["children", "content", "placement"]);
  return (
    <native.Tooltip {...rest} side={props.placement}>
      {props.content ?? props.children}
    </native.Tooltip>
  );
}

// A progress bar's label names it: Rust cannot read its children's text, so string children are
// its `text`.
export function ProgressLabel(
  props: Omit<Native<typeof native.ProgressLabel>, "text"> & { children?: string | number },
) {
  return (
    <native.ProgressLabel
      testID={props.testID}
      class={props.class}
      text={props.children === undefined ? undefined : String(props.children)}
    />
  );
}

const bubbleVariantCtx = context<() => Native<typeof native.Bubble>["variant"]>(() => "default");

export function Bubble(props: Native<typeof native.Bubble>) {
  return (
    <bubbleVariantCtx.Provider value={() => props.variant ?? "default"}>
      <native.Bubble {...props} />
    </bubbleVariantCtx.Provider>
  );
}

export function BubbleContent(
  props: Omit<Native<typeof native.BubbleContent>, "pressable"> & { block?: boolean; class?: string },
) {
  const [own, rest] = split(props, ["block", "class", "children"]);
  const variant = bubbleVariantCtx();
  return (
    <native.BubbleContent
      {...rest}
      class={own.block ? `w-full ${own.class ?? ""}` : own.class}
      pressable={props.onPress !== undefined}
    >
      <If when={own.block} else={own.children}>
        <InvertedTextContext.Provider value={variant() === "default"}>{own.children}</InvertedTextContext.Provider>
      </If>
    </native.BubbleContent>
  );
}

export function Marker(props: Omit<Native<typeof native.Marker>, "pressable"> & { label?: string }) {
  const [own, rest] = split(props, ["label"]);
  return (
    <native.Marker
      {...rest}
      accessibilityLabel={props.accessibilityLabel ?? own.label}
      pressable={props.onPress !== undefined}
    />
  );
}

// agentui's Chip is its composition (`<Chip><Icon/>name<ChipDetail>..</ChipDetail></Chip>`); the TSX
// library's `icon` and `detail` props are placed as those children.
export function Chip(
  props: Omit<Native<typeof native.Chip>, "children"> & { children?: JSX.Element; icon?: string; detail?: string },
) {
  return (
    <native.Chip variant={props.variant} size={props.size} thumbnail={props.thumbnail} testID={props.testID} class={props.class}>
      {props.icon ? <native.Icon name={props.icon as never} size="sm" tone="muted" /> : undefined}
      {props.children}
      {props.detail ? <native.ChipDetail>{props.detail}</native.ChipDetail> : undefined}
    </native.Chip>
  );
}

// agentui's FloatingButton is a Button whose content is its children (`<Icon/>Jump to end`); the TSX
// library's `icon`, `loading` (agentui's Button shows a Spinner child) and `summary` are placed as
// those children, `label` names it.
export function FloatingButton(
  props: Omit<Native<typeof native.FloatingButton>, "children"> & {
    children?: string;
    icon?: string;
    loading?: boolean;
    label?: string;
    summary?: string;
    testID?: string;
    class?: string;
  },
) {
  return (
    <native.FloatingButton
      variant={props.variant}
      size={props.size}
      visible={props.visible}
      disabled={props.disabled || props.loading}
      accessibilityLabel={props.accessibilityLabel ?? props.label}
      onPress={props.onPress}
      testID={props.testID}
      class={props.class}
    >
      {props.loading ? <native.Spinner /> : props.icon ? <native.Icon name={props.icon as never} /> : undefined}
      {props.children}
      {props.summary ? <native.Text tone="muted">{`· ${props.summary}`}</native.Text> : undefined}
    </native.FloatingButton>
  );
}

// agentui's VoiceMode: its orb is a button that stops the agent only while the app gives
// `onInterrupt`, which Rust cannot see: `interruptible` says so.
export function VoiceMode(props: Omit<Native<typeof native.VoiceMode>, "interruptible">) {
  return <native.VoiceMode {...props} interruptible={props.onInterrupt !== undefined} />;
}

// CopyButton runs wholly in Rust, bridging JS Clipboard writes and async
// CopyData Blobs through CopyButtonMethods (`asyncCopy` / `onCopyRequest`).
export function CopyButton(props: Parameters<typeof TsxCopyButton>[0]) {
  let ref: { finishCopy: (id: number, ok: boolean) => void } | undefined;
  let lastValue: unknown = props.value;
  let ver = 0;
  const version = computed(() => {
    const v = props.value;
    if (v !== lastValue) {
      lastValue = v;
      ver += 1;
    }
    return ver;
  });
  const isString = () => typeof props.value === "string";
  return (
    <native.CopyButton
      ref={(r) => {
        ref = r as typeof ref;
      }}
      value={isString() ? (props.value as string) : ""}
      valueVersion={version()}
      asyncCopy
      onCopyRequest={async ({ id }) => {
        const value = props.value;
        let ok = false;
        try {
          if (typeof value === "string") {
            ok = (await Clipboard.writeText(value)) !== "failed";
          } else {
            const entries = "type" in value ? [value] : value;
            if (!entries.length || entries.some((entry) => !["text/plain", "text/html"].includes(entry.type))) {
              throw new TypeError("CopyButton supports text/plain and text/html representations");
            }
            const formats = await Promise.all(
              entries.map(async (entry) => [entry.type, await (await entry.data()).text()] as const),
            );
            if (props.value !== value) return;
            const data = Object.fromEntries(formats);
            ok = (await Clipboard.write({ text: data["text/plain"] ?? "", html: data["text/html"] })) !== "failed";
          }
        } catch {}
        if (props.value !== value) return;
        ref?.finishCopy(id, ok);
        announce(ok ? (props.labels?.copied ?? "Copied") : (props.labels?.failed ?? "Could not copy"));
      }}
      labels={props.labels}
      showLabel={props.showLabel}
      size={props.size === "xs" || props.size === "sm" || props.size === "default" || props.size === "lg" ? (props.showLabel ? props.size : (`icon-${props.size}` === "icon-default" ? "icon" : `icon-${props.size}`) as never) : (props.size as never)}
      variant={props.variant}
      disabled={props.disabled}
      testID={props.testID}
    />
  );
}

type TsxCodeBlockProps = Parameters<typeof TsxCodeBlock>[0];

// The TSX library's single CodeBlock (`value`, `language`, `title`, `renderer`,
// `maxHeight`, `revealLine`, `revealInset`, `searchTerms`, `minCodeInset`,
// `contentRef`, `renderLine`, `onFoldChange`, ...) unconditionally backed by
// Rust `CodeBlock` + `CodeBlockContent` + `CodeChunks` + `CopyButton`.
export function CodeBlock(props: TsxCodeBlockProps) {
  const lines = () => props.value.replace(/\n$/, "").split("\n");
  const id = (part: string) => (props.testID ? `${props.testID}:${part}` : undefined);
  const start = () => props.startLine ?? 1;
  const rowMode = () => props.renderer === "lines" || props.renderLine !== undefined;
  const customLines = () => props.lineVariants !== undefined || props.renderLine !== undefined;
  return (
    <native.CodeBlock
      testID={props.testID}
      class={props.class}
      lines={Math.max(1, props.lines ?? 12)}
      open={props.open}
      defaultOpen={props.defaultOpen}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onFoldChange={(e) => props.onFoldChange?.(e.folded)}
      revealLine={props.revealLine}
      rowMode={rowMode()}
      variant={props.variant}
      size={props.size}
      labels={{ more: props.labels?.more, less: props.labels?.less, collapse: props.labels?.collapse }}
      countLabel={props.labels?.lines?.(lines().length)}
    >
      <If when={props.showHeader !== false}>
        <native.CodeBlockHeader>
          <native.CodeBlockTitle>
            <BaseText>{props.title ?? props.language ?? "Text"}</BaseText>
          </native.CodeBlockTitle>
          <native.CodeBlockActions>
            {props.actions}
            <CopyButton value={props.value} labels={props.copyLabels} />
          </native.CodeBlockActions>
        </native.CodeBlockHeader>
      </If>
      <If
        when={customLines()}
        else={
          <native.CodeBlockContent
            ref={(r) => {
              if (r) props.contentRef?.(r as unknown as ViewRef);
            }}
            text={props.value}
            renderer={props.renderer}
            maxHeight={props.maxHeight}
            minCodeInset={props.minCodeInset}
            language={props.language}
            wrap={props.wrap}
            lineNumbers={props.lineNumbers}
            startLine={props.startLine}
            searchTerms={props.searchTerms ? [...props.searchTerms] : undefined}
            revealLine={props.revealLine}
            revealInset={props.revealInset}
            onCopyAll={() => void Clipboard.writeText(props.value)}
          />
        }
      >
        <native.CodeBlockContent
          ref={(r) => {
            if (r) props.contentRef?.(r as unknown as ViewRef);
          }}
          sourceText={props.value}
          renderer={props.renderLine !== undefined ? "lines" : props.renderer}
          maxHeight={props.maxHeight}
          minCodeInset={props.minCodeInset}
          wrap={props.wrap}
          lineNumbers={props.lineNumbers}
          startLine={props.startLine}
          onCopyAll={() => void Clipboard.writeText(props.value)}
        >
          <Each of={lines()}>
            {(line, index) => (
              <native.CodeBlockLine
                testID={id(`line-${index()}`)}
                variant={props.lineVariants?.[index()] ?? "default"}
                number={props.lineNumbers ? start() + index() : undefined}
              >
                {props.renderLine ? (
                  props.renderLine(line(), index())
                ) : (
                  <BaseText testID={id(`text-${index()}`)}>{line() || " "}</BaseText>
                )}
              </native.CodeBlockLine>
            )}
          </Each>
        </native.CodeBlockContent>
      </If>
    </native.CodeBlock>
  );
}

// DiffBlock's `diff` is its text or the files a reader gave (agentui's
// `string | readonly DiffFile[]`): Rust takes the two as `diff` and `files`.
export function DiffBlock(
  props: Omit<Native<typeof native.DiffBlock>, "diff" | "files" | "labels" | "linesLabels"> & {
    diff: string | readonly NonNullable<Native<typeof native.DiffBlock>["files"]>[number][];
    labels?: Omit<Partial<NonNullable<Native<typeof native.DiffBlock>["labels"]>>, "lines"> & {
      lines?: (count: number) => string;
    };
  },
) {
  const [, rest] = split(props, ["diff", "labels"]);
  const parsed = () =>
    typeof props.diff === "string"
      ? tsxDiffFiles(props.diff)
      : (props.diff as readonly { hunks: readonly { lines: readonly unknown[] }[] }[]);
  const linesLabels = () => {
    const fn = props.labels?.lines;
    if (!fn) return undefined;
    const out: string[] = [];
    for (const file of parsed()) {
      const count = file.hunks.reduce((total, hunk) => total + hunk.lines.length, 0);
      out[count] = fn(count);
    }
    return Array.from({ length: out.length }, (_, i) => out[i] ?? "");
  };
  const nativeLabels = () => {
    const l = props.labels;
    if (!l) return undefined;
    const out: Record<string, unknown> = {};
    for (const [k, v] of Object.entries(l)) {
      if (typeof v !== "function" && v !== undefined) out[k] = v;
    }
    return out as Native<typeof native.DiffBlock>["labels"];
  };
  return (
    <native.DiffBlock
      {...rest}
      diff={typeof props.diff === "string" ? props.diff : ""}
      files={typeof props.diff === "string" ? undefined : [...props.diff]}
      labels={nativeLabels()}
      linesLabels={linesLabels()}
    />
  );
}

export function ViewerSiblings(props: Omit<Native<typeof native.ViewerSiblings>, "hasPrevious" | "hasNext">) {
  return (
    <native.ViewerSiblings
      {...props}
      hasPrevious={props.onPrevious !== undefined}
      hasNext={props.onNext !== undefined}
    />
  );
}

type TsxMarkdownProps = Parameters<typeof TsxMarkdown>[0];

// Collects link URLs from Markdown source or a parsed Document so JS `linkIsChip`
// predicates can be evaluated once and passed to Rust as `chipUrls`.
function collectMarkdownUrls(source: string | undefined, doc: unknown): string[] {
  const out = new Set<string>();
  if (typeof source === "string") {
    for (const m of source.matchAll(/\]\(([^)\s]+)(?:\s+["'][^"']*["'])?\)/g)) out.add(m[1]);
    for (const m of source.matchAll(/https?:\/\/[^\s<>()]+/g)) out.add(m[0].replace(/[.,;:!?]+$/, ""));
  }
  const walk = (v: unknown) => {
    if (!v || typeof v !== "object") return;
    if (Array.isArray(v)) {
      for (const x of v) walk(x);
      return;
    }
    const obj = v as Record<string, unknown>;
    if (obj.type === "link" && typeof obj.url === "string") out.add(obj.url);
    for (const child of Object.values(obj)) walk(child);
  };
  if (doc) walk(doc);
  return [...out];
}

// agentui's Markdown on Rust `native.Markdown`: every prop
// (document, findMatch, headings/ref, streaming caret, tables, diagrams, links,
// citations, math, long runs) runs on Rust; no TSX Markdown fallback remains.
export function Markdown(props: TsxMarkdownProps) {
  const observed = () => !!props.onHeadings || !!props.ref;
  let nativeRef: native.MarkdownRef | undefined;
  let current: readonly MarkdownHeading[] = [];
  let waiters: Array<(h: readonly MarkdownHeading[]) => void> = [];
  const handle: MarkdownHandle = {
    headings: () => current,
    measureHeadings: () =>
      new Promise<readonly MarkdownHeading[]>((resolve) => {
        if (!nativeRef) {
          resolve(current);
          return;
        }
        waiters.push(resolve);
        nativeRef.measureHeadings();
      }),
    scrollToHeading: (id) => {
      if (!nativeRef) return false;
      void nativeRef.scrollToHeading(id);
      return current.some((h) => h.id === id);
    },
  };
  props.ref?.(handle);
  cleanup(() => {
    const pending = waiters;
    waiters = [];
    for (const w of pending) w(current);
  });
  const streaming = () => props.streaming ?? props.mode === "streaming";
  const chipUrls = computed(() => {
    const check = props.linkIsChip;
    if (!check) return undefined;
    return collectMarkdownUrls(props.children, props.document).filter((url) => check(url));
  });
  const tableLabels = computed(() => {
    const t = props.tableLabels;
    if (!t) return undefined;
    return {
      copy: t.copy,
      copied: t.copied,
      copyFailed: t.copyFailed,
      fullScreen: t.fullScreen,
      close: t.close,
    };
  });
  return (
    <native.Markdown
      ref={(r) => {
        nativeRef = r;
      }}
      testID={props.testID}
      class={props.class}
      document={props.document}
      findMatch={props.findMatch ?? undefined}
      observeHeadings={observed()}
      onHeadings={(e) => {
        current = e.headings.map((h) => ({ ...h, layout: h.layout ?? undefined }));
        const pending = waiters;
        waiters = [];
        for (const w of pending) w(current);
        props.onHeadings?.(current);
      }}
      streaming={streaming()}
      isAnimating={props.isAnimating}
      caret={props.caret}
      math={props.math}
      proseSize={props.proseSize}
      codeLines={props.codeLines}
      codeWrap={props.codeWrap}
      headingOffset={props.headingOffset}
      labels={{ more: props.labels?.more, less: props.labels?.less, collapse: props.labels?.collapse }}
      wrapLabel={props.labels?.wrap}
      sourceLabel={props.labels?.source}
      formulaLabel={props.labels?.formula}
      tableLabels={tableLabels()}
      links={props.links}
      onLinkPress={props.onLinkPress ? (e) => props.onLinkPress?.(e) : undefined}
      linkProtocols={props.linkProtocols ? [...props.linkProtocols] : undefined}
      renderLink={
        props.renderLink
          ? (link) =>
              props.renderLink!({
                url: link.url,
                text: link.text,
                content: [{ type: "text", text: link.text }],
              })
          : undefined
      }
      linkIcon={props.linkIcon ? (url) => props.linkIcon!(url) : undefined}
      chipUrls={chipUrls()}
      drawsDiagrams={props.renderDiagram !== undefined}
      diagramLabels={{
        diagram: props.labels?.diagram,
        showCode: props.labels?.showCode,
        diagramFailed: props.labels?.diagramFailed,
      }}
      onDrawDiagram={(e) => {
        const render = props.renderDiagram;
        if (!render) return;
        // The app's renderer; Rust checks and shows what it draws.
        Promise.resolve()
          .then(() => render(e.code, { ...e.theme, appearance: e.theme.appearance === "dark" ? "dark" : "light" }))
          .then(
            (value) => nativeRef?.diagramDrawn(e.id, { svg: value.svg, width: value.width, height: value.height }),
            () => nativeRef?.diagramFailed(e.id),
          );
      }}
      openable={props.onOpenCode !== undefined}
      onOpenCode={(e) => props.onOpenCode?.({ code: e.code, language: e.language, title: e.title ?? undefined })}
    >
      {props.children}
    </native.Markdown>
  );
}

type TsxMessageErrorProps = Parameters<typeof TsxMessageError>[0];

// agentui's MessageError: `onRetry` given is a "Retry now" button
// (`retryable`); element titles/descriptions cross as slots and function labels bridge through
// `onCountdown` + pre-formatted label overrides.
export function MessageError(props: TsxMessageErrorProps) {
  const secs = signal(0);
  const titleText = () => (typeof props.title === "string" || typeof props.title === "number" ? String(props.title) : "");
  const titleSlot = () =>
    typeof props.title === "string" || typeof props.title === "number" ? undefined : props.title;
  const descText = () =>
    typeof props.description === "string" || typeof props.description === "number"
      ? String(props.description)
      : undefined;
  const descSlot = () =>
    props.description === undefined || typeof props.description === "string" || typeof props.description === "number"
      ? undefined
      : props.description;
  const retryingInLabel = () =>
    props.labels?.retryingIn && secs() > 0 ? props.labels.retryingIn(secs()) : undefined;
  const attemptLabel = () =>
    props.labels?.attempt && props.retry?.attempt !== undefined
      ? props.labels.attempt(props.retry.attempt, props.retry.attempts)
      : undefined;
  const exhaustedLabel = () =>
    props.labels?.exhausted
      ? props.labels.exhausted(props.retry?.attempts ?? props.retry?.attempt)
      : undefined;
  return (
    <native.MessageError
      testID={props.testID}
      class={props.class}
      title={titleText()}
      titleSlot={titleSlot()}
      description={descText()}
      descriptionSlot={descSlot()}
      status={props.status}
      retry={props.retry}
      retryable={props.onRetry !== undefined}
      onRetry={() => props.onRetry?.()}
      onCountdown={(e) => secs.set(e.seconds)}
      action={props.action}
      labels={
        props.labels
          ? {
              retryNow: props.labels.retryNow,
              retrying: props.labels.retrying,
              cancelled: props.labels.cancelled,
              unknown: props.labels.unknown,
            }
          : undefined
      }
      retryingInLabel={retryingInLabel()}
      attemptLabel={attemptLabel()}
      exhaustedLabel={exhaustedLabel()}
    />
  );
}

// The TSX library's single Composer as agentui's composition (gallery/composer-face.tsx).
export function Composer(props: Parameters<typeof ComposerFace>[0]) {
  return ComposerFace(props);
}

// The TSX library's ComposerTakeover over agentui's (gallery/composer-face.tsx).
export function ComposerTakeover(props: Parameters<typeof ComposerTakeoverFace>[0]) {
  return ComposerTakeoverFace(props);
}

// The TSX library's ComposerMessage over Rust native.ComposerMessage.
export function ComposerMessage(props: Parameters<typeof ComposerMessageFace>[0]) {
  return ComposerMessageFace(props);
}

// String children on ComposerShelfBar / ComposerShelfTab pass as `text` so Rust
// renders native Text and computes the shoulder tab's accessible name.
export function ComposerShelfBar(
  props: Omit<Native<typeof native.ComposerShelfBar>, "text" | "children"> & { children?: JSX.Element },
) {
  const [, rest] = split(props, ["children"]);
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.ComposerShelfBar {...rest} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.ComposerShelfBar>
  );
}

export function ComposerShelfTab(
  props: Omit<Native<typeof native.ComposerShelfTab>, "text" | "children"> & { children?: JSX.Element },
) {
  const [, rest] = split(props, ["children"]);
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.ComposerShelfTab {...rest} text={plain() ? String(props.children) : undefined}>
      {plain() ? undefined : props.children}
    </native.ComposerShelfTab>
  );
}

// Bridges the TSX internal ComposerTalkOverlay `measure` callback to Rust `onMeasure`.
export function ComposerTalkOverlay(
  props: Omit<Native<typeof native.ComposerTalkOverlay>, "onMeasure"> & {
    measure?: (target: "cancel" | "edit", bounds: { x: number; y: number; width: number; height: number }) => void;
  },
) {
  const [, rest] = split(props, ["measure"]);
  return (
    <native.ComposerTalkOverlay
      {...rest}
      onMeasure={(e) => {
        if (e.measurement.target === "cancel" || e.measurement.target === "edit") {
          props.measure?.(e.measurement.target, e.measurement.bounds);
        }
      }}
    />
  );
}

// The TSX library's ComposerSelect, ComposerModePicker and ComposerOptionButton over
// agentui's parts (gallery/composer-select-face.tsx).
export function ComposerSelect(props: Parameters<typeof ComposerSelectFace>[0]) {
  return ComposerSelectFace(props);
}
export function ComposerModePicker(props: Parameters<typeof ComposerModePickerFace>[0]) {
  return ComposerModePickerFace(props);
}
export function ComposerOptionButton(props: Parameters<typeof ComposerOptionButtonFace>[0]) {
  return ComposerOptionButtonFace(props);
}

// The TSX library's FolderPicker over agentui's FolderPicker and FolderPickerPanel, its browser
// the TSX library's FilesViewer (gallery/folder-picker-face.tsx).
export function FolderPicker(props: Parameters<typeof FolderPickerFace>[0]) {
  return FolderPickerFace(props);
}

// The TSX library's ComposerQueue over agentui's: a handler given is a flag Rust can see; an
// element `from` is drawn by `renderFrom`, its words (`fromLabel`) read with the row's buttons;
// `onRemove` takes one id (agentui's takes the ids) and `onUpdate` is agentui's `onSaveEdit`.
// The TSX library's ModelPicker over agentui's where it does what it is given
// (gallery/model-picker-face.tsx).
export function ModelPicker(props: Parameters<typeof ModelPickerFace>[0]) {
  return ModelPickerFace(props);
}

export function ComposerQueue(props: TsxComposerQueueProps) {
  const labels = () => {
    const l = props.labels;
    if (!l) return undefined;
    return Object.fromEntries(Object.entries(l).filter(([, v]) => typeof v === "string"));
  };
  // JS functions can run only on the JS side. Resolve the finite set of
  // positions and counts before passing the labels to the native queue.
  const formatted = () => {
    const l = props.labels;
    if (!l) return undefined;
    const items = props.items;
    const count = items.length;
    const byPosition = (format?: (position: number) => string) =>
      format && ["", ...items.map((_, index) => format(index + 1))];
    const byCount = (format?: (n: number) => string, max = count) =>
      format && Array.from({ length: max + 1 }, (_, n) => format(n));
    const added = l.announceQueued ?? l.added;
    const attachments = items.reduce((max, item) => Math.max(max, item.attachments?.length ?? 0), 0);
    return {
      queued: l.queued?.(count),
      more: l.more?.(Math.max(0, count - 1)),
      select: byPosition(l.select),
      selected: byCount(l.selected),
      handle: byPosition(l.move),
      files: byCount(l.files, attachments),
      images: byCount(l.images, attachments),
      editing: byPosition(l.editing),
      messages: byCount(l.messages),
      shown: l.shown && byCount((n) => l.shown!(n, count)),
      announceRemoved: byCount(l.announceRemoved),
      moved: l.announceMoved && byPosition((n) => l.announceMoved!(n, count)),
      added: added && items.map((item) => added(item.text)),
      removed: l.removed,
    };
  };
  return (
    <native.ComposerQueue
      items={props.items.map((item) => ({
        id: item.id,
        text: item.text,
        attachments: (item.attachments ?? []).map((a) => ({ id: a.id, name: a.name, kind: a.kind, src: a.src })),
        icon: item.icon,
        from: item.from !== undefined ? (item.fromLabel ?? "") : undefined,
        editable: item.editable ?? true,
      }))}
      renderFrom={(item) => props.items.find((each) => each.id === item.id)?.from ?? <BaseText>{item.from}</BaseText>}
      editing={props.editing ?? undefined}
      sending={props.sending}
      paused={props.paused}
      pausedReason={props.pausedReason}
      reorderable={props.onReorder !== undefined}
      onReorder={(e) => props.onReorder?.(e.ids)}
      edits={props.onEdit !== undefined}
      onEdit={(e) => props.onEdit?.(e.id)}
      savesEdits={props.onUpdate !== undefined}
      onSaveEdit={(e) => props.onUpdate?.(e.id, e.text)}
      sendsNow={props.onSendNow !== undefined}
      onSendNow={(e) => props.onSendNow?.(e.id)}
      removable={props.onRemove !== undefined}
      onRemove={(e) => e.ids.forEach((id) => props.onRemove?.(id))}
      clearable={props.onClear !== undefined}
      onClear={() => props.onClear?.()}
      resumable={props.onResume !== undefined}
      onResume={() => props.onResume?.()}
      labels={labels()}
      formatted={formatted()}
    />
  );
}

// UsageMeterBreakdown: an action's `onClick` and `onCheckedChange` are the breakdown's events by
// the action's place.
export function UsageMeterBreakdown(props: Parameters<typeof TsxUsageMeterBreakdown>[0]) {
  const [, rest] = split(props, ["actions", "onOpenChange", "children", "rings", "rows"]);
  return (
    <native.UsageMeterBreakdown
      {...rest}
      rings={props.rings ? [...props.rings] : undefined}
      rows={props.rows ? [...props.rows] : []}
      actions={(props.actions ?? []).map((a) => ({
        key: a.key,
        label: a.label,
        shortcut: a.shortcut,
        checked: a.checked,
        disabled: a.disabled,
      }))}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onAction={(e) => props.actions?.[e.index]?.onClick?.()}
      onActionCheckedChange={(e) => props.actions?.[e.index]?.onCheckedChange?.(e.checked)}
      hasChildren={props.children !== undefined}
    >
      {props.children}
    </native.UsageMeterBreakdown>
  );
}

// The TSX library's CoverPage and FieldDialog over agentui's (gallery/cover-page-face.tsx).
export function CoverPage(props: Parameters<typeof CoverPageFace>[0]) {
  return CoverPageFace(props);
}
export function FieldDialog(props: Parameters<typeof FieldDialogFace>[0]) {
  return FieldDialogFace(props);
}

// ViewerError: agentui's optional retry callback is `hasRetry` for Rust.
export function ViewerError(
  props: Omit<Native<typeof native.ViewerError>, "hasRetry" | "onRetry"> & {
    onRetry?: () => void;
  },
) {
  const [, rest] = split(props, ["onRetry"]);
  return <native.ViewerError {...rest} hasRetry={props.onRetry !== undefined} onRetry={() => props.onRetry?.()} />;
}

// ViewerFrame: agentui's callbacks given or not (`onBack && <ViewerBack/>`) are flags Rust can
// see; a segment's `onSelect` is the frame's `onSelectSegment(index)`; `download` as a function
// is the `onDownload` event (a string is the link's URL). `details` (from the frozen TSX frame)
// appends to `facts` and hides the status bar unless `statusBar` is given explicitly.
type ViewerFrameFace = Omit<
  Native<typeof native.ViewerFrame>,
  | "hasBack"
  | "hasForward"
  | "hasAddToChat"
  | "hasPrevious"
  | "hasNext"
  | "hasDownload"
  | "path"
  | "download"
  | "onDownload"
  | "onSelectSegment"
> & {
  path?: readonly { label: string; onSelect?: () => void }[];
  download?: string | (() => void);
  details?: readonly string[];
};
export function ViewerFrame(props: ViewerFrameFace) {
  const [, rest] = split(props, ["path", "download", "details", "facts", "statusBar"]);
  return (
    <native.ViewerFrame
      {...rest}
      facts={[...(props.facts ?? []), ...(props.details ?? [])]}
      statusBar={props.statusBar ?? (props.details !== undefined ? false : undefined)}
      path={(props.path ?? []).map((s) => ({ label: s.label, selectable: s.onSelect !== undefined }))}
      onSelectSegment={(e) => props.path?.[e.value]?.onSelect?.()}
      download={typeof props.download === "string" ? props.download : undefined}
      hasDownload={typeof props.download === "function"}
      onDownload={() => (typeof props.download === "function" ? props.download() : undefined)}
      hasBack={props.onBack !== undefined}
      hasForward={props.onForward !== undefined}
      hasAddToChat={props.onAddToChat !== undefined}
      hasPrevious={props.onPrevious !== undefined}
      hasNext={props.onNext !== undefined}
    />
  );
}

// ViewerOverlay: the TSX library's props (`items` named, `selected`, `onSelect`, `composer`,
// `onOpenInPanel(id)` closing it) over agentui's (`label`, `value`, `onValueChange`, `dock`,
// `onOpenInPanel`); its name is the shown item's, as the TSX library's.
export function ViewerOverlay(props: {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  items: readonly { id: string; name: string; thumbnail?: string; loading?: boolean }[];
  selected: string;
  onSelect: (id: string) => void;
  children?: JSX.Element;
  composer?: JSX.Element;
  onOpenInPanel?: (id: string) => void;
  onClose?: () => void;
  labels?: Partial<Native<typeof native.ViewerOverlay>["labels"]>;
  bottomInset?: number;
  systemRow?: { height: number; top?: number; start?: number; end?: number };
}) {
  return (
    <native.ViewerOverlay
      open={props.open}
      onOpenChange={(e) => {
        props.onOpenChange(e.open);
        if (!e.open) props.onClose?.();
      }}
      label={props.items.find((item) => item.id === props.selected)?.name ?? "Preview"}
      items={props.items.map((item) => ({
        id: item.id,
        label: item.name,
        thumbnail: item.thumbnail,
        loading: item.loading,
      }))}
      value={props.selected}
      onValueChange={(e) => props.onSelect(e.id)}
      hasOpenInPanel={props.onOpenInPanel !== undefined}
      onOpenInPanel={() => {
        props.onOpenInPanel?.(props.selected);
        props.onOpenChange(false);
      }}
      dock={props.composer}
      systemRow={props.systemRow}
      bottomInset={props.bottomInset}
      labels={props.labels as Native<typeof native.ViewerOverlay>["labels"]}
    >
      {props.children}
    </native.ViewerOverlay>
  );
}

// TerminalViewer: agentui's callbacks given or not (`onNew && <ViewerTool/>`) are flags Rust can
// see; a session's callbacks take the session the event carries.
type TerminalSessionFace = Omit<Native<typeof native.TerminalViewer>["sessions"][number], "status"> & {
  status?: JSX.Element | string | number;
};
export function TerminalViewer(
  props: Omit<
    Native<typeof native.TerminalViewer>,
    | "sessions"
    | "renderStatus"
    | "hasBack"
    | "hasForward"
    | "hasNew"
    | "hasStop"
    | "hasClear"
    | "hasSendToChat"
    | "onStop"
    | "onClear"
    | "onSendToChat"
    | "onActiveChange"
    | "ref"
  > & {
    sessions: readonly TerminalSessionFace[];
    onStop?: (session: TerminalSessionFace) => void;
    onClear?: (session: TerminalSessionFace) => void;
    onSendToChat?: (session: TerminalSessionFace) => void;
    onActiveChange?: (id: string) => void;
    terminalRef?: (ref: any) => void;
  },
) {
  const [, rest] = split(props, ["sessions", "onStop", "onClear", "onSendToChat", "onActiveChange", "terminalRef"]);
  const session = (id: string) => props.sessions.find((item) => item.id === id);
  return (
    <native.TerminalViewer
      {...rest}
      sessions={props.sessions.map((item) => ({ ...item, status: !item.status ? undefined : typeof item.status === "object" ? true : item.status })) as never}
      renderStatus={(id) => <>{session(id)?.status}</>}
      ref={props.terminalRef ? (r) => props.terminalRef?.(r) : undefined}
      hasBack={props.onBack !== undefined}
      hasForward={props.onForward !== undefined}
      hasNew={props.onNew !== undefined}
      hasStop={props.onStop !== undefined}
      hasClear={props.onClear !== undefined}
      hasSendToChat={props.onSendToChat !== undefined}
      onStop={(e) => props.onStop?.(session(e.value.id) ?? e.value)}
      onClear={(e) => props.onClear?.(session(e.value.id) ?? e.value)}
      onSendToChat={(e) => props.onSendToChat?.(session(e.value.id) ?? e.value)}
      onActiveChange={(e) => props.onActiveChange?.(e.value)}
    />
  );
}

// VirtualList: agentui's `items`, `getKey` and `renderItem` over the Rust list's keys and
// renderer (a row is the item's key and index); `actionsRef` is the Rust list's methods.
export type VirtualListActions = {
  scrollToKey: (key: string, options?: { align?: "start" | "center" | "end" | "auto" }) => boolean;
  scrollToIndex: (index: number) => void;
  scrollToOffset: (offset: number) => void;
};
export function VirtualList<T>(
  props: Omit<Native<typeof native.VirtualList>, "keys" | "renderItem" | "onEndReached" | "ref"> & {
    items: readonly T[];
    getKey: (item: T) => string;
    renderItem: (item: () => T, index: () => number) => JSX.Element;
    actionsRef?: (actions: VirtualListActions) => void;
    onEndReached?: () => void;
  },
) {
  const [, rest] = split(props, ["items", "getKey", "renderItem", "actionsRef", "onEndReached"]);
  let list: native.VirtualListRef | undefined;
  const byKey = computed(() => new Map(props.items.map((item) => [props.getKey(item), item])));
  props.actionsRef?.({
    // agentui answers at once; a Rust method's answer is a Promise (nsh-macros 0.8.1), so the
    // answer is the items', the scroll Rust's.
    scrollToKey: (key, options) => {
      if (!props.items.some((item) => props.getKey(item) === key)) return false;
      void list?.scrollToKey(key, options?.align);
      return true;
    },
    scrollToIndex: (index) => list?.scrollToIndex(index),
    scrollToOffset: (offset) => list?.scrollToOffset(offset),
  });
  return (
    <native.VirtualList
      {...rest}
      ref={(r) => {
        list = r;
      }}
      keys={props.items.map((item) => props.getKey(item))}
      onEndReached={() => props.onEndReached?.()}
      renderItem={(row) => {
        // The row's item by its key; the one it was made with while the list drops it.
        const made = byKey().get(row.key) as T;
        return props.renderItem(
          () => byKey().get(row.key) ?? made,
          () => row.index,
        );
      }}
    />
  );
}

// MessageScroller: the TSX library's `each`, `keyExtractor` and row function over the Rust
// scroller's keys and renderer (a row is its message's key); its handle is the ref's methods,
// `scrollToMessage`'s answer found in the keys, `measureScrollPosition` answered by `onMeasured`.
// Parts, jump buttons and near watchers reach it by its `instance`.
let scrollerInstances = 0;
const scrollerIds = new WeakMap<object, number>();
const ScrollerInstance = context<number | undefined>(undefined);
export function MessageScroller<T>(props: TsxMessageScrollerProps<T>) {
  const instance = ++scrollerInstances;
  let scroller: native.MessageScrollerRef | undefined;
  const pending: ((position: TsxMessageScrollerPosition | null) => void)[] = [];
  const keys = computed(() => props.each.map((item, i) => props.keyExtractor(item, i)));
  const byKey = computed(() => new Map(props.each.map((item, i) => [keys()[i], item])));
  const handle: TsxMessageScrollerHandle = {
    focus: () => scroller?.focus(),
    scrollToEnd: () => scroller?.scrollToEnd(),
    scrollToStart: () => scroller?.scrollToStart(),
    scrollToMessage(id, options) {
      if (!scroller || !keys().includes(id)) return false;
      scroller.scrollToMessage(id, options);
      return true;
    },
    // Parts register themselves with the Rust scroller (MessageScrollerPart, by `instance`).
    registerPart: () => () => {},
    measureScrollPosition: () =>
      new Promise((resolve) => {
        if (!scroller) return resolve(null);
        pending.push(resolve);
        scroller.measureScrollPosition();
      }),
    restore: (at) => handle.scrollToMessage(at.id, { offset: at.offset }),
  };
  scrollerIds.set(handle, instance);
  const initial = props.initialPosition;
  const slotOf = (v: JSX.Element | (() => JSX.Element) | undefined) => (typeof v === "function" ? v() : v);
  return (
    <native.MessageScroller
      ref={(r) => {
        scroller = r;
        props.ref?.(handle);
      }}
      instance={instance}
      keys={keys()}
      estimatedItemSize={props.estimatedItemSize}
      initialEdge={initial === "start" ? "start" : "end"}
      initialPosition={typeof initial === "object" ? initial : undefined}
      autoScroll={props.autoScroll}
      scrollAnchor={props.scrollAnchor}
      label={props.label}
      loadingEarlier={props.loadingEarlier}
      reportsPosition={props.onPositionChange !== undefined}
      header={props.header !== undefined ? slotOf(props.header) : undefined}
      footer={props.footer !== undefined ? slotOf(props.footer) : undefined}
      empty={props.empty !== undefined ? slotOf(props.empty) : undefined}
      onLoadMoreAtStart={() => props.onLoadMoreAtStart?.()}
      onPositionChange={(e) => props.onPositionChange?.({ ...e.state, position: e.state.position ?? null })}
      onMeasured={(e) => pending.shift()?.(e.position ?? null)}
      class={`flex-1 min-h-0 ${props.class ?? ""}`}
      testID={props.testID}
      renderItem={(row) => {
        // The row's item by its key; the one it was made with while the list drops it.
        const made = byKey().get(row.key) as T;
        return (
          <ScrollerInstance.Provider value={instance}>
            {props.children(
              () => (byKey().get(row.key) ?? made) as T,
              () => keys().indexOf(row.key),
              handle,
            )}
          </ScrollerInstance.Provider>
        );
      }}
    />
  );
}

export function MessageScrollerButton(props: Parameters<typeof TsxMessageScrollerButton>[0] & { testID?: string }) {
  const instance = () => (props.scroller ? scrollerIds.get(props.scroller) : undefined);
  return (
    <native.MessageScrollerButton
      scroller={instance()}
      state={
        props.state
          ? {
              ...props.state,
              position: props.state.position ?? undefined,
            }
          : undefined
      }
      direction={props.direction}
      summary={props.summary}
      labels={props.labels}
      class={props.class}
      testID={props.testID}
      onPress={() => {
        if (instance() !== undefined) return;
        if (props.direction === "start") props.scroller?.scrollToStart();
        else props.scroller?.scrollToEnd();
        props.scroller?.focus();
      }}
    />
  );
}

export function MessageScrollerPart(props: Parameters<typeof TsxMessageScrollerPart>[0]) {
  const instance = scrollerIds.get(props.scroller);
  return (
    <native.MessageScrollerPart
      scroller={instance}
      messageId={props.messageId}
      part={props.part}
      class={props.class}
      testID={props.testID}
    >
      {props.children}
    </native.MessageScrollerPart>
  );
}

export function MessageScrollerNear(props: Parameters<typeof TsxMessageScrollerNear>[0]) {
  const instance = ScrollerInstance();
  // Leaving the tree is leaving too: the Rust watcher's own goodbye does not reach JS then.
  const near = new Set<string | undefined>();
  cleanup(() => {
    for (const id of near) props.onNearChange(false, id);
  });
  return (
    <native.MessageScrollerNear
      scroller={instance}
      id={props.id}
      margin={props.margin}
      onNearChange={(e) => {
        const id = e.id ?? undefined;
        if (e.near) near.add(id);
        else near.delete(id);
        props.onNearChange(e.near, id);
      }}
      class={props.class}
      testID={props.testID}
    >
      {props.children}
    </native.MessageScrollerNear>
  );
}

type RunLabels = { longRunMore?: (remaining: number) => string; longRunCopy?: string };
export function LongRun(props: Omit<Native<typeof native.LongRun>, "labels" | "formatLabels"> & { labels?: RunLabels }) {
  const [, rest] = split(props, ["labels"]);
  const functions = computed(() => formatLabels(props.labels));
  return <native.LongRun {...rest} labels={{ longRunCopy: props.labels?.longRunCopy }} formatLabels={functions()} />;
}
export function LongText(props: Omit<Native<typeof native.LongText>, "labels" | "formatLabels"> & { labels?: RunLabels }) {
  const [, rest] = split(props, ["labels"]);
  const functions = computed(() => formatLabels(props.labels));
  return <native.LongText {...rest} labels={{ longRunCopy: props.labels?.longRunCopy }} formatLabels={functions()} />;
}

const UsageAbout = context<() => UsageLabels["about"]>(() => undefined);
type UsageLabels = Partial<Omit<NonNullable<Native<typeof native.UsageSummary>["labels"]>, "about">> & {
  about?: (label: string) => string;
};
const usageLabels = (labels: UsageLabels | undefined) => {
  if (!labels) return undefined;
  const { about: _about, ...rest } = labels;
  return rest;
};
export function UsageSummary(props: Omit<Native<typeof native.UsageSummary>, "labels"> & { labels?: UsageLabels }) {
  const [, rest] = split(props, ["labels", "children"]);
  return (
    <UsageAbout.Provider value={() => props.labels?.about}>
      <native.UsageSummary {...rest} labels={usageLabels(props.labels)}>{props.children}</native.UsageSummary>
    </UsageAbout.Provider>
  );
}
export function UsageSummaryRows(
  props: Omit<Native<typeof native.UsageSummaryRows>, "labels" | "aboutLabels"> & { labels?: UsageLabels },
) {
  const [, rest] = split(props, ["labels"]);
  const inherited = UsageAbout();
  const names = () => {
    const about = props.labels?.about ?? inherited();
    return about && props.rows?.map((row) => about(row.label ?? ""));
  };
  return <native.UsageSummaryRows {...rest} labels={usageLabels(props.labels)} aboutLabels={names()} />;
}

// AgentLaunch: the TSX library's `editor` is the Rust proposal's children, and its callbacks take
// the value.
export function AgentLaunch(
  props: Omit<Native<typeof native.AgentLaunch>, "children" | "onIncludedChange" | "onEditingChange"> & {
    editor?: JSX.Element;
    onIncludedChange?: (value: boolean) => void;
    onEditingChange?: (value: boolean) => void;
  },
) {
  const [, rest] = split(props, ["editor", "onIncludedChange", "onEditingChange"]);
  return (
    <native.AgentLaunch
      {...rest}
      onIncludedChange={(e) => props.onIncludedChange?.(e.included)}
      onEditingChange={(e) => props.onEditingChange?.(e.editing)}
    >
      {props.editor}
    </native.AgentLaunch>
  );
}

// AgentTurn: the TSX library's parts as the Rust turn's records. A field agentui takes as an
// element is its text when it is a string, else a slot the Rust turn asks `renderSlot` for by part
// and field; an attempt's parts follow it, naming it. Function labels and `outputTone` (no TSX
// form) keep the TSX turn; an event given elements (icon, source, title, time, meta, details) and
// an attempt within an attempt cross to Rust; media sizes its cards by the TSX library's media
// context, which the face provides from the Rust turn's column width and reports back. `kinds`
// crosses as its words for each count of calls.
type TsxTurnPart = TsxAgentTurnPart;
const TurnDetails = context(false);
const turnSlotFields = [
  "title",
  "icon",
  "source",
  "time",
  "outcome",
  "progress",
  "details",
  "media",
  "content",
  "meta",
  "reason",
];
const turnToolKinds = ["read", "search", "list", "edit", "write", "command"] as const;
const turnStepStates = ["done", "running", "waiting", "stopped"] as const;

function buildTurnLabelOverrides(
  labels: Partial<TsxAgentTurnLabels> | undefined,
  parts: readonly TsxTurnPart[],
  opts: {
    duration?: string;
    startedAt?: number;
    connection?: TsxAgentTurnProps["connection"];
  } = {},
): Record<string, unknown> | undefined {
  if (!labels) return undefined;
  const hasFn =
    Object.values(labels).some((v) => typeof v === "function") ||
    (labels.steerClamp !== undefined &&
      Object.values(labels.steerClamp).some((v) => typeof v === "function"));
  if (!hasFn) return undefined;

  const ov: Record<string, unknown> = {};
  const flat: TsxTurnPart[] = [];
  const collect = (list: readonly TsxTurnPart[]) => {
    for (const p of list) {
      flat.push(p);
      if (p.type === "superseded") collect(p.parts);
    }
  };
  collect(parts);

  if (labels.reconnecting && opts.connection && opts.connection !== "offline") {
    ov.reconnecting = labels.reconnecting(opts.connection.attempt, opts.connection.attempts);
  }
  const durations = new Set<string | undefined>([undefined, opts.duration]);
  const thoughtDurations = new Set<string | undefined>([undefined]);
  const exitCodes = new Set<number>();
  const changePairs = new Set<string>();
  const earlierCounts = new Set<number>();
  const diffCounts = new Set<number>();
  const steerWordCounts = new Set<number>();
  const editByPath = new Map<string, { added: number; removed: number }>();

  for (const p of flat) {
    if (p.type === "steer") {
      if (p.before !== undefined) durations.add(p.before);
      if (p.duration !== undefined) durations.add(p.duration);
      if (typeof p.content === "string") steerWordCounts.add(wordsIn(p.content));
    } else if (p.type === "reasoning") {
      if (p.duration !== undefined) thoughtDurations.add(p.duration);
    } else if (p.type === "tool") {
      if (p.exitCode !== undefined) exitCodes.add(p.exitCode);
      if (p.added !== undefined) {
        const a = p.added;
        const r = p.removed ?? 0;
        changePairs.add(`${a}:${r}`);
        if (p.path) {
          const prev = editByPath.get(p.path) ?? { added: 0, removed: 0 };
          prev.added += a;
          prev.removed += r;
          editByPath.set(p.path, prev);
          changePairs.add(`${prev.added}:${prev.removed}`);
        }
      }
      if (p.output !== undefined) {
        const stripped = p.output.endsWith("\n") ? p.output.slice(0, -1) : p.output;
        const n = stripped.split("\n").length;
        if (n > 4) earlierCounts.add(n - 4);
      }
      if (typeof p.diff === "string") {
        const files = tsxDiffFiles(p.diff);
        const total = files.reduce((s, f) => s + f.hunks.reduce((hs, h) => hs + h.lines.length, 0), 0);
        if (total > 0) diffCounts.add(total);
      } else if (p.diff) {
        const total = p.diff.reduce((s, f) => s + f.hunks.reduce((hs, h) => hs + h.lines.length, 0), 0);
        if (total > 0) diffCounts.add(total);
      }
    }
  }

  const maxN = Math.max(flat.length + 4, 24);
  const rangePairs = (fn: ((n: number) => string) | undefined, max = maxN) =>
    fn ? Array.from({ length: max + 1 }, (_, n) => ({ key: String(n), value: fn(n) })) : undefined;

  if (labels.worked)
    ov.worked = [...durations].map((d) => ({ key: d ?? "", value: labels.worked!(d) }));
  if (labels.failed)
    ov.failed = [...durations].map((d) => ({ key: d ?? "", value: labels.failed!(d) }));
  if (labels.stopped)
    ov.stopped = [...durations].map((d) => ({ key: d ?? "", value: labels.stopped!(d) }));
  if (labels.thought)
    ov.thought = [...thoughtDurations].map((d) => ({ key: d ?? "", value: labels.thought!(d) }));
  if (labels.elapsed) {
    const secs = new Set<number>();
    for (let i = 0; i <= 180; i++) secs.add(i);
    if (opts.startedAt !== undefined) {
      const cur = Math.max(0, Math.floor((Date.now() - opts.startedAt) / 1000));
      for (let i = Math.max(0, cur - 5); i <= cur + 120; i++) secs.add(i);
    }
    ov.elapsed = [...secs].map((s) => ({ key: String(s), value: labels.elapsed!(s) }));
  }
  if (labels.verb) {
    const pairs: { key: string; value: string }[] = [];
    for (const k of turnToolKinds)
      for (const s of turnStepStates) pairs.push({ key: `${k}:${s}`, value: labels.verb(k, s) });
    ov.verb = pairs;
  }
  if (labels.files) ov.files = rangePairs(labels.files);
  if (labels.otherActions) ov.otherActions = rangePairs(labels.otherActions);
  if (labels.steps) ov.steps = rangePairs(labels.steps);
  if (labels.failures) ov.failures = rangePairs(labels.failures);
  if (labels.edits) ov.edits = rangePairs(labels.edits);
  if (labels.exit) ov.exit = [...exitCodes].map((c) => ({ key: String(c), value: labels.exit!(c) }));
  if (labels.changes) {
    ov.changes = [...changePairs].map((k) => {
      const [a, r] = k.split(":").map(Number);
      return { key: k, value: labels.changes!(a!, r!) };
    });
  }
  if (labels.earlierLines)
    ov.earlierLines = [...earlierCounts].map((n) => ({ key: String(n), value: labels.earlierLines!(n) }));
  if (labels.allLines)
    ov.allLines = [...diffCounts].map((n) => ({ key: String(n), value: labels.allLines!(n) }));
  if (labels.steerClamp?.lines) ov.steerLines = rangePairs(labels.steerClamp.lines, 200);
  if (labels.steerClamp?.words)
    ov.steerWords = [...steerWordCounts].map((w) => ({ key: String(w), value: labels.steerClamp!.words!(w) }));
  return ov;
}

function turnRecords(
  parts: readonly TsxTurnPart[],
  eventLabels: Record<string, unknown> | undefined,
  outputTone?: TsxAgentTurnProps["outputTone"],
  attempt?: string,
): Native<typeof native.AgentTurn>["parts"] {
  const out: NonNullable<Native<typeof native.AgentTurn>["parts"]> = [];
  for (const part of parts) {
    const p = part as Record<string, unknown>;
    const record: Record<string, unknown> = { id: part.id, type: part.type, attempt };
    const slots: string[] = [];
    const take = (field: string, as = field) => {
      const value = p[field];
      if (value === undefined || value === null || value === false) return;
      if (typeof value === "string" || typeof value === "number") record[as] = String(value);
      else slots.push(field);
    };
    switch (part.type) {
      case "tool": {
        for (const key of ["status", "kind", "command", "description", "path", "pattern", "added", "removed"])
          if (p[key] !== undefined) record[key] = p[key];
        for (const key of ["output", "outputTruncated", "outputLoading", "exitCode", "duration", "mediaLayout"])
          if (p[key] !== undefined) record[key] = p[key];
        if (outputTone !== undefined && part.output !== undefined) {
          record.outputTones = part.output.split("\n").map((line) => outputTone(line, part));
        }
        if (typeof part.diff === "string") record.diff = part.diff;
        else if (part.diff) record.diffFiles = part.diff;
        take("title");
        take("outcome");
        take("progress");
        for (const field of ["icon", "details", "media"]) if (p[field] !== undefined) slots.push(field);
        break;
      }
      case "reasoning":
        record.text = part.text;
        record.status = part.status;
        record.duration = part.duration;
        break;
      case "decision":
        take("title");
        take("meta");
        for (const field of ["icon", "details"]) if (p[field] !== undefined) slots.push(field);
        break;
      case "content":
        take("content", "text");
        break;
      case "steer":
        take("content", "text");
        record.startedAt = part.startedAt;
        record.duration = part.duration;
        record.before = part.before;
        break;
      case "superseded":
        take("reason");
        record.steps = part.steps;
        break;
      case "event":
        for (const key of ["kind", "status"])
          if (p[key] !== undefined) record[key] = p[key];
        take("source");
        take("title");
        take("time");
        take("meta");
        if (part.icon !== undefined) slots.push("icon");
        if (typeof part.details === "string") record.text = part.details;
        if (part.details !== undefined) slots.push("details");
        record.eventLabels = { ...eventLabels, ...part.labels };
        break;
    }
    record.slots = slots.filter((s) => turnSlotFields.includes(s));
    out.push(record as never);
    if (part.type === "superseded") out.push(...(turnRecords(part.parts, eventLabels, outputTone, part.id) ?? []));
  }
  return out;
}
function turnParts(parts: readonly TsxTurnPart[], into = new Map<string, TsxTurnPart>()) {
  for (const part of parts) {
    into.set(part.id, part);
    if (part.type === "superseded") turnParts(part.parts, into);
  }
  return into;
}
function plainTurnLabels(labels: Partial<TsxAgentTurnLabels> | undefined): Record<string, unknown> {
  const out: Record<string, unknown> = {};
  if (!labels) return out;
  for (const [k, v] of Object.entries(labels)) {
    if (k === "steerClamp" || k === "event" || typeof v === "function") continue;
    if (v !== undefined) out[k] = v;
  }
  if (labels.steerClamp?.more !== undefined) out.steerMore = labels.steerClamp.more;
  if (labels.steerClamp?.less !== undefined) out.steerLess = labels.steerClamp.less;
  if (labels.steerClamp?.collapse !== undefined) out.steerCollapse = labels.steerClamp.collapse;
  return out;
}
export function AgentTurn(props: TsxAgentTurnProps) {
  const nested = TurnDetails();
  let turn: native.AgentTurnRef | undefined;
  const column = signal(0);
  const byId = computed(() => turnParts(props.parts));
  const kinds = computed(() => {
    if (!props.kinds) return [];
    const counts = new Map<string, number>();
    for (const part of byId().values())
      if (part.type === "tool" && part.kind) counts.set(part.kind, (counts.get(part.kind) ?? 0) + 1);
    return Object.entries(props.kinds).map(([kind, words]) => ({
      kind,
      words: Array.from({ length: Math.max(1, counts.get(kind) ?? 0) }, (_, i) => words(i + 1)),
    }));
  });
  const labels = () => plainTurnLabels(props.labels) as never;
  const labelOverrides = () =>
    buildTurnLabelOverrides(props.labels, props.parts, {
      duration: props.duration,
      startedAt: props.startedAt,
      connection: props.connection,
    }) as never;
  const connection = () =>
    props.connection === undefined
      ? undefined
      : props.connection === "offline"
        ? { offline: true }
        : { attempt: props.connection.attempt, attempts: props.connection.attempts };
  return (
    <native.AgentTurn
      ref={(r) => {
        turn = r;
        props.ref?.({
          setFold: (key, open) => turn?.setFold(key, open),
          revealPart: (id) => {
            if (!byId().has(id)) return false;
            turn?.revealPart(id);
            return true;
          },
        });
      }}
      id={props.id}
      status={props.status}
      parts={turnRecords(
        props.parts,
        props.labels?.event as Record<string, unknown> | undefined,
        props.outputTone,
      )}
      duration={props.duration}
      startedAt={props.startedAt}
      metrics={typeof props.metrics === "string" ? props.metrics : undefined}
      metricsSlot={props.metrics !== undefined && typeof props.metrics !== "string"}
      steps={props.steps}
      connection={connection()}
      kinds={kinds()}
      labels={labels()}
      labelOverrides={labelOverrides()}
      defaultFolds={Object.entries(props.defaultFolds ?? {}).map(([key, open]) => ({ key, open }))}
      expandable={props.onExpand !== undefined}
      hostFolds={props.onBeforeFold !== undefined}
      nestedDetails={nested}
      onFoldsChange={(e) => props.onFoldsChange?.(Object.fromEntries(e.folds.map((f) => [f.key, f.open ?? false])))}
      onFold={async (e) => {
        await props.onBeforeFold?.();
        turn?.applyFold(e.fold.key, e.fold.open ?? false, e.fold.auto ?? false);
        queueMicrotask(() => props.onAfterFold?.());
      }}
      onAfterFold={() => queueMicrotask(() => props.onAfterFold?.())}
      onLoadSteps={() => props.onLoadSteps?.()}
      onAttemptLoadSteps={(e) => {
        const part = byId().get(e.id);
        if (part?.type === "superseded") part.onLoadSteps?.();
      }}
      onExpand={(e) => {
        const part = byId().get(e.id);
        if (part?.type === "tool") props.onExpand?.(part);
      }}
      onRevealPart={(e) => props.onRevealPart?.(e.id)}
      onMediaColumn={(e) => column.set(e.width)}
      class={props.class}
      testID={props.testID ?? props.id}
      renderSlot={(slot) => {
        if (slot.part === props.id && slot.field === "metrics") return <>{props.metrics}</>;
        const made = byId().get(slot.part) as Record<string, unknown> | undefined;
        const value = () =>
          ((byId().get(slot.part) as Record<string, unknown> | undefined) ?? made)?.[slot.field] as JSX.Element;
        if (slot.field === "details") return <TurnDetails.Provider value={true}>{value()}</TurnDetails.Provider>;
        if (slot.field === "media")
          return (
            <TurnMediaContext.Provider
              value={{ columnWidth: column, reportWidth: (width) => turn?.reportMediaWidth(slot.part, width) }}
            >
              {value()}
            </TurnMediaContext.Provider>
          );
        return <>{value()}</>;
      }}
    />
  );
}

export function AgentTurnStep(props: Parameters<typeof TsxAgentTurnStep>[0]) {
  const column = signal(0);
  const record = () =>
    turnRecords([props.part], props.labels?.event as Record<string, unknown> | undefined)![0]!;
  return (
    <native.AgentTurnStep
      part={record() as never}
      labels={props.labels ? (plainTurnLabels(props.labels) as never) : undefined}
      labelOverrides={buildTurnLabelOverrides(props.labels, [props.part]) as never}
      onMediaColumn={(e) => column.set(e.width)}
      renderSlot={(slot) => {
        const value = () => (props.part as unknown as Record<string, unknown>)[slot.field] as JSX.Element;
        if (slot.field === "details") return <TurnDetails.Provider value={true}>{value()}</TurnDetails.Provider>;
        if (slot.field === "media")
          return (
            <TurnMediaContext.Provider value={{ columnWidth: column, reportWidth: () => {} }}>
              {value()}
            </TurnMediaContext.Provider>
          );
        return <>{value()}</>;
      }}
    />
  );
}

export function AgentTurnTarget(
  props: Parameters<typeof TsxAgentTurnTarget>[0] & { code?: boolean; file?: boolean; href?: string; onPress?: () => void },
) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.AgentTurnTarget
      code={props.code}
      file={props.file}
      href={props.href}
      text={plain() ? String(props.children) : undefined}
      class={props.class}
      onPress={() => props.onPress?.()}
    >
      {plain() ? undefined : props.children}
    </native.AgentTurnTarget>
  );
}

export function AgentTurnResult(props: Parameters<typeof TsxAgentTurnResult>[0] & { testID?: string }) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  const text = () => (plain() ? String(props.children) : undefined);
  const labelPlain = () => typeof props.label === "string" || typeof props.label === "number";
  const total = signal(0);
  return (
    <native.AgentTurnResult
      testID={props.testID}
      class={props.class}
      label={labelPlain() ? String(props.label) : undefined}
      labelSlot={props.label !== undefined && !labelPlain() ? props.label : undefined}
      lines={typeof props.lines === "number" ? props.lines : undefined}
      unclamped={props.lines === false}
      clampLabels={{
        more: props.clampLabels?.more,
        less: props.clampLabels?.less,
        collapse: props.clampLabels?.collapse,
      }}
      clampLinesLabel={props.clampLabels?.lines ? props.clampLabels.lines(total()) : undefined}
      clampWordsLabel={
        props.clampLabels?.words && text() !== undefined ? props.clampLabels.words(wordsIn(text()!)) : undefined
      }
      onMeasure={(e) => total.set(e.lines)}
      text={text()}
    >
      {plain() ? undefined : props.children}
    </native.AgentTurnResult>
  );
}

// PlanCard: the TSX library's nested labels flat; `onAccept` and `onRevise` given are flags; a
// text meta is text. The plan is the Rust Markdown, its headings announced three levels down, as
// agentui's `headingOffset={3}`; a plan with a table keeps the TSX Markdown (as the Markdown face).
export function PlanCard(props: TsxPlanCardProps) {
  const total = signal(0);
  const labels = () => {
    const l = props.labels ?? {};
    return {
      title: l.title,
      accept: l.accept,
      revise: l.revise,
      accepted: l.status?.accepted,
      revising: l.status?.revising,
      rejected: l.status?.rejected,
      copy: { copy: l.copy?.copy ?? "Copy plan", copied: l.copy?.copied, failed: l.copy?.failed },
      more: l.clamp?.more,
      less: l.clamp?.less,
      collapse: l.clamp?.collapse,
    };
  };
  return (
    <native.PlanCard
      title={props.title}
      status={props.status}
      actions={props.actions}
      hasAccept={props.onAccept !== undefined}
      hasRevise={props.onRevise !== undefined}
      onAccept={() => props.onAccept?.()}
      onRevise={() => props.onRevise?.()}
      meta={typeof props.meta === "string" ? props.meta : undefined}
      metaSlot={typeof props.meta === "string" ? undefined : props.meta}
      lines={props.lines}
      linesLabel={props.labels?.clamp?.lines?.(total())}
      wordsLabel={props.labels?.clamp?.words?.(wordsIn(props.children))}
      onMeasure={(e) => total.set(e.lines)}
      icon={props.icon}
      open={props.open}
      defaultOpen={props.defaultOpen}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      labels={labels()}
      footerId={props.testID ? `${props.testID}:footer` : undefined}
      class={props.class}
      testID={props.testID}
    >
      {props.children}
    </native.PlanCard>
  );
}

type TsxClampProps = Parameters<typeof TsxClamp>[0];

// Clamp: string children are its `text` (agentui's words counted); function labels (lines,
// words) are evaluated in JS against measured lines / counted words; inverted surface ink from
// TSX InvertedTextContext is forwarded so Clamp never falls back to TSX.
export function Clamp(props: TsxClampProps & { title?: string }) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  const text = () => (plain() ? String(props.children) : undefined);
  const wordSource = () => props.text ?? text();
  const total = signal(0);
  const inverted = InvertedTextContext();
  return (
    <native.Clamp
      testID={props.testID}
      class={props.class}
      text={text()}
      plain={props.text}
      title={typeof props.title === "string" ? props.title : undefined}
      lines={props.lines}
      open={props.open}
      defaultOpen={props.defaultOpen}
      inverted={inverted}
      labels={{ more: props.labels?.more, less: props.labels?.less, collapse: props.labels?.collapse }}
      linesLabel={props.labels?.lines ? props.labels.lines(total()) : undefined}
      wordsLabel={
        props.labels?.words && wordSource() !== undefined ? props.labels.words(wordsIn(wordSource()!)) : undefined
      }
      actions={props.actions}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onClampedChange={(e) => props.onClampedChange?.(e.clamped)}
      onMeasure={(e) => total.set(e.lines)}
    >
      {plain() ? undefined : props.children}
    </native.Clamp>
  );
}

type TsxToolCallDataProps = Parameters<typeof TsxToolCallData>[0];

// ToolCallData: agentui's `value: unknown` is text, with `structured` when it was a JSON value
// (its text JSON.stringify's); element titles/notes pass as slots and clamp count functions
// bridge through `onFieldMeasure` + `fieldLabels`.
export function ToolCallData(props: TsxToolCallDataProps) {
  const measured = signal<Record<string, number>>({});
  const titleText = () =>
    typeof props.title === "string" || typeof props.title === "number" ? String(props.title) : undefined;
  const titleSlot = () =>
    props.title === undefined || typeof props.title === "string" || typeof props.title === "number"
      ? undefined
      : props.title;
  const noteText = () =>
    typeof props.note === "string" || typeof props.note === "number" ? String(props.note) : undefined;
  const noteSlot = () =>
    props.note === undefined || typeof props.note === "string" || typeof props.note === "number"
      ? undefined
      : props.note;
  const fieldLabels = () => {
    const linesFn = props.labels?.clamp?.lines;
    const wordsFn = props.labels?.clamp?.words;
    if (!linesFn && !wordsFn) return [];
    let obj: Record<string, unknown> | undefined;
    if (typeof props.value === "string") {
      try {
        const parsed = JSON.parse(props.value);
        if (parsed && typeof parsed === "object" && !Array.isArray(parsed)) obj = parsed as Record<string, unknown>;
      } catch {
        obj = undefined;
      }
    } else if (props.value && typeof props.value === "object" && !Array.isArray(props.value)) {
      obj = props.value as Record<string, unknown>;
    }
    if (!obj) return [];
    const m = measured();
    return Object.entries(obj)
      .filter(([, v]) => typeof v === "string")
      .map(([key, v]) => ({
        key,
        linesLabel: linesFn && m[key] !== undefined ? linesFn(m[key]!) : undefined,
        wordsLabel: wordsFn ? wordsFn(wordsIn(v as string)) : undefined,
      }));
  };
  return (
    <native.ToolCallData
      testID={props.testID}
      class={props.class}
      value={typeof props.value === "string" ? props.value : (JSON.stringify(props.value, null, 2) ?? "")}
      structured={typeof props.value !== "string"}
      title={titleText()}
      titleSlot={titleSlot()}
      note={noteText()}
      noteSlot={noteSlot()}
      language={props.language}
      actions={props.actions}
      raw={props.raw}
      defaultRaw={props.defaultRaw}
      onRawChange={(e) => props.onRawChange?.(e.raw)}
      onFieldMeasure={(e) => measured.set({ ...measured(), [e.key]: e.lines })}
      fieldLabels={fieldLabels()}
      labels={{
        raw: props.labels?.raw,
        copy: props.labels?.copy,
        copied: props.labels?.copied,
        failed: props.labels?.failed,
        empty: props.labels?.empty,
        clamp: {
          more: props.labels?.clamp?.more,
          less: props.labels?.clamp?.less,
          collapse: props.labels?.clamp?.collapse,
        },
      }}
    />
  );
}

type TsxUserMessageProps = Parameters<typeof TsxUserMessage>[0];

// UserMessage: `from` is data (label and summary); an element `from.icon` crosses as `fromIcon`.
export function UserMessage(props: TsxUserMessageProps) {
  return (
    <native.UserMessage
      testID={props.testID}
      class={props.class}
      labels={props.labels}
      headingLevel={props.headingLevel}
      from={props.from ? { label: props.from.label, summary: props.from.summary } : undefined}
      fromIcon={props.from?.icon}
      open={props.open}
      defaultOpen={props.defaultOpen}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    >
      {props.children}
    </native.UserMessage>
  );
}

type TsxUserMessageTextProps = Parameters<typeof TsxUserMessageText>[0];

// UserMessageText: string children are its `text` (its words counted); `onOpen` given is
// `openable`; function labels cannot cross, so the face says what they say (the lines once
// measured, the words of its text).
export function UserMessageText(props: TsxUserMessageTextProps) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  const text = () => (plain() ? String(props.children) : undefined);
  const total = signal(0);
  return (
    <native.UserMessageText
      testID={props.testID}
      class={props.class}
      text={text()}
      block={props.block}
      lines={props.lines}
      open={props.open}
      defaultOpen={props.defaultOpen}
      openable={props.onOpen !== undefined}
      onOpen={() => props.onOpen?.()}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onMeasure={(e) => total.set(e.lines)}
      actions={props.actions}
      labels={{
        more: props.labels?.more,
        less: props.labels?.less,
        collapse: props.labels?.collapse,
        title: props.labels?.title,
        open: props.labels?.open,
      }}
      linesLabel={props.labels?.lines ? props.labels.lines(total()) : undefined}
      wordsLabel={props.labels?.words && text() !== undefined ? props.labels.words(wordsIn(text()!)) : undefined}
    >
      {plain() ? undefined : props.children}
    </native.UserMessageText>
  );
}

type TsxMessageMentionProps = Parameters<typeof TsxMessageMention>[0];

// MessageMention: `onPress` given is `pressable`; element `detail` crosses as `detailSlot`.
export function MessageMention(props: TsxMessageMentionProps) {
  const plainDetail = () =>
    typeof props.detail === "string" || typeof props.detail === "number" ? String(props.detail) : undefined;
  const detailSlot = () =>
    props.detail === undefined || typeof props.detail === "string" || typeof props.detail === "number"
      ? undefined
      : props.detail;
  return (
    <native.MessageMention
      testID={props.testID}
      class={props.class}
      detail={plainDetail()}
      detailSlot={detailSlot()}
      label={props.label}
      pressable={props.onPress !== undefined}
      onPress={() => props.onPress?.()}
    >
      {props.children}
    </native.MessageMention>
  );
}

type TsxMessageLinkProps = Parameters<typeof TsxMessageLink>[0];

// MessageLink: string words pass as `text`, non-string words as children, and `icon` as a slot.
export function MessageLink(props: TsxMessageLinkProps) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.MessageLink
      testID={props.testID}
      class={props.class}
      href={props.href}
      title={props.title}
      openWith={props.openWith}
      disabled={props.disabled}
      accessibilityLabel={props.accessibilityLabel}
      text={plain() ? String(props.children) : undefined}
      icon={props.icon}
      onOpen={(e) => props.onOpen?.(e)}
      onPress={() => props.onPress?.()}
    >
      {plain() ? undefined : props.children}
    </native.MessageLink>
  );
}

type TsxSelectionActionsProps = Parameters<typeof TsxSelectionActions>[0];

// SelectionActions: the actions sit in the bar's toolbar (a nested component, where a slot cannot
// go), so they are its children and the region's content is `content`; its ref is the region's
// selection commands (selectAll, clearSelection, reveal).
export function SelectionActions(props: TsxSelectionActionsProps) {
  return (
    <native.SelectionActions
      ref={(r) => props.ref?.(r as unknown as ViewRef)}
      testID={props.testID}
      class={props.class}
      content={props.children}
      maxLength={props.maxLength}
      disabled={props.disabled}
      labels={props.labels}
    >
      {props.actions}
    </native.SelectionActions>
  );
}

// SelectionAction and SelectionQuote: their handlers get the selection itself.
const selection = (s: {
  text: string;
  start?: number | null;
  bounds?: { x: number; y: number; width: number; height: number } | null;
}): TsxSelection => ({
  text: s.text,
  start: s.start ?? undefined,
  bounds: s.bounds
    ? { origin: { x: s.bounds.x, y: s.bounds.y }, size: { width: s.bounds.width, height: s.bounds.height } }
    : undefined,
});

export function SelectionAction(
  props: Omit<Native<typeof native.SelectionAction>, "onAction"> & {
    onAction: (selection: TsxSelection) => void;
  },
) {
  return <native.SelectionAction {...props} onAction={(e) => props.onAction(selection(e.selection))} />;
}

export function SelectionQuote(
  props: Omit<Native<typeof native.SelectionQuote>, "onQuote"> & {
    onQuote: (selection: TsxSelection) => void;
  },
) {
  return <native.SelectionQuote {...props} onQuote={(e) => props.onQuote(selection(e.selection))} />;
}

// AgentTurnInfo: the TSX library's `facts` are the Rust info's children (agentui's: one fact a
// child), so the details, a slot, are placed in its own popover.
export function AgentTurnInfo(
  props: Omit<Native<typeof native.AgentTurnInfo>, "children"> & { facts: JSX.Element[]; class?: string },
) {
  const [, rest] = split(props, ["facts"]);
  return <native.AgentTurnInfo {...rest}>{props.facts}</native.AgentTurnInfo>;
}

// AgentTurnChanges, its provider and trigger: agentui's `string | DiffFile[]` is `diff` and `files`
// (as DiffBlock's), a handler given is a flag, and function labels, which cannot cross, are said
// here: the counts from the files (the provider's, through a context of the face's), the fold's
// `lines` as a table of words by count.
type ChangesFiles = readonly TsxDiffFile[];
const ChangesFilesContext = context<(() => ChangesFiles) | undefined>(undefined);
type ChangesLabels = {
  status?: (status: TsxDiffFile["status"]) => string;
  moved?: (from: string, to: string) => string;
  filesChanged?: (files: number) => string;
  changes?: (added: number, removed: number) => string;
  lines?: (lines: number) => string;
  [key: string]: unknown;
};
const textLabels = (labels: ChangesLabels | undefined) =>
  labels ? Object.fromEntries(Object.entries(labels).filter(([, v]) => typeof v !== "function")) : undefined;
const saidCounts = (labels: ChangesLabels | undefined, files: ChangesFiles) => ({
  filesChanged: labels?.filesChanged?.(files.length),
  changes: labels?.changes?.(
    files.reduce((n, f) => n + f.added, 0),
    files.reduce((n, f) => n + f.removed, 0),
  ),
});

export function AgentTurnChangesProvider(
  props: Omit<Native<typeof native.AgentTurnChangesProvider>, "diff" | "files" | "onOpenChange"> & {
    diff: string | ChangesFiles;
    onOpenChange?: (open: boolean) => void;
  },
) {
  const [, rest] = split(props, ["diff", "children", "onOpenChange"]);
  const files = computed(() => tsxDiffFiles(props.diff));
  return (
    <ChangesFilesContext.Provider value={files}>
      <native.AgentTurnChangesProvider
        {...rest}
        diff={typeof props.diff === "string" ? props.diff : undefined}
        files={typeof props.diff === "string" ? undefined : [...props.diff]}
        onOpenChange={(e) => props.onOpenChange?.(e.open)}
      >
        {props.children}
      </native.AgentTurnChangesProvider>
    </ChangesFilesContext.Provider>
  );
}

export function AgentTurnChanges(
  props: Omit<
    Native<typeof native.AgentTurnChanges>,
    "diff" | "files" | "labels" | "openable" | "viewAll" | "onOpen" | "onViewAll"
  > & {
    diff?: string | ChangesFiles;
    labels?: ChangesLabels;
    onOpen?: (name: string) => void;
    onViewAll?: () => void;
    class?: string;
  },
) {
  const [, rest] = split(props, ["diff", "labels", "onOpen", "onViewAll", "statusLabels", "movedLabels"]);
  const shared = ChangesFilesContext();
  const files = () => (props.diff === undefined ? (shared?.() ?? []) : tsxDiffFiles(props.diff));
  const said = () => saidCounts(props.labels, files());
  const statuses = () => {
    const say = props.labels?.status;
    if (!say) return props.statusLabels;
    return Array.from(new Set(files().map((file) => file.status)), (status) => ({ status, label: say(status) }));
  };
  const moves = () => {
    const say = props.labels?.moved;
    if (!say) return props.movedLabels;
    return files().flatMap(({ status, oldPath: from, newPath: to }) =>
      (status === "renamed" || status === "copied") && from && to ? [{ from, to, label: say(from, to) }] : [],
    );
  };
  // The fold's count: a file's lines and its hunks' headers past the first.
  const lines = () => {
    const say = props.labels?.lines;
    if (!say) return undefined;
    const most = Math.max(0, ...files().map((f) => f.hunks.reduce((n, h) => n + h.lines.length + 1, 0)));
    return Array.from({ length: most + 1 }, (_, n) => say(n));
  };
  return (
    <native.AgentTurnChanges
      {...rest}
      diff={typeof props.diff === "string" ? props.diff : undefined}
      files={props.diff === undefined || typeof props.diff === "string" ? undefined : [...props.diff]}
      labels={textLabels(props.labels)}
      filesChangedLabel={said().filesChanged}
      changesLabel={said().changes}
      statusLabels={statuses()}
      movedLabels={moves()}
      linesLabels={lines()}
      openable={props.onOpen !== undefined}
      viewAll={props.onViewAll !== undefined}
      onOpen={(e) => props.onOpen?.(e.name)}
      onViewAll={() => props.onViewAll?.()}
    />
  );
}

// agentui's connection parts take nodes (slots) where the TSX library's take strings: a string is
// given as a text. `onRetry` given is the list's `hasRetry` (Rust cannot see a handler).
const said = (words: string | undefined) => (words !== undefined ? <BaseText>{words}</BaseText> : undefined);

export function ConnectionStatus(props: Omit<Native<typeof native.ConnectionStatus>, "reason"> & { reason?: string }) {
  const [, rest] = split(props, ["reason"]);
  return <native.ConnectionStatus {...rest} reason={said(props.reason)} />;
}

export function ConnectionList(
  props: Omit<Native<typeof native.ConnectionList>, "error" | "empty" | "hasRetry"> & {
    error?: string;
    empty?: string;
  },
) {
  const [, rest] = split(props, ["error", "empty"]);
  return (
    <native.ConnectionList
      {...rest}
      error={said(props.error)}
      empty={said(props.empty)}
      hasRetry={props.onRetry !== undefined}
    />
  );
}

export function AgentTurnChangesTrigger(
  props: Omit<Native<typeof native.AgentTurnChangesTrigger>, "labels"> & { labels?: ChangesLabels; class?: string },
) {
  const [, rest] = split(props, ["labels"]);
  const shared = ChangesFilesContext();
  const said = () => saidCounts(props.labels, shared?.() ?? []);
  return (
    <native.AgentTurnChangesTrigger
      {...rest}
      labels={textLabels(props.labels)}
      filesChangedLabel={said().filesChanged}
      changesLabel={said().changes}
    />
  );
}

// Only render the supplied nodes. Plain chips keep the native host and globe fallbacks.
export function AgentTurnSources(
  props: Omit<Native<typeof native.AgentTurnSources>, "sources"> & {
    sources: readonly { href: string; title?: JSX.Element; icon?: JSX.Element }[];
    class?: string;
  },
) {
  const [, rest] = split(props, ["sources", "renderTitle", "renderIcon"]);
  const richTitle = (item: (typeof props.sources)[number]) =>
    item.title != null && typeof item.title !== "string" && typeof item.title !== "number";
  return (
    <native.AgentTurnSources
      {...rest}
      sources={props.sources.map((s) => ({
        href: s.href,
        title: typeof s.title === "string" || typeof s.title === "number" ? String(s.title) : undefined,
        customTitle: !!props.renderTitle || richTitle(s),
        customIcon: !!props.renderIcon || s.icon != null,
      }))}
      renderTitle={
        props.renderTitle ??
        (props.sources.some(richTitle) ? (item) => <>{props.sources[item.index!]?.title}</> : undefined)
      }
      renderIcon={
        props.renderIcon ??
        (props.sources.some((s) => s.icon != null) ? (item) => <>{props.sources[item.index!]?.icon}</> : undefined)
      }
    />
  );
}

// ConversationDetails: the TSX library's `onOpenChange` takes the value.
export function ConversationDetails(
  props: Omit<Native<typeof native.ConversationDetails>, "onOpenChange"> & {
    onOpenChange?: (open: boolean) => void;
    class?: string;
  },
) {
  const [, rest] = split(props, ["onOpenChange"]);
  return <native.ConversationDetails {...rest} onOpenChange={(e) => props.onOpenChange?.(e.open)} />;
}

type TsxMessageOutlineProps = Parameters<typeof TsxMessageOutline>[0];

// MessageOutline: both geometry-driven and children-observing modes run on Rust; with children it
// wraps them in a scroll and discovers descendant Rust Markdown headings via MarkdownOutlineRegistry.
export function MessageOutline(props: TsxMessageOutlineProps) {
  const count = () => props.headings?.length ?? 0;
  const active = () => Math.max(0, Math.min(props.active ?? 0, count() - 1));
  return (
    <native.MessageOutline
      testID={props.testID}
      headings={(props.headings ?? []).map((h) => ({ id: h.id, text: h.text, sub: h.sub ?? false }))}
      active={props.active}
      progress={props.progress}
      screens={props.screens}
      below={props.below}
      minScreens={props.minScreens}
      side={props.side}
      pill={props.pill}
      openable={props.onOpen !== undefined}
      endable={props.onEnd !== undefined}
      onSelect={(e) => props.onSelect?.(e.id)}
      onOpen={() => props.onOpen?.()}
      onEnd={() => props.onEnd?.()}
      labels={{
        title: props.labels?.title,
        previous: props.labels?.previous,
        next: props.labels?.next,
        open: props.labels?.open,
      }}
      endLabel={props.labels?.end ? props.labels.end(Math.ceil(props.below ?? 0)) : undefined}
      positionLabel={props.labels?.position ? props.labels.position(active() + 1, count()) : undefined}
    >
      {props.children}
    </native.MessageOutline>
  );
}

type TsxConversationFindProps = Parameters<typeof TsxConversationFind>[0];

// ConversationFind: Rust finds and keeps the bar; going to a match is its `reveal` event, which
// the face carries out as the TSX library does (the caller's `onReveal`, awaited, then the
// scroller's jump to the message, then `onNavigate`), as a Rust component cannot hold a JS
// handle or await a JS promise. The function label `count` is said here from Rust's status.
export function ConversationFind(props: TsxConversationFindProps & { children?: JSX.Element }) {
  const opened = signal(props.defaultOpen ?? false);
  const active = () => props.open ?? opened();
  const status = signal({ current: 0, total: 0, more: false });
  let revision = 0;
  cleanup(() => revision++);
  const reveal = (match: { id: string; start: number; end: number; text: string }) => {
    const version = ++revision;
    const revealed = props.onReveal?.(match);
    const scroll = () => {
      if (version !== revision || !active()) return;
      props.scroller?.scrollToMessage(match.id);
      requestAnimationFrame(() => {
        if (version === revision && active()) props.onNavigate?.(match);
      });
    };
    // Expanded ancestors commit before the row's new place is measured.
    if (revealed instanceof Promise)
      void revealed.then(
        () => requestAnimationFrame(scroll),
        () => {},
      );
    else requestAnimationFrame(scroll);
  };
  return (
    <native.ConversationFind
      testID={props.testID}
      items={props.items.map((item) => ({ id: item.id, text: item.text }))}
      open={props.open}
      defaultOpen={props.defaultOpen}
      labels={{
        find: props.labels?.find,
        previous: props.labels?.previous,
        next: props.labels?.next,
        close: props.labels?.close,
        none: props.labels?.none,
      }}
      countLabel={
        props.labels?.count && status().total
          ? props.labels.count(status().current, status().total, status().more)
          : undefined
      }
      onOpenChange={(e) => {
        opened.set(e.open);
        if (!e.open) revision++;
        props.onOpenChange?.(e.open);
      }}
      onClose={() => props.onClose?.()}
      onReveal={(e) => reveal(e.found)}
      onMatchChange={(e) => props.onMatchChange?.(e.found ?? null, e.query)}
      onStatus={(e) => status.set({ current: e.current, total: e.total, more: e.more })}
    >
      {props.children}
    </native.ConversationFind>
  );
}

// MessageReader: the TSX library's `onOpenChange` takes the value; `labels.matches` is bridged
// through `onFindChange` + `matchesLabel`.
export function MessageReader(props: Parameters<typeof TsxMessageReader>[0]) {
  const find = signal({ current: 0, total: 0 });
  return (
    <native.MessageReader
      testID={props.testID}
      open={props.open}
      title={props.title}
      description={props.description}
      actions={props.actions}
      menu={props.menu}
      labels={{
        title: props.labels?.title,
        previous: props.labels?.previous,
        next: props.labels?.next,
        search: props.labels?.search,
        noMatches: props.labels?.noMatches,
        previousMatch: props.labels?.previousMatch,
        nextMatch: props.labels?.nextMatch,
        close: props.labels?.close,
        back: props.labels?.back,
        outline: props.labels?.outline,
      }}
      matchesLabel={
        props.labels?.matches && find().total > 0 ? props.labels.matches(find().current, find().total) : undefined
      }
      onFindChange={(e) => find.set({ current: e.current, total: e.total })}
      onOpenChange={(e) => props.onOpenChange(e.open)}
    >
      {props.children}
    </native.MessageReader>
  );
}

// SearchHighlight: string children pass as `text` so Rust matches and marks them in place.
export function SearchHighlight(props: {
  terms: readonly string[];
  current?: number;
  children?: JSX.Element;
  class?: string;
  testID?: string;
}) {
  const plain = () => typeof props.children === "string" || typeof props.children === "number";
  return (
    <native.SearchHighlight
      terms={[...props.terms]}
      current={props.current}
      text={plain() ? String(props.children) : undefined}
      class={props.class}
      testID={props.testID}
    >
      {plain() ? undefined : props.children}
    </native.SearchHighlight>
  );
}

// ConversationMinimap: a turn chosen is the scroller's jump (a JS handle Rust cannot hold) and
// then `onSelect`; `onSectionSelect` given is `sectionSelectable`.
export function ConversationMinimap(props: Parameters<typeof TsxConversationMinimap>[0]) {
  return (
    <native.ConversationMinimap
      testID={props.testID}
      items={props.items.map((item) => ({
        id: item.id,
        label: item.label,
        kind: item.kind,
        reply: item.reply,
        attachments: item.attachments ?? [],
        sections: item.sections ?? [],
      }))}
      activeId={props.activeId}
      activeSection={props.activeSection}
      scrollable={props.scrollable}
      visible={props.visible}
      side={props.side}
      resting={props.resting}
      sectionSelectable={props.onSectionSelect !== undefined}
      labels={props.labels}
      onSelect={(e) => props.onSelect?.(e.id, props.scroller?.scrollToMessage(e.id) ?? false)}
      onSectionSelect={(e) => props.onSectionSelect?.(e.id, e.section)}
    />
  );
}

export function ConnectionDetailsHeader(
  props: Omit<Native<typeof native.ConnectionDetailsHeader>, "label" | "reason"> & { label: string; reason?: string },
) {
  const [, rest] = split(props, ["label", "reason"]);
  return <native.ConnectionDetailsHeader {...rest} label={said(props.label)} reason={said(props.reason)} />;
}

export function ConnectionNotice(
  props: Omit<Native<typeof native.ConnectionNotice>, "title" | "description"> & {
    title: string;
    description?: string;
  },
) {
  const [, rest] = split(props, ["title", "description"]);
  return <native.ConnectionNotice {...rest} title={said(props.title)} description={said(props.description)} />;
}

export function ConnectionDetailsField(
  props: Omit<Native<typeof native.ConnectionDetailsField>, "label"> & { label: string },
) {
  const [, rest] = split(props, ["label"]);
  return <native.ConnectionDetailsField {...rest} label={said(props.label)} />;
}

// The TSX library's Command over agentui's: `onValueChange` takes the id itself (a Rust event
// gives an object), and the highlight goes round at the ends (cmdk's `loop`, which agentui leaves
// off).
export function Command(
  props: Omit<Native<typeof native.Command>, "onValueChange"> & { onValueChange?: (value: string) => void },
) {
  const [, rest] = split(props, ["onValueChange", "loop"]);
  return <native.Command {...rest} loop={props.loop ?? true} onValueChange={(e) => props.onValueChange?.(e.value)} />;
}

// The TSX library's CommandDialog over agentui's: open from the start unless the app sets `open`
// (agentui's is closed until opened), and the keyboard's height, which a test's stand-in gives JS
// alone.
export function CommandDialog(
  props: Omit<Native<typeof native.CommandDialog>, "keyboard" | "defaultOpen" | "onOpenChange"> & {
    onOpenChange?: (event: { open: boolean }) => void;
  },
) {
  const [, rest] = split(props, ["onOpenChange"]);
  return (
    <native.CommandDialog
      {...rest}
      defaultOpen={props.open === undefined}
      keyboard={keyboardFrame().height}
      onOpenChange={(e) => props.onOpenChange?.({ open: e.open })}
    />
  );
}

// AgentRequest: its actions are data holding callbacks, so the face passes the data and calls the
// action pressed by its place (`Action`); the TSX Questionnaire under it reads the TSX
// `RequestQuestionnaireLayout`, which the face provides around the children (the Rust request
// provides the Rust one).
export function AgentRequest(props: TsxAgentRequestProps) {
  const [, rest] = split(props, ["actions", "children", "onOpenChange", "onCollapsedChange"]);
  return (
    <native.AgentRequest
      {...rest}
      actions={(props.actions ?? []).map((a) => ({
        label: a.label,
        variant: a.variant,
        disabled: a.disabled,
        loading: a.loading,
        testID: a.testID,
        shortcut: a.shortcut,
      }))}
      onAction={(e) => props.actions?.[e.index]?.onPress()}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onCollapsedChange={(e) => props.onCollapsedChange?.(e.collapsed)}
    >
      {props.children === undefined ? undefined : (
        <RequestQuestionnaireLayout.Provider value={true}>{props.children}</RequestQuestionnaireLayout.Provider>
      )}
    </native.AgentRequest>
  );
}

// AgentRequestReview: the function label `count` is said here; `onSelectedChange` takes the ids.
export function AgentRequestReview(props: Parameters<typeof TsxAgentRequestReview>[0]) {
  const [, rest] = split(props, ["labels", "onSelectedChange", "selected", "items"]);
  const count = () => {
    const say = props.labels?.count;
    if (!say || props.selected === undefined) return undefined;
    const chosen = new Set(props.selected);
    return say(props.items.filter((item) => chosen.has(item.id)).length, props.items.length);
  };
  return (
    <native.AgentRequestReview
      {...rest}
      items={props.items.map((item) => ({ ...item, meta: item.meta ? [...item.meta] : [] }))}
      selected={props.selected === undefined ? undefined : [...props.selected]}
      labels={textLabels(props.labels)}
      countLabel={count()}
      onSelectedChange={(e) => props.onSelectedChange?.(e.selected)}
    />
  );
}

// Questionnaire: answers cross as a list of `{ name, values }` (a Rust event's data), here a record
// by question as the TSX library's; `labels.required(name)`, a function, is said for each question
// (`requiredLabel`).
type QuestionnaireRecord = Record<string, string[]>;
const answerList = (answers: QuestionnaireRecord | undefined) =>
  Object.entries(answers ?? {}).map(([name, values]) => ({ name, values: [...values] }));
const answerRecord = (answers: readonly { name: string; values: readonly string[] }[]): QuestionnaireRecord =>
  Object.fromEntries(answers.map((a) => [a.name, [...a.values]]));
export function Questionnaire(
  props: Omit<Native<typeof native.Questionnaire>, "items" | "defaultAnswers" | "onSubmit" | "onValueChange"> & {
    items: readonly { name: string; required?: boolean; multiple?: boolean }[];
    defaultAnswers?: QuestionnaireRecord;
    labels?: { required?: (name: string) => string };
    onSubmit?: (answers: QuestionnaireRecord) => void;
    onValueChange?: (answers: QuestionnaireRecord) => void;
  },
) {
  const [, rest] = split(props, ["items", "defaultAnswers", "labels", "onSubmit", "onValueChange"]);
  return (
    <native.Questionnaire
      {...rest}
      items={props.items.map((item) => ({ ...item, requiredLabel: props.labels?.required?.(item.name) }))}
      defaultAnswers={answerList(props.defaultAnswers)}
      onSubmit={(e) => props.onSubmit?.(answerRecord(e.answers))}
      onValueChange={(e) => props.onValueChange?.(answerRecord(e.answers))}
    />
  );
}

// QuestionnaireNavigation: Decline shows where `onDecline` is given.
export function QuestionnaireNavigation(
  props: Omit<Native<typeof native.QuestionnaireNavigation>, "declinable" | "onDecline"> & {
    onDecline?: () => void;
  },
) {
  const [, rest] = split(props, ["onDecline"]);
  return (
    <native.QuestionnaireNavigation
      {...rest}
      declinable={props.onDecline !== undefined}
      onDecline={() => props.onDecline?.()}
    />
  );
}

// TablePreview: agentui's `onDownload` given or not is a flag Rust can see; `labels.size` (a
// function, which Rust cannot call) is said here; `renderCell` takes the cell the row asks for.
type TablePreviewFace = Omit<
  Native<typeof native.TablePreview>,
  "hasDownload" | "onDownload" | "renderCell" | "sizeLabel" | "labels" | "answersByMethods" | "onCopy"
> & {
  columns: readonly string[];
  rows: readonly string[][];
  renderCell?: (value: string, cell: { row: number; column: number }) => JSX.Element;
  onDownload?: (file: { name: string; text: string; type: string }, format: "csv" | "markdown") => void;
  labels?: Partial<Omit<NonNullable<Native<typeof native.TablePreview>["labels"]>, "size">> & {
    size?: (rows: number, columns: number) => string;
  };
};
export function TablePreview(props: TablePreviewFace) {
  const [, rest] = split(props, ["columns", "rows", "renderCell", "onDownload", "labels"]);
  let table: native.TablePreviewRef | undefined;
  return (
    <native.TablePreview
      {...rest}
      ref={(r) => {
        table = r;
      }}
      columns={[...props.columns]}
      rows={props.rows.map((row) => [...row])}
      hasDownload={props.onDownload !== undefined}
      onDownload={(e) => props.onDownload?.(e.file, e.format as "csv" | "markdown")}
      answersByMethods
      onCopy={(e) => {
        Promise.resolve()
          .then(() =>
            e.html != null
              ? Clipboard.write({ text: e.text, html: e.html })
              : Clipboard.writeText(e.text),
          )
          .then(
            (wrote) => table?.copyResult(e.id, wrote !== "failed"),
            () => table?.copyResult(e.id, false),
          );
      }}
      sizeLabel={props.labels?.size?.(props.rows.length, props.columns.length)}
      labels={
        props.labels &&
        (Object.fromEntries(Object.entries(props.labels).filter(([k]) => k !== "size")) as Native<
          typeof native.TablePreview
        >["labels"])
      }
      renderCell={props.renderCell && ((cell) => props.renderCell!(cell.value, { row: cell.row, column: cell.column }))}
    />
  );
}

// ImageComparison: `labels.position` (a function, which Rust cannot call) is said here, of the
// position the face follows (the app's, or the one the comparison last reported).
type ImageComparisonLabelsFace = Partial<
  Omit<NonNullable<Native<typeof native.ImageComparison>["labels"]>, "position">
> & {
  position?: (percent: number) => string;
};
export function ImageComparison(
  props: Omit<Native<typeof native.ImageComparison>, "labels" | "positionLabel" | "onPositionChange"> & {
    labels?: ImageComparisonLabelsFace;
    onPositionChange?: (position: number) => void;
  },
) {
  const [, rest] = split(props, ["labels", "onPositionChange"]);
  const seen = signal(props.defaultPosition ?? 50);
  const at = () => Math.round(Math.max(0, Math.min(100, props.position ?? seen())));
  return (
    <native.ImageComparison
      {...rest}
      labels={
        props.labels &&
        (Object.fromEntries(Object.entries(props.labels).filter(([k]) => k !== "position")) as Native<
          typeof native.ImageComparison
        >["labels"])
      }
      positionLabel={props.labels?.position?.(at())}
      onPositionChange={(e) => {
        seen.set(e.position);
        props.onPositionChange?.(e.position);
      }}
    />
  );
}

// VirtualGrid: agentui's `items`/`getKey`/`renderItem` as keys and a renderer (as VirtualList);
// its per-item functions as lists Rust reads (`estimateHeight` sampled at two widths: a height
// linear in the width, as an image's ratio and its caption); `actionsRef` finds a key's index.
export type VirtualGridFaceActions = {
  scrollToKey: (key: string, options?: { align?: "start" | "center" | "end" | "auto" }) => boolean;
  focusKey: (key: string) => boolean;
  scrollToOffset: (offset: number) => void;
};
export function VirtualGrid<T>(
  props: Omit<
    Native<typeof native.VirtualGrid>,
    | "keys"
    | "renderItem"
    | "estimates"
    | "fullWidth"
    | "skip"
    | "endKey"
    | "onEndReached"
    | "onFocusKey"
    | "onViewableItemsChange"
    | "ref"
  > & {
    items: readonly T[];
    getKey: (item: T, index: number) => string;
    renderItem: (item: () => T, index: () => number) => JSX.Element;
    estimateHeight?: (item: T, width: number) => number;
    estimateSize?: number;
    fullWidth?: (item: T, index: number) => boolean;
    skip?: (item: T, index: number) => boolean;
    endKey?: unknown;
    onEndReached?: () => void;
    onFocusKey?: (key: string) => void;
    onViewableItemsChange?: (info: { viewableItems: { key: string; index: number }[] }) => void;
    actionsRef?: (actions: VirtualGridFaceActions) => void;
  },
) {
  const [, rest] = split(props, [
    "items",
    "getKey",
    "renderItem",
    "estimateHeight",
    "estimateSize",
    "fullWidth",
    "skip",
    "endKey",
    "onEndReached",
    "onFocusKey",
    "onViewableItemsChange",
    "actionsRef",
  ]);
  let grid: native.VirtualGridRef | undefined;
  const keys = computed(() => props.items.map((item, i) => props.getKey(item, i)));
  const byKey = computed(() => new Map(props.items.map((item, i) => [props.getKey(item, i), item])));
  const indexOf = (key: string) => keys().indexOf(key);
  props.actionsRef?.({
    scrollToKey(key, options) {
      const index = indexOf(key);
      if (index < 0) return false;
      grid?.scrollToIndex(index, options?.align ?? "auto");
      return true;
    },
    focusKey(key) {
      const index = indexOf(key);
      if (index < 0) return false;
      grid?.focusIndex(index);
      return true;
    },
    scrollToOffset(offset) {
      grid?.scrollToOffset(offset);
    },
  });
  return (
    <native.VirtualGrid
      {...rest}
      ref={(r) => {
        grid = r;
      }}
      keys={keys()}
      estimates={
        props.estimateHeight
          ? props.items.map((item) => {
              const plus = props.estimateHeight!(item, 0);
              return { perWidth: (props.estimateHeight!(item, 100) - plus) / 100, plus };
            })
          : props.estimateSize !== undefined
            ? props.items.map(() => ({ perWidth: 0, plus: props.estimateSize! }))
            : []
      }
      fullWidth={props.fullWidth ? props.items.map((item, i) => props.fullWidth!(item, i)) : []}
      skip={props.skip ? props.items.map((item, i) => props.skip!(item, i)) : []}
      endKey={props.endKey === undefined ? undefined : String(props.endKey)}
      onEndReached={() => props.onEndReached?.()}
      onFocusKey={(e) => props.onFocusKey?.(e.key)}
      onViewableItemsChange={(e) =>
        props.onViewableItemsChange?.({ viewableItems: e.keys.map((key) => ({ key, index: indexOf(key) })) })
      }
      renderItem={(cell) => {
        const made = byKey().get(cell.key) as T;
        return props.renderItem(
          () => byKey().get(cell.key) ?? made,
          () => cell.index,
        );
      }}
    />
  );
}

// ImageEditor: agentui's props over the Rust editor's. `onMark` given is `hasMark`; its promise
// is awaited here and answered by the editor's methods (`markDone`, or `markFailed` with the
// error's message), as a TSX handler cannot answer the event's reply. `zoom` ("fit" or a scale)
// is `zoomControlled` and `zoom`; `labels.zoom` is said as templates (`\u0001` the percent).
// Not taken: `toolsContainer` (a DOM element; in a viewer the tools go to its bar of edits),
// `crossOrigin` (nsh loads no CORS images).
type EditorFace = Omit<
  Native<typeof native.ImageEditor>,
  | "hasMark"
  | "answersByMethods"
  | "zoom"
  | "zoomControlled"
  | "zoomTemplate"
  | "zoomFitTemplate"
  | "labels"
  | "onMark"
  | "onZoomChange"
  | "onScaleChange"
  | "ref"
> & {
  labels?: { zoom?: (percent: string, fitted: boolean) => string } & Record<string, unknown>;
  zoom?: "fit" | number;
  onMark?: (marks: TsxImageMark[], size: { width: number; height: number }) => Promise<void> | void;
  onZoomChange?: (zoom: "fit" | number) => void;
  onScaleChange?: (scale: number, fit: number) => void;
  crossOrigin?: string;
  toolsContainer?: unknown;
  hideZoomControls?: boolean;
};
const toDataUri = async (blob: Blob) => {
  let binary = "";
  for (const byte of new Uint8Array(await blob.arrayBuffer())) binary += String.fromCharCode(byte);
  return `data:${blob.type || "image/png"};base64,${btoa(binary)}`;
};
export const markImages = async (
  image: Blob,
  marks: readonly TsxImageMark[],
  options?: { edge?: number; tint?: number; color?: string },
): Promise<{ annotated: Blob; mask: Blob }> => {
  const fromDataUri = (uri: string) => {
    const comma = uri.indexOf(",");
    const raw = atob(comma >= 0 ? uri.slice(comma + 1) : uri);
    const bytes = new Uint8Array(raw.length);
    for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
    return new Blob([bytes], { type: "image/png" });
  };
  const source = await toDataUri(image);
  const made = await (
    native.ImageEditor as unknown as {
      markImages: (
        source: string,
        marks: readonly TsxImageMark[],
        options?: { edge?: number; tint?: number; color?: string },
      ) => Promise<{ annotated: string; mask: string; width: number; height: number }>;
    }
  ).markImages(source, marks, options);
  return { annotated: fromDataUri(made.annotated), mask: fromDataUri(made.mask) };
};

export function ImageEditor(props: EditorFace) {
  const [, rest] = split(props, [
    "labels",
    "zoom",
    "onMark",
    "onZoomChange",
    "onScaleChange",
    "crossOrigin",
    "toolsContainer",
    "hideZoomControls",
  ]);
  let editor: native.ImageEditorRef | undefined;
  const words = () => (props.labels ?? {}) as Record<string, unknown>;
  const zoomWord = (fitted: boolean) => {
    const f = words().zoom;
    return typeof f === "function" ? (f as (p: string, fitted: boolean) => string)("\u0001", fitted) : undefined;
  };
  return (
    <native.ImageEditor
      {...rest}
      ref={(r) => {
        editor = r;
      }}
      hasMark={props.onMark !== undefined}
      answersByMethods
      zoomControlled={props.zoom !== undefined}
      zoom={typeof props.zoom === "number" ? props.zoom : undefined}
      labels={Object.fromEntries(Object.entries(words()).filter(([, v]) => typeof v === "string")) as Native<typeof native.ImageEditor>["labels"]}
      zoomTemplate={zoomWord(false)}
      zoomFitTemplate={zoomWord(true)}
      onMark={(e) => {
        Promise.resolve()
          .then(() => props.onMark?.(e.marks as never, e.size))
          .then(
            () => editor?.markDone(),
            (error: unknown) => editor?.markFailed(error instanceof Error ? error.message : ""),
          );
      }}
      onZoomChange={(e) => props.onZoomChange?.(e.zoom ?? "fit")}
      onScaleChange={(e) => props.onScaleChange?.(e.scale, e.fit)}
    />
  );
}

// MediaViewer: agentui's props over the Rust viewer's. agentui's one `labels` (its own words
// and the frame's) is split into `labels` and `frameLabels`; its functions (`failed(kind)`,
// `version(n)`) are said here as text (`failedLabel`, a version's `label`). The TSX library's
// `mediaLabels` is read as agentui's labels; `checkered` as `transparent`. `mediaProps` gives
// the app the viewer's methods (`seek`) as its ref and the load as `onLoad`. Callbacks given
// are flags; `onMark` is `hasMark`, its promise awaited here and answered by the viewer's
// methods (`markDone`, `markFailed`), as the image editor's face does. Not taken: the TSX
// library's `error`/`onRetry` (agentui says it cannot be shown and offers nothing).
type MediaFace = Omit<
  Native<typeof native.MediaViewer>,
  | "labels"
  | "frameLabels"
  | "failedLabel"
  | "versions"
  | "hasBack"
  | "hasForward"
  | "hasPrevious"
  | "hasNext"
  | "hasAddToChat"
  | "hasDownload"
  | "hasCopyTranscript"
  | "onVersionChange"
  | "onComparingChange"
  | "onCopyTranscript"
  | "onCopyImage"
  | "onImageSize"
  | "onMediaLoad"
  | "onSelectSegment"
  | "onMark"
  | "hasMark"
  | "answersByMethods"
  | "download"
  | "path"
  | "ref"
> & {
  download?: string | (() => void);
  path?: readonly { label: string; onSelect?: () => void }[];
  labels?: Record<string, unknown>;
  mediaLabels?: {
    failed?: (kind: "image" | "video" | "audio") => string;
    version?: (version: number) => string;
  } & Record<string, unknown>;
  versions?: readonly {
    src: string;
    alt?: string;
    label?: string;
    when?: string;
    thumbnail?: string;
    marks?: readonly TsxImageMark[];
    highlight?: string;
  }[];
  checkered?: boolean;
  onVersionChange?: (version: number) => void;
  onComparingChange?: (comparing: boolean) => void;
  onCopyTranscript?: (text: string) => void;
  onBack?: () => void;
  onForward?: () => void;
  onPrevious?: () => void;
  onNext?: () => void;
  onAddToChat?: () => void;
  onDownload?: () => void;
  mediaProps?: { ref?: (ref: VideoRef) => void; onLoad?: (e: { duration: number }) => void };
  error?: string;
  onRetry?: () => void;
  onMark?: (marks: TsxImageMark[], size: { width: number; height: number }, version: number) => Promise<void> | void;
};
const mediaWords = new Set<string>();
export function MediaViewer(props: MediaFace) {
  const [, rest] = split(props, [
    "labels",
    "mediaLabels",
    "versions",
    "checkered",
    "onVersionChange",
    "onComparingChange",
    "onCopyTranscript",
    "mediaProps",
    "error",
    "onRetry",
    "onMark",
    "download",
    "path",
  ]);
  const words = () => ({ ...(props.mediaLabels ?? {}), ...(props.labels ?? {}) }) as Record<string, unknown>;
  const pick = (own: boolean) =>
    Object.fromEntries(
      Object.entries(words()).filter(
        ([k, v]) => typeof v === "string" && (own ? mediaWords.has(k) || !viewerWords.has(k) : viewerWords.has(k)),
      ),
    );
  const failed = () => words().failed;
  const version = () => words().version;
  let viewer: native.MediaViewerRef | undefined;
  // agentui's `mediaProps` is the `<video>`'s: its ref is the media element. The viewer's
  // element is Rust's, so of its methods only `seek` reaches it.
  props.mediaProps?.ref?.({ seek: (seconds: number) => viewer?.seek(seconds) } as unknown as VideoRef);
  const functions = computed(() => formatLabels(words()));
  return (
    <native.MediaViewer
      {...rest}
      ref={(r) => {
        viewer = r;
      }}
      transparent={props.transparent ?? props.checkered}
      formatLabels={functions()}
      // agentui's `start: null`: nothing in the path's place.
      start={props.start === null ? <View /> : props.start}
      labels={
        {
          ...pick(true),
          editor: Object.fromEntries(
            Object.entries((words().editor ?? {}) as Record<string, unknown>).filter(([, v]) => typeof v === "string"),
          ),
        } as Native<typeof native.MediaViewer>["labels"]
      }
      frameLabels={pick(false) as Native<typeof native.MediaViewer>["frameLabels"]}
      failedLabel={
        typeof failed() === "function" ? (failed() as (k: string) => string)(props.kind ?? "image") : undefined
      }
      versions={(props.versions ?? []).map((v, i) => ({
        src: v.src,
        alt: v.alt ?? "",
        when: v.when,
        thumbnail: v.thumbnail,
        marks: v.marks as never,
        highlight: v.highlight,
        label:
          v.label ?? (typeof version() === "function" && i > 0 ? (version() as (n: number) => string)(i) : undefined),
      }))}
      label={
        props.label ??
        (typeof version() === "function"
          ? (version() as (n: number) => string)(props.versions?.length ?? 0)
          : undefined)
      }
      // A segment is data; choosing one calls its `onSelect` (as the frame's face).
      path={(props.path ?? []).map((s) => ({ label: s.label, selectable: s.onSelect !== undefined }))}
      onSelectSegment={(e) => props.path?.[e.index]?.onSelect?.()}
      hasBack={props.onBack !== undefined}
      hasForward={props.onForward !== undefined}
      hasPrevious={props.onPrevious !== undefined}
      hasNext={props.onNext !== undefined}
      hasAddToChat={props.onAddToChat !== undefined}
      download={typeof props.download === "string" ? props.download : undefined}
      hasDownload={props.onDownload !== undefined || typeof props.download === "function"}
      onDownload={() => (typeof props.download === "function" ? props.download() : props.onDownload?.())}
      hasCopyTranscript={props.onCopyTranscript !== undefined}
      hasMark={props.onMark !== undefined}
      answersByMethods
      onCopyImage={(e) => {
        Promise.resolve()
          .then(() => Clipboard.writeImage(e.src))
          .then(
            () => viewer?.copyImageResult(e.id, true),
            () => viewer?.copyImageResult(e.id, false),
          );
      }}
      onImageSize={(e) => {
        Promise.resolve()
          .then(() => Image.getSize(e.src))
          .then(
            (size) =>
              size && size.width > 0 && size.height > 0
                ? viewer?.imageSizeResult(e.id, size.width, size.height)
                : viewer?.imageSizeFailed(e.id),
            () => viewer?.imageSizeFailed(e.id),
          );
      }}
      onMark={(e) => {
        Promise.resolve()
          .then(() => props.onMark?.(e.marks as never, e.size, e.version))
          .then(
            () => viewer?.markDone(),
            (error: unknown) => viewer?.markFailed(error instanceof Error ? error.message : ""),
          );
      }}
      onVersionChange={(e) => props.onVersionChange?.(e.version)}
      onComparingChange={(e) => props.onComparingChange?.(e.comparing)}
      onCopyTranscript={(e) => {
        // Answer the awaited reply through the methods (as `onMark` above): a handler that throws
        // or rejects is caught at the face boundary so "Copied" is never shown and the error does
        // not abort the JS event loop (nsh/test fails on uncaught exceptions).
        Promise.resolve()
          .then(() => props.onCopyTranscript?.(e.text))
          .then(
            () => viewer?.copyDone(),
            () => viewer?.copyFailed(),
          );
      }}
      onMediaLoad={(e) => props.mediaProps?.onLoad?.({ duration: e.duration })}
    />
  );
}
const viewerWords = new Set([
  "back",
  "forward",
  "path",
  "pathAbove",
  "addToChat",
  "download",
  "more",
  "zoomIn",
  "zoomOut",
  "zoom",
  "fit",
  "filter",
  "clearFilter",
  "find",
  "previousMatch",
  "nextMatch",
  "closeFind",
  "unsupported",
  "unsupportedDescription",
  "previous",
  "next",
  "among",
  "edits",
  "moveEdits",
]);

// TableViewer: agentui's props over the Rust viewer's. `columns` may be names; agentui's one
// `labels` is split into the table's words (`labels`) and the frame's (`frameLabels`), and the
// TSX library's `tableLabels` read as agentui's; a `selected` given (null too) is the app's;
// callbacks given are flags.
type TableFace = Omit<
  Native<typeof native.TableViewer>,
  | "columns"
  | "labels"
  | "frameLabels"
  | "hasSelected"
  | "hasAddToChat"
  | "hasBack"
  | "hasForward"
  | "hasDownload"
  | "onAddToChat"
  | "onSelectedChange"
  | "onSelectSegment"
  | "selected"
  | "rows"
> & {
  columns: readonly (string | { name: string; type?: "text" | "number" })[];
  rows: readonly (readonly string[])[];
  selected?: { row: number; column: number } | null;
  labels?: Record<string, unknown>;
  tableLabels?: Record<string, unknown>;
  onAddToChat?: (cell: { row: number; column: number; value: string; name: string } | null) => void;
  onSelectedChange?: (cell: { row: number; column: number } | null) => void;
  onBack?: () => void;
  onForward?: () => void;
  onDownload?: () => void;
};
export function TableViewer(props: TableFace) {
  const [, rest] = split(props, [
    "columns",
    "rows",
    "selected",
    "labels",
    "tableLabels",
    "onAddToChat",
    "onSelectedChange",
  ]);
  const words = () => ({ ...(props.tableLabels ?? {}), ...(props.labels ?? {}) }) as Record<string, unknown>;
  const pick = (frame: boolean) =>
    Object.fromEntries(
      Object.entries(words()).filter(
        ([k, v]) => (typeof v === "string" || k === "types") && viewerWords.has(k) === frame,
      ),
    );
  return (
    <native.TableViewer
      {...rest}
      columns={props.columns.map((c) => (typeof c === "string" ? { name: c } : c))}
      rows={props.rows.map((r) => [...r])}
      selected={props.selected ?? undefined}
      hasSelected={props.selected !== undefined}
      labels={pick(false) as Native<typeof native.TableViewer>["labels"]}
      frameLabels={pick(true) as Native<typeof native.TableViewer>["frameLabels"]}
      hasAddToChat={props.onAddToChat !== undefined}
      hasBack={props.onBack !== undefined}
      hasForward={props.onForward !== undefined}
      hasDownload={props.onDownload !== undefined}
      onAddToChat={(e) => props.onAddToChat?.(e.cell ?? null)}
      onSelectedChange={(e) => props.onSelectedChange?.(e.cell ?? null)}
    />
  );
}

// CodeViewer: agentui's props over the Rust viewer's. Its function labels are said as templates
// (`matches`, `line`, `lines` called with markers the viewer fills); `lineVariant` is asked once
// per line of the code given, as data; `frame` is the embedded frame's name, path and details.
// Not taken: the TSX library's `editorRef` (the editor is the viewer's).
type CodeFace = Omit<
  Native<typeof native.CodeViewer>,
  | "labels"
  | "frameLabels"
  | "lineVariants"
  | "matchesTemplate"
  | "lineTemplate"
  | "linesTemplate"
  | "name"
  | "path"
  | "details"
  | "hasBack"
  | "hasAddToChat"
  | "onWrapChange"
> & {
  labels?: {
    matches?: (n: number, total: number) => string;
    line?: (n: number) => string;
    lines?: (n: number) => string;
  } & Record<string, unknown>;
  lineVariant?: (line: number) => "added" | "removed" | "highlighted" | undefined;
  frame?: {
    name?: string;
    path?: { label: string }[];
    details?: string[];
    onBack?: () => void;
    onAddToChat?: () => void;
  };
  onWrapChange?: (wrap: boolean) => void;
  editorRef?: (ref: any) => void;
};
const codeWords = new Set([
  "find",
  "findHint",
  "previous",
  "next",
  "closeFind",
  "noMatches",
  "wrap",
  "format",
  "fold",
  "unfold",
  "copy",
  "copied",
]);
const one = "\u0001",
  two = "\u0002";
export function CodeViewer(props: CodeFace) {
  const [, rest] = split(props, ["labels", "lineVariant", "frame", "onWrapChange", "editorRef"]);
  const words = () => (props.labels ?? {}) as Record<string, unknown>;
  const template = (key: string, ...args: unknown[]) => {
    const f = words()[key];
    return typeof f === "function" ? (f as (...a: unknown[]) => string)(...args) : undefined;
  };
  const strings = (frame: boolean) =>
    Object.fromEntries(
      Object.entries(words()).filter(
        ([k, v]) => typeof v === "string" && (frame ? viewerWords.has(k) && !codeWords.has(k) : codeWords.has(k)),
      ),
    );
  const variants = computed(() => {
    const look = props.lineVariant;
    if (!look) return [];
    const count = (props.code ?? "").replace(/\n$/, "").split("\n").length;
    const out: { line: number; variant: "added" | "removed" | "highlighted" }[] = [];
    for (let line = 1; line <= count; line++) {
      const variant = look(line);
      if (variant) out.push({ line, variant });
    }
    return out;
  });
  return (
    <native.CodeViewer
      {...rest}
      ref={props.editorRef ? (r) => props.editorRef?.(r) : undefined}
      labels={strings(false) as Native<typeof native.CodeViewer>["labels"]}
      frameLabels={strings(true) as Native<typeof native.CodeViewer>["frameLabels"]}
      matchesTemplate={template("matches", one, two)}
      lineTemplate={template("line", one)}
      linesTemplate={template("lines", one)}
      lineVariants={variants()}
      name={props.frame?.name}
      path={props.frame?.path?.map((p) => ({ label: p.label, selectable: false })) ?? []}
      details={props.frame?.details ?? []}
      hasBack={props.frame?.onBack !== undefined}
      hasAddToChat={props.frame?.onAddToChat !== undefined}
      onBack={() => props.frame?.onBack?.()}
      onAddToChat={() => props.frame?.onAddToChat?.()}
      onWrapChange={(e) => props.onWrapChange?.(e.wrap)}
    />
  );
}

// PictureInPicture: agentui's items, whose parts may be JSX (a preview, an icon): a part given as
// JSX goes to Rust as `true` (given, no Rust form) and comes back through `renderPart`. The
// function labels (`item`, `keys`) are said here as texts; `onExpand`/`onClose` given are the
// buttons; the app's `testID` names the window itself, gone with it as agentui's section is.
type PictureInPicturePartFace = JSX.Element | string | number;
export type PictureInPictureItemFace = {
  id: string;
  title: string;
  icon?: PictureInPicturePartFace;
  preview?: PictureInPicturePartFace;
  line?: PictureInPicturePartFace;
  status?: PictureInPicturePartFace;
  attention?: PictureInPicturePartFace;
  form?: "card" | "pill";
};
type PictureInPictureLabelsFace = Partial<
  Omit<NonNullable<Native<typeof native.PictureInPicture>["labels"]>, "item" | "keys">
> & {
  item?: (index: number, count: number, title: string) => string;
  keys?: (many: boolean) => string;
};
const pipParts = ["icon", "preview", "line", "status", "attention"] as const;
export function PictureInPicture(
  props: Omit<
    Native<typeof native.PictureInPicture>,
    | "items"
    | "labels"
    | "hasExpand"
    | "hasClose"
    | "itemLabels"
    | "keysLabel"
    | "renderPart"
    | "windowId"
    | "onExpand"
    | "onClose"
    | "onShownChange"
    | "onFollowingChange"
    | "onCornerChange"
    | "onTuckedChange"
  > & {
    items: readonly PictureInPictureItemFace[];
    labels?: PictureInPictureLabelsFace;
    onExpand?: (id: string) => void;
    onClose?: () => void;
    onShownChange?: (id: string) => void;
    onFollowingChange?: (following: boolean) => void;
    onCornerChange?: (corner: "top-start" | "top-end" | "bottom-start" | "bottom-end") => void;
    onTuckedChange?: (tucked: boolean) => void;
    testID?: string;
  },
) {
  const [, rest] = split(props, [
    "items",
    "labels",
    "onExpand",
    "onClose",
    "onShownChange",
    "onFollowingChange",
    "onCornerChange",
    "onTuckedChange",
    "testID",
  ]);
  const plain = (part: PictureInPicturePartFace | undefined) =>
    part === undefined || part === null
      ? undefined
      : typeof part === "string" || typeof part === "number"
        ? part
        : true;
  const items = () =>
    props.items.map((item) => {
      const out: Record<string, unknown> = { id: item.id, title: item.title, form: item.form };
      for (const part of pipParts) out[part] = plain(item[part]);
      return out;
    }) as unknown as Native<typeof native.PictureInPicture>["items"];
  const labels = () =>
    props.labels &&
    (Object.fromEntries(Object.entries(props.labels).filter(([k]) => k !== "item" && k !== "keys")) as Native<
      typeof native.PictureInPicture
    >["labels"]);
  return (
    <native.PictureInPicture
      {...rest}
      items={items()}
      labels={labels()}
      itemLabels={
        props.labels?.item && props.items.map((item, at) => props.labels!.item!(at + 1, props.items.length, item.title))
      }
      keysLabel={props.labels?.keys?.(props.items.length > 1)}
      windowId={props.testID}
      hasExpand={props.onExpand !== undefined}
      hasClose={props.onClose !== undefined}
      renderPart={(part) => {
        const item = props.items.find((i) => i.id === part.id);
        return <>{item?.[part.part as (typeof pipParts)[number]]}</>;
      }}
      onExpand={(e) => props.onExpand?.(e.id)}
      onClose={() => props.onClose?.()}
      onShownChange={(e) => props.onShownChange?.(e.id)}
      onFollowingChange={(e) => props.onFollowingChange?.(e.following)}
      onCornerChange={(e) => props.onCornerChange?.(e.corner)}
      onTuckedChange={(e) => props.onTuckedChange?.(e.tucked)}
    />
  );
}

// AgentApp: agentui's `sidebar` and `rail` elements, given to Rust as renderers (a slot inside the
// sidebar provider's children would not be placed; a renderer's content is); agentui's `titlebar`
// (`true` or its back and forward buttons) and its value events.
type AgentAppTitlebarFace = {
  back?: { onClick: () => void; disabled?: boolean };
  forward?: { onClick: () => void; disabled?: boolean };
};
export function AgentApp(
  props: Omit<
    Native<typeof native.AgentApp>,
    | "sidebar"
    | "rail"
    | "titlebar"
    | "back"
    | "forward"
    | "onBack"
    | "onForward"
    | "onOpenChange"
    | "onSidebarWidthChange"
    | "idiom"
    | "keyboard"
    | "minTouchMainWidth"
    | "noTouchMainWidth"
  > & {
    sidebar?: JSX.Element;
    rail?: JSX.Element;
    titlebar?: boolean | AgentAppTitlebarFace;
    systemInsets?: { top?: number; start?: number; end?: number; height?: number; bottom?: number };
    minTouchMainWidth?: number | false;
    onOpenChange?: (open: boolean) => void;
    onSidebarWidthChange?: (width: number) => void;
  },
) {
  const [, rest] = split(props, [
    "sidebar",
    "rail",
    "titlebar",
    "titlebarInsets",
    "systemInsets",
    "minTouchMainWidth",
    "onOpenChange",
    "onSidebarWidthChange",
  ]);
  const bar = () => (typeof props.titlebar === "object" ? props.titlebar : undefined);
  const insets = () =>
    props.titlebarInsets ??
    (props.systemInsets && {
      inset: props.systemInsets.start,
      height: props.systemInsets.height,
      top: props.systemInsets.top,
      end: props.systemInsets.end,
      bottom: props.systemInsets.bottom,
    });
  return (
    <native.AgentApp
      {...rest}
      idiom={platform.idiom}
      keyboard={keyboardFrame().height}
      titlebarInsets={insets()}
      minTouchMainWidth={props.minTouchMainWidth === false ? undefined : props.minTouchMainWidth}
      noTouchMainWidth={props.minTouchMainWidth === false}
      sidebar={props.sidebar === undefined ? undefined : () => props.sidebar!}
      rail={props.rail === undefined ? undefined : () => props.rail!}
      titlebar={props.titlebar !== undefined && props.titlebar !== false}
      back={bar()?.back && { disabled: bar()!.back!.disabled ?? false }}
      forward={bar()?.forward && { disabled: bar()!.forward!.disabled ?? false }}
      onBack={() => bar()?.back?.onClick()}
      onForward={() => bar()?.forward?.onClick()}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onSidebarWidthChange={(e) => props.onSidebarWidthChange?.(e.width)}
    />
  );
}

// AgentAppHeader and AgentAppPanels: agentui's `actions` element, given to Rust as a renderer.
// Where there is a titlebar the header and a panel's bar are drawn in it, which is AgentApp's
// tree: a slot given to the header is placed only in the header's own, a renderer anywhere. A
// header's `title` node (not text) is its `heading`, drawn the same way.
type ActionsFace<P> = Omit<P, "actions"> & { actions?: JSX.Element };
export function AgentAppHeader(
  props: Omit<ActionsFace<Native<typeof native.AgentAppHeader>>, "title" | "heading"> & {
    title?: string | JSX.Element;
  },
) {
  const [, rest] = split(props, ["actions", "title"]);
  const text = () => (typeof props.title === "string" ? props.title : undefined);
  const node = () => (props.title !== undefined && typeof props.title !== "string" ? props.title : undefined);
  return (
    <native.AgentAppHeader
      {...rest}
      title={text()}
      heading={node() === undefined ? undefined : () => node()!}
      actions={props.actions === undefined ? undefined : () => props.actions!}
    />
  );
}
// agentui's `panel` element, given as a renderer: in a sheet or a phone's drawer it is placed in
// another component, where a slot would not be.
export function AgentAppPanels(
  props: Omit<ActionsFace<Native<typeof native.AgentAppPanels>>, "onOpenChange" | "onSizeChange" | "panel"> & {
    panel?: JSX.Element;
    onOpenChange?: (open: boolean) => void;
    onSizeChange?: (size: number) => void;
  },
) {
  const [, rest] = split(props, ["actions", "panel", "onOpenChange", "onSizeChange"]);
  // Do not read `props.panel` (a Solid/nsh JSX getter) here: reading it mounts the panel eagerly
  // before Rust places it in the single active host.
  const panel = "panel" in props ? () => props.panel! : undefined;
  const actions = "actions" in props ? () => props.actions! : undefined;
  return (
    <native.AgentAppPanels
      {...rest}
      panel={panel}
      actions={actions}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
      onSizeChange={(e) => props.onSizeChange?.(e.size)}
    />
  );
}
// AgentAppPanelTabBar: places a panel content's own bar (e.g. Browser's tabs) in the titlebar or
// host system row when active, else inline.
export function AgentAppPanelTabBar(props: { children?: JSX.Element }) {
  return (
    <native.AgentAppPanelTabBar
      content={props.children === undefined ? undefined : () => props.children!}
    />
  );
}

// The shell's lists and pickers: agentui's value events and `href` (gallery/shell-face.tsx).
export function AgentAppSidebar(props: Parameters<typeof AgentAppSidebarFace>[0]) {
  return AgentAppSidebarFace(props);
}
export function AgentAppConversationList(props: Parameters<typeof AgentAppConversationListFace>[0]) {
  return AgentAppConversationListFace(props);
}
export function AgentAppConversationRow(props: Parameters<typeof AgentAppConversationRowFace>[0]) {
  return AgentAppConversationRowFace(props);
}
export function FoldProvider(props: Parameters<typeof FoldProviderFace>[0]) {
  return FoldProviderFace(props);
}
export const useFold = useFoldFace;
export const useSetFold = useSetFoldFace;
export const useFoldStore = useFoldStoreFace;
export function AgentAppConversations(props: Parameters<typeof AgentAppConversationsFace>[0]) {
  return AgentAppConversationsFace(props);
}
export function AgentAppProject(props: Parameters<typeof AgentAppProjectFace>[0]) {
  return AgentAppProjectFace(props);
}
export function ProjectPicker(props: Parameters<typeof ProjectPickerFace>[0]) {
  return ProjectPickerFace(props);
}
export function EffortSlider(props: {
  efforts: { value: string; label: string }[];
  value: string;
  defaultValue?: string;
  onValueChange: (value: string) => void;
  label?: string;
  toggle?: boolean;
  steps?: boolean;
  note?: string;
  warning?: string;
  formatDefault?: (label: string) => string;
  formatReset?: (label: string) => string;
}) {
  const currentLabel = () => props.efforts.find((e) => e.value === props.value)?.label ?? props.efforts[0]?.label ?? "";
  const defaultName = () => props.efforts.find((e) => e.value === props.defaultValue)?.label ?? "";
  return (
    <native.EffortSlider
      efforts={props.efforts}
      value={props.value}
      defaultValue={props.defaultValue}
      label={props.label}
      toggle={props.toggle}
      steps={props.steps}
      note={props.note}
      warning={props.warning}
      defaultLabel={props.formatDefault ? props.formatDefault(currentLabel()) : undefined}
      resetLabel={props.formatReset ? props.formatReset(defaultName()) : undefined}
      onValueChange={(e) => props.onValueChange(e.value)}
    />
  );
}
export function AgentAppPage(props: Parameters<typeof AgentAppPageFace>[0]) {
  return AgentAppPageFace(props);
}
export function AgentAppAreaSidebar(props: Parameters<typeof AgentAppAreaSidebarFace>[0]) {
  return AgentAppAreaSidebarFace(props);
}
export function AgentAppSidebarTitle(props: Parameters<typeof AgentAppSidebarTitleFace>[0]) {
  return AgentAppSidebarTitleFace(props);
}
export function AgentAppRailItem(props: Parameters<typeof AgentAppRailItemFace>[0]) {
  return AgentAppRailItemFace(props);
}
export function AgentAppRailBrand(props: Parameters<typeof AgentAppRailBrandFace>[0]) {
  return AgentAppRailBrandFace(props);
}
export function ComposerContext(props: Parameters<typeof ComposerContextFace>[0]) {
  return ComposerContextFace(props);
}

// AuthPage: wraps string title/description as Text slots and forwards JSX aside.children via
// asideChildren (Rust Content decodes strings/numbers only).
export function AuthPage(
  props: Omit<Native<typeof native.AuthPage>, "title" | "description" | "aside" | "asideChildren"> & {
    title: string | JSX.Element;
    description?: string | JSX.Element;
    aside?: {
      title?: string;
      description?: string;
      children?: JSX.Element;
    };
  },
) {
  const [, rest] = split(props, ["title", "description", "aside"]);
  const titleNode = () => (typeof props.title === "string" ? <BaseText>{props.title}</BaseText> : props.title);
  const descNode = () =>
    props.description === undefined
      ? undefined
      : typeof props.description === "string"
        ? <BaseText>{props.description}</BaseText>
        : props.description;
  const asideObj = () =>
    props.aside === undefined
      ? undefined
      : {
          title: props.aside.title,
          description: props.aside.description,
        };
  return (
    <native.AuthPage
      {...rest}
      title={titleNode()}
      description={descNode()}
      aside={asideObj()}
      asideChildren={props.aside?.children}
    />
  );
}

// Menubar: maps gallery's `label`, `title`/`testID`/`disabled` menu triggers, `onSelect`/`icon`/
// `checked`/`role` items, and `label`-based submenus onto the Rust Menubar parts.
// The native bar owns open-menu switching and its toolbar owns closed focus traversal.
// Give DropdownMenu the JS trigger directly so it crosses just one slot boundary.
export function Menubar(
  props: Native<typeof native.Menubar> & {
    label?: string;
    class?: string;
    testID?: string;
  },
) {
  const [, rest] = split(props, ["label", "accessibilityLabel", "class", "children"]);
  return (
    <native.Menubar
      {...rest}
      accessibilityLabel={props.accessibilityLabel ?? props.label}
      class={`self-start ${props.class ?? ""}`.trim()}
    >
      {props.children}
    </native.Menubar>
  );
}

export function MenubarMenu(
  props: Native<typeof native.MenubarMenu> & {
    disabled?: boolean;
    testID?: string;
  },
) {
  const [, rest] = split(props, ["trigger", "disabled", "testID", "class", "sideOffset", "align"]);
  const popupClass = () =>
    `min-w-36 rounded-lg bg-popover p-1 text-popover-foreground shadow-md ${props.class ?? ""}`.trim();
  return (
    <native.DropdownMenu
      {...rest}
      align={props.align ?? "start"}
      sideOffset={props.sideOffset ?? 8}
      class={popupClass()}
      trigger={
        props.trigger ??
        (props.title !== undefined ? (
          <native.MenubarTrigger testID={props.testID} disabled={props.disabled}>
            {props.title}
          </native.MenubarTrigger>
        ) : undefined)
      }
    />
  );
}

// FilesViewer: agentui's files, whose nodes may be JSX (an icon, a thumbnail, a badge, a caption):
// a node given as JSX goes to Rust as `true` (given, no Rust form) and comes back through
// `renderPart`, the app's `preview` through `renderPreview` (`previews` lists the files it shows
// something for). Events give back the app's own file objects. `expanded` and `columnWidths`
// are a Set and a record here, lists in Rust; `sort: null` is said by `sortControlled`, `count`'s
// folder by `countFolder`. Function labels keep their defaults (Rust cannot call them).
export type FilesViewerFileFace = {
  id: string;
  name: string;
  directory?: boolean;
  children?: readonly FilesViewerFileFace[];
  icon?: JSX.Element | string;
  thumbnail?: JSX.Element | string;
  badge?: JSX.Element | string;
  caption?: JSX.Element | string;
  description?: JSX.Element | string;
  modified?: number;
  size?: number;
  status?: string;
  added?: number;
  removed?: number;
  dimmed?: boolean;
  disabled?: boolean;
};
type FilesSortFace = { by: "name" | "modified" | "size"; descending: boolean };
type FilesViewNameFace = "list" | "grid" | "columns" | "gallery";
const filesParts = ["icon", "thumbnail", "badge", "caption"] as const;
function formatLabels(labels?: Record<string, unknown>) {
  if (!labels) return undefined;
  const names = Object.keys(labels).filter((key) => typeof labels[key] === "function");
  if (!names.length) return undefined;
  return {
    names,
    format(name: string, first: string, second: string) {
      const format = labels[name] as (...args: unknown[]) => string;
      if (name === "position") return format(first, second);
      if (["status", "searchIn", "backTo", "forwardTo", "resizeColumn", "before", "after"].includes(name)) return format(first);
      if (["matches", "page", "pageName", "resultsOf", "time"].includes(name))
        return format(Number(first), second === "" ? undefined : Number(second));
      return format(Number(first));
    },
  };
}

export function FilesViewer(
  props: Omit<
    Native<typeof native.FilesViewer>,
    | "files"
    | "groups"
    | "expanded"
    | "defaultExpanded"
    | "sort"
    | "sortControlled"
    | "defaultSort"
    | "columnWidths"
    | "defaultColumnWidths"
    | "renderPreview"
    | "previews"
    | "renderPart"
    | "fileProps"
    | "fileAttrs"
    | "count"
    | "countFolder"
    | "labels"
    | "frameLabels"
    | "controls"
    | "icon"
    | "menu"
    | "start"
    | "hasBack"
    | "hasForward"
    | "hasAddToChat"
    | "onSelect"
    | "onOpen"
    | "onUp"
    | "onViewChange"
    | "onQueryChange"
    | "onExpandedChange"
    | "onSortChange"
    | "onColumnWidthsChange"
    | "onBack"
    | "onForward"
    | "onAddToChat"
    | "onFilePress"
    | "onFileFocus"
  > & {
    files?: readonly FilesViewerFileFace[];
    groups?: readonly { key: string; label: string; files: readonly FilesViewerFileFace[] }[];
    expanded?: ReadonlySet<string>;
    defaultExpanded?: Iterable<string>;
    sort?: FilesSortFace | null;
    defaultSort?: FilesSortFace | null;
    columnWidths?: Readonly<Record<number, number>>;
    defaultColumnWidths?: Readonly<Record<number, number>>;
    preview?: (file: FilesViewerFileFace) => JSX.Element | null | undefined;
    fileProps?: (file: FilesViewerFileFace) => Record<string, unknown> | undefined;
    count?: "all" | "level" | { folder: string | null };
    labels?: Record<string, unknown>;
    controls?: JSX.Element;
    icon?: JSX.Element;
    menu?: JSX.Element;
    start?: JSX.Element;
    className?: string;
    onSelect?: (file: FilesViewerFileFace) => void;
    onOpen?: (file: FilesViewerFileFace) => void;
    onUp?: () => void;
    onViewChange?: (view: FilesViewNameFace) => void;
    onQueryChange?: (query: string) => void;
    onExpandedChange?: (expanded: ReadonlySet<string>, file: FilesViewerFileFace) => void;
    onSortChange?: (sort: FilesSortFace | null) => void;
    onColumnWidthsChange?: (widths: Readonly<Record<number, number>>) => void;
    onBack?: () => void;
    onForward?: () => void;
    onAddToChat?: () => void;
  },
) {
  const [, rest] = split(props, [
    "files",
    "groups",
    "expanded",
    "defaultExpanded",
    "sort",
    "defaultSort",
    "columnWidths",
    "defaultColumnWidths",
    "preview",
    "fileProps",
    "count",
    "labels",
    "controls",
    "icon",
    "menu",
    "start",
    "className",
    "onSelect",
    "onOpen",
    "onUp",
    "onViewChange",
    "onQueryChange",
    "onExpandedChange",
    "onSortChange",
    "onColumnWidthsChange",
    "onBack",
    "onForward",
    "onAddToChat",
  ]);
  // The app's files by id, to give its own objects back.
  const byId = computed(() => {
    const map = new Map<string, FilesViewerFileFace>();
    const walk = (level: readonly FilesViewerFileFace[] | undefined) => {
      for (const file of level ?? []) {
        map.set(file.id, file);
        walk(file.children);
      }
    };
    walk(props.files);
    for (const group of props.groups ?? []) walk(group.files);
    return map;
  });
  const own = (file: { id: string }) => byId().get(file.id) ?? (file as FilesViewerFileFace);
  const plain = (file: FilesViewerFileFace): Record<string, unknown> => {
    const out: Record<string, unknown> = { ...file };
    for (const part of filesParts) {
      const value = file[part];
      out[part] = value === undefined || value === null ? undefined : typeof value === "string" ? value : true;
    }
    if (typeof file.description !== "string") out.description = undefined;
    if (file.children) out.children = file.children.map(plain);
    return out;
  };
  const widths = (record: Readonly<Record<number, number>> | undefined) =>
    record && Object.entries(record).map(([depth, width]) => ({ depth: Number(depth), width }));
  const strings = () =>
    props.labels &&
    (Object.fromEntries(Object.entries(props.labels).filter(([, v]) => typeof v === "string")) as never);
  const previews = () =>
    props.preview && [...byId().values()].filter((file) => props.preview!(file) != null).map((file) => file.id);
  const fileAttrs = () =>
    props.fileProps &&
    [...byId().values()].flatMap((file) => {
      const a = props.fileProps?.(file);
      if (!a) return [];
      return [
        {
          id: file.id,
          accessibilityLabel: (a.accessibilityLabel ?? a["aria-label"]) as string | undefined,
          accessibilityDescription: (a.accessibilityDescription ?? a["aria-description"]) as string | undefined,
          testID: a.testID as string | undefined,
          hasPress: typeof a.onClick === "function" || typeof a.onPress === "function",
          hasFocus: typeof a.onFocus === "function",
        },
      ];
    });
  const functions = computed(() => formatLabels(props.labels));
  return (
    <native.FilesViewer
      {...rest}
      formatLabels={functions()}
      class={props.className}
      fileAttrs={fileAttrs()}
      files={props.files?.map(plain) as never}
      groups={props.groups?.map((g) => ({ key: g.key, label: g.label, files: g.files.map(plain) })) as never}
      expanded={props.expanded && [...props.expanded]}
      defaultExpanded={props.defaultExpanded ? [...props.defaultExpanded] : undefined}
      sortControlled={props.sort !== undefined}
      sort={props.sort ?? undefined}
      defaultSort={props.defaultSort === undefined ? undefined : (props.defaultSort as never)}
      columnWidths={widths(props.columnWidths)}
      defaultColumnWidths={widths(props.defaultColumnWidths)}
      count={typeof props.count === "object" ? "folder" : props.count}
      countFolder={typeof props.count === "object" ? (props.count.folder ?? undefined) : undefined}
      labels={strings()}
      frameLabels={strings()}
      controls={props.controls}
      icon={props.icon}
      menu={props.menu}
      start={props.start}
      hasBack={props.onBack !== undefined}
      hasForward={props.onForward !== undefined}
      hasAddToChat={props.onAddToChat !== undefined}
      previews={previews()}
      renderPreview={
        props.preview &&
        ((part) => {
          const file = byId().get(part.id);
          return <>{file && props.preview?.(file)}</>;
        })
      }
      renderPart={(part) => {
        const file = byId().get(part.id);
        return <>{file?.[part.part as (typeof filesParts)[number]]}</>;
      }}
      onSelect={(e) => props.onSelect?.(own(e.file))}
      onOpen={(e) => props.onOpen?.(own(e.file))}
      onUp={() => props.onUp?.()}
      onViewChange={(e) => props.onViewChange?.(e.view as FilesViewNameFace)}
      onQueryChange={(e) => props.onQueryChange?.(e.query)}
      onExpandedChange={(e) => props.onExpandedChange?.(new Set(e.expanded), own(e.file))}
      onSortChange={(e) => props.onSortChange?.((e.sort as FilesSortFace | undefined) ?? null)}
      onColumnWidthsChange={(e) =>
        props.onColumnWidthsChange?.(Object.fromEntries(e.widths.map((w) => [w.depth, w.width])))
      }
      onBack={() => props.onBack?.()}
      onForward={() => props.onForward?.()}
      onAddToChat={() => props.onAddToChat?.()}
      onFilePress={(e) => {
        const file = own(e.file);
        const a = props.fileProps?.(file);
        (a?.onClick as ((ev: unknown) => void) | undefined)?.({});
        (a?.onPress as ((ev: unknown) => void) | undefined)?.({});
      }}
      onFileFocus={(e) => {
        const file = own(e.file);
        const a = props.fileProps?.(file);
        (a?.onFocus as ((ev: unknown) => void) | undefined)?.({});
      }}
    />
  );
}

// PdfViewer: agentui's pages, whose content and thumbnail may be JSX: given as JSX they go to
// Rust as `true` and come back through `renderPart`. `labels` holds its words and the frame's;
// function labels are called with the live page and match counts.
export type PdfPageFace = {
  content?: JSX.Element | string;
  thumbnail?: JSX.Element | string;
  width: number;
  height: number;
  text?: string;
};
export function PdfViewer(
  props: Omit<
    Native<typeof native.PdfViewer>,
    "pages" | "labels" | "frameLabels" | "renderPart" | "icon" | "menu" | "hasBack" | "hasAddToChat" | "onLoad"
  > & {
    pages?: readonly PdfPageFace[];
    labels?: Record<string, unknown>;
    icon?: JSX.Element;
    menu?: JSX.Element;
    className?: string;
    onLoad?: () => void;
    onBack?: () => void;
    onAddToChat?: () => void;
  },
) {
  const [, rest] = split(props, ["pages", "labels", "icon", "menu", "className", "onLoad", "onBack", "onAddToChat"]);
  const plain = (part: JSX.Element | string | undefined) =>
    part === undefined || part === null ? undefined : typeof part === "string" ? part : true;
  const strings = () =>
    props.labels &&
    (Object.fromEntries(Object.entries(props.labels).filter(([, v]) => typeof v === "string")) as never);
  const functions = computed(() => formatLabels(props.labels));
  return (
    <native.PdfViewer
      {...rest}
      formatLabels={functions()}
      class={props.className}
      pages={props.pages?.map((page) => ({ ...page, content: plain(page.content), thumbnail: plain(page.thumbnail) })) as never}
      labels={strings()}
      frameLabels={strings()}
      icon={props.icon}
      menu={props.menu}
      hasBack={props.onBack !== undefined}
      hasAddToChat={props.onAddToChat !== undefined}
      renderPart={(part) => {
        const page = props.pages?.[part.index];
        return <>{page?.[part.part as "content" | "thumbnail"]}</>;
      }}
      onLoad={() => props.onLoad?.()}
      onBack={() => props.onBack?.()}
      onAddToChat={() => props.onAddToChat?.()}
    />
  );
}

// MediaGallery: agentui's items, whose title, description, end, actions and transcript may be
// JSX: given as JSX they go as `true` and come back through `renderPart`. A deferred item's
// `onLoadRequest` is a flag and the `LoadRequest` event; `onOpen` is a flag and `Open` gives the
// image's index among the images, the app's own object handed back. The function labels are
// said as templates (`\u0001`, `\u0002`) and per kind. `mediaProps.ref` gets a handle of the
// gallery's methods for its item; `onEnded` and `onTimeUpdate` come from the events. In an
// agent turn, a single image's card reports its width as the TSX library's did.
// The TSX library's `mediaProps.rate` is not agentui's (its media element's own props) and is not
// taken.
type MediaItemFace = TsxMediaItem & {
  mediaProps?: {
    ref?: (handle: { seek: (s: number) => void; play: () => Promise<void>; pause: () => void }) => void;
    onEnded?: () => void;
    onTimeUpdate?: (e: { currentTime: number; duration: number }) => void;
  };
};
const mediaParts = ["title", "description", "end", "actions", "transcript"] as const;
export function MediaGallery(props: {
  items: readonly MediaItemFace[];
  max?: number;
  layout?: "grid" | "flow";
  onOpen?: (image: TsxMediaImage, index: number) => void;
  labels?: Partial<TsxMediaGalleryLabels>;
  testID?: string;
  class?: string;
}) {
  let gallery: native.MediaGalleryRef | undefined;
  const turnMedia = TurnMediaContext();
  const isImage = (i: MediaItemFace) => !i.kind || i.kind === "image";
  const word = (k: string) => (props.labels as Record<string, unknown> | undefined)?.[k];
  const kinds = (k: string) => {
    const f = word(k);
    return typeof f === "function" ? ["image", "video", "audio"].map((kind) => (f as (k: string) => string)(kind)) : undefined;
  };
  const template = (k: string, ...args: string[]) => {
    const f = word(k);
    return typeof f === "function" ? (f as (...a: string[]) => string)(...args) : undefined;
  };
  const strings = () =>
    props.labels &&
    (Object.fromEntries(Object.entries(props.labels).filter(([, v]) => typeof v === "string")) as never);
  const plain = (part: unknown) =>
    part === undefined || part === null || part === false ? undefined : typeof part === "string" ? part : true;
  effect(() => {
    if (!turnMedia) return;
    const item = props.items.length === 1 ? props.items[0] : undefined;
    if (!item || !isImage(item)) return turnMedia.reportWidth(undefined);
    const avail = turnMedia.columnWidth();
    const image = item as TsxMediaImage;
    const w = image.width,
      h = image.height;
    const ratio = w && h ? w / h : image.aspectRatio;
    const shape = ratio ? Math.min(w ?? Infinity, ratio * (ratio < 1 ? 320 : 240)) : 240;
    turnMedia.reportWidth(Math.min(avail, Math.max(160, (avail - 16) / 2), Math.max(160, shape + 26)));
  });
  props.items.forEach((item, at) =>
    item.mediaProps?.ref?.({
      seek: (s) => gallery?.seek(at, s),
      play: async () => gallery?.play(at),
      pause: () => gallery?.pause(at),
    }),
  );
  return (
    <native.MediaGallery
      ref={(r) => {
        gallery = r;
      }}
      testID={props.testID}
      column={turnMedia?.columnWidth() || undefined}
      max={props.max}
      layout={props.layout}
      hasOpen={props.onOpen !== undefined}
      labels={strings()}
      moreTemplate={template("more", "\u0001")}
      positionTemplate={template("position", "\u0001", "\u0002")}
      failedKinds={kinds("failed")}
      loadKinds={kinds("load")}
      items={
        props.items.map((item) => ({
          ...Object.fromEntries(Object.entries(item).filter(([, v]) => typeof v !== "function")),
          mediaProps: undefined,
          hasLoadRequest: item.onLoadRequest !== undefined,
          ...Object.fromEntries(mediaParts.map((p) => [p, plain((item as Record<string, unknown>)[p])])),
        })) as never
      }
      renderPart={(part) => <>{(props.items[part.index] as Record<string, unknown> | undefined)?.[part.part] as JSX.Element}</>}
      onOpen={(e) => {
        const images = props.items.filter(isImage) as TsxMediaImage[];
        props.onOpen?.(images[e.index]!, e.index);
      }}
      onLoadRequest={(e) => props.items[e.index]?.onLoadRequest?.()}
      onEnded={(e) => props.items[e.index]?.mediaProps?.onEnded?.()}
      onTimeUpdate={(e) =>
        props.items[e.index]?.mediaProps?.onTimeUpdate?.({ currentTime: e.currentTime, duration: e.duration })
      }
      answersByMethods
      onImageDecode={(e) => {
        Promise.resolve()
          .then(() => Image.prefetch(e.src))
          .then(
            () => gallery?.imageDecodeDone(e.id),
            () => gallery?.imageDecodeDone(e.id),
          );
      }}
    />
  );
}

export function MenubarItem(
  props: Omit<Native<typeof native.MenubarItem>, "description" | "onPress"> & {
    description?: JSX.Element;
    icon?: native.IconName;
    checked?: boolean;
    role?: "menuitem" | "menuitemcheckbox" | "menuitemradio";
    closeOnSelect?: boolean;
    onSelect?: () => void;
    onPress?: () => void;
  },
) {
  const [, rest] = split(props, [
    "icon",
    "checked",
    "role",
    "closeOnSelect",
    "closeOnClick",
    "onSelect",
    "onPress",
    "description",
    "accessibilityLabel",
    "children",
  ]);
  const close = () => props.closeOnSelect ?? props.closeOnClick ?? true;
  const fire = () => {
    props.onSelect?.();
    props.onPress?.();
  };
  if (props.checked !== undefined) {
    if (props.role === "menuitemradio") {
      return (
        <native.DropdownMenuRadioGroup value={props.checked ? "on" : ""} onValueChange={fire}>
          <native.DropdownMenuRadioItem
            value="on"
            disabled={props.disabled}
            closeOnClick={close()}
            accessibilityLabel={props.accessibilityLabel}
          >
            {props.children}
          </native.DropdownMenuRadioItem>
        </native.DropdownMenuRadioGroup>
      );
    }
    return (
      <native.MenubarCheckboxItem
        checked={props.checked}
        disabled={props.disabled}
        inset={props.inset}
        closeOnClick={close()}
        accessibilityLabel={props.accessibilityLabel}
        onCheckedChange={fire}
      >
        {props.children}
      </native.MenubarCheckboxItem>
    );
  }
  const plain = () => (typeof props.description === "string" ? props.description : undefined);
  return (
    <native.DropdownMenuItem
      {...rest}
      closeOnClick={close()}
      accessibilityLabel={props.accessibilityLabel}
      accessibilityDescription={plain()}
      description={plain() !== undefined ? <BaseText>{plain()}</BaseText> : props.description}
      onPress={fire}
    >
      <If when={props.icon !== undefined}>
        <native.Icon name={props.icon!} />
      </If>
      {props.children}
    </native.DropdownMenuItem>
  );
}

export function MenubarSub(
  props: Native<typeof native.MenubarSub> & {
    label?: string;
    disabled?: boolean;
  },
) {
  const [, rest] = split(props, ["label", "disabled", "children"]);
  if (props.label !== undefined) {
    return (
      <native.MenubarSub {...rest}>
        <native.MenubarSubTrigger text={props.label} disabled={props.disabled} />
        <native.MenubarSubContent>{props.children}</native.MenubarSubContent>
      </native.MenubarSub>
    );
  }
  return <native.MenubarSub {...rest}>{props.children}</native.MenubarSub>;
}

export function MenubarSubTrigger(
  props: Omit<Native<typeof native.MenubarSubTrigger>, "text" | "children"> & { children?: JSX.Element },
) {
  const [, rest] = split(props, ["children"]);
  return <native.MenubarSubTrigger {...rest} text={String(props.children ?? "")} />;
}

// NavigationMenu: supports both agentui's compound children and the gallery's data-driven `items`
// + `onNavigate` props over the Rust NavigationMenu parts and nsh/base Popover (single-placed
// trigger so Toolbar roving focus and leave_bar panel links work cleanly).
type NavMenuLinkData = {
  id: string;
  title: string;
  href: string;
  description?: string;
  disabled?: boolean;
  current?: boolean;
};
type NavMenuEntry = { id: string; title: string; disabled?: boolean; current?: boolean } & (
  | { links: NavMenuLinkData[]; href?: never }
  | { href: string; links?: never }
);
export function NavigationMenu(
  props: Native<typeof native.NavigationMenu> & {
    label?: string;
    items?: NavMenuEntry[];
    onNavigate?: (event: { id: string; href: string }) => void;
  },
) {
  const [, rest] = split(props, ["label", "accessibilityLabel", "items", "onNavigate", "children"]);
  if (props.items === undefined) {
    return (
      <native.NavigationMenu {...rest} accessibilityLabel={props.accessibilityLabel ?? props.label}>
        {props.children}
      </native.NavigationMenu>
    );
  }
  const active = signal<string | null>(null);
  const triggers = new Map<string, ViewRef>();
  const links = new Map<string, ViewRef>();
  let restore: string | null = null;
  let hoverTimer: ReturnType<typeof setTimeout> | undefined;
  const clearHover = () => {
    if (hoverTimer !== undefined) {
      clearTimeout(hoverTimer);
      hoverTimer = undefined;
    }
  };
  const scheduleOpen = (id: string) => {
    clearHover();
    if (active() !== null) {
      active.set(id);
      return;
    }
    hoverTimer = setTimeout(() => {
      hoverTimer = undefined;
      active.set(id);
    }, 50);
  };
  const scheduleClose = (id: string) => {
    clearHover();
    hoverTimer = setTimeout(() => {
      hoverTimer = undefined;
      if (active() === id) active.set(null);
    }, 50);
  };
  const navigate = (id: string, href: string) => {
    clearHover();
    active.set(null);
    props.onNavigate?.({ id, href });
  };
  cleanup(clearHover);
  return (
    <native.NavigationMenu {...rest} accessibilityLabel={props.accessibilityLabel ?? props.label}>
      <BaseToolbar
        accessibilityLabel={props.accessibilityLabel ?? props.label}
        class="self-start flex-row items-center justify-center gap-0"
      >
        {props.items.map((item) =>
          item.links ? (
            <BasePopover
              open={active() === item.id}
              align="start"
              offset={8}
              popupClass="z-50 rounded-(--radius-lg) bg-popover text-popover-foreground p-1 shadow-md outline-none"
              onOpenChange={(event) => {
                clearHover();
                restore = !event.open && event.reason === "cancel" ? item.id : null;
                active.set(event.open ? item.id : null);
              }}
              onClose={() => {
                if (restore === item.id && active() === null) {
                  triggers.get(item.id)?.focus();
                  restore = null;
                }
              }}
              onOpen={() => {
                const first = item.links?.find((link) => !link.disabled);
                if (first) links.get(first.id)?.focus();
              }}
              trigger={
                <native.NavigationMenuTrigger
                  testID={`navigation:${item.id}`}
                  ref={(ref) => triggers.set(item.id, ref)}
                  disabled={item.disabled}
                  onMouseEnter={() => {
                    if (!item.disabled) scheduleOpen(item.id);
                  }}
                  onMouseLeave={() => scheduleClose(item.id)}
                >
                  {item.title}
                </native.NavigationMenuTrigger>
              }
            >
              <View
                role="navigation"
                accessibilityLabel={item.title}
                class="gap-1"
                onMouseEnter={clearHover}
                onMouseLeave={() => scheduleClose(item.id)}
              >
                {item.links.map((link) => (
                  <native.NavigationMenuLink
                    testID={`navigation-link:${link.id}`}
                    ref={(ref) => links.set(link.id, ref)}
                    accessibilityLabel={link.title}
                    href={link.href}
                    openWith="app"
                    disabled={link.disabled}
                    active={link.current}
                    onPress={() => navigate(link.id, link.href)}
                  >
                    <View class="gap-0.5">
                      <BaseText class="font-medium">{link.title}</BaseText>
                      <If when={link.description}>
                        <BaseText class="text-muted-foreground">{link.description}</BaseText>
                      </If>
                    </View>
                  </native.NavigationMenuLink>
                ))}
              </View>
            </BasePopover>
          ) : (
            <native.NavigationMenuLink
              testID={`navigation:${item.id}`}
              href={item.href}
              openWith="app"
              active={item.current}
              disabled={item.disabled}
              onPress={() => navigate(item.id, item.href!)}
            >
              <BaseText class="font-medium">{item.title}</BaseText>
            </native.NavigationMenuLink>
          ),
        )}
      </BaseToolbar>
    </native.NavigationMenu>
  );
}

// Toaster + toast manager bridge: drives the Rust Toaster stack from JS `toast()`,
// `toast.dismiss()`, and `toast.promise()`.
type ToastFaceOptions = {
  id?: string;
  description?: string;
  variant?: "default" | "success" | "info" | "warning" | "error" | "loading";
  timeout?: number;
  action?: JSX.Element;
  closeLabel?: string;
  testID?: string;
};
const toastItems = signal<native.JsToastItem[]>([]);
const toastActions = new Map<string, JSX.Element>();
let toastNextId = 0;

function dismissToastItem(id?: string) {
  if (id === undefined) {
    toastActions.clear();
    toastItems.set([]);
    return;
  }
  toastActions.delete(id);
  toastItems.set(toastItems().filter((item) => item.id !== id));
}

export const toast = Object.assign(
  (title: string, options: ToastFaceOptions = {}) => {
    const id = options.id ?? `toast-${++toastNextId}`;
    if (options.action !== undefined) toastActions.set(id, options.action);
    else toastActions.delete(id);
    const next: native.JsToastItem = {
      id,
      title,
      description: options.description,
      kind: options.variant === "default" ? undefined : options.variant,
      timeout: options.timeout === Infinity ? 0 : options.timeout,
      closeLabel: options.closeLabel,
      testID: options.testID,
      hasAction: options.action !== undefined,
    };
    const current = toastItems();
    const index = current.findIndex((item) => item.id === id);
    toastItems.set(index >= 0 ? [...current.slice(0, index), next, ...current.slice(index + 1)] : [...current, next]);
    return id;
  },
  {
    async promise<T>(
      operation: Promise<T>,
      options: {
        loading: { title: string } & ToastFaceOptions;
        success: ({ title: string } & ToastFaceOptions) | ((value: T) => { title: string } & ToastFaceOptions);
        error: ({ title: string } & ToastFaceOptions) | ((error: unknown) => { title: string } & ToastFaceOptions);
      },
    ): Promise<T> {
      const id = toast(options.loading.title, { ...options.loading, variant: "loading" });
      try {
        const value = await operation;
        const result = typeof options.success === "function" ? options.success(value) : options.success;
        toast(result.title, { ...result, id, variant: result.variant ?? "success" });
        return value;
      } catch (error) {
        const result = typeof options.error === "function" ? options.error(error) : options.error;
        toast(result.title, { ...result, id, variant: result.variant ?? "error" });
        throw error;
      }
    },
    dismiss: dismissToastItem,
  },
);

export function Toaster(
  props: Omit<Native<typeof native.Toaster>, "items" | "renderAction" | "onDismiss">,
) {
  return (
    <native.Toaster
      {...props}
      items={toastItems()}
      renderAction={(id) => toastActions.get(id)!}
      onDismiss={(e) => dismissToastItem(e.id)}
    />
  );
}

// MediaGalleryAction: agentui's icon button, its name the tooltip's.
export function MediaGalleryAction(props: { label: string; onClick?: () => void; onPress?: () => void; disabled?: boolean; children?: JSX.Element }) {
  return (
    <native.MediaGalleryAction label={props.label} disabled={props.disabled} onPress={() => (props.onClick ?? props.onPress)?.()}>
      {props.children}
    </native.MediaGalleryAction>
  );
}

async function replyToCopy(
  selection: { text: Promise<string | undefined>; formats?: Promise<{ html?: string; image?: unknown } | undefined> },
  write: (text: string, html?: string) => void,
  image: (uri: string) => void,
) {
  const formats = selection.formats?.catch(() => undefined);
  const text = await selection.text.catch(() => undefined);
  if (!text) return;
  write(text);
  const rich = await formats;
  if (rich?.html) write(text, rich.html);
  if (rich?.image) {
    const uri = typeof rich.image === "string" ? rich.image : await toDataUri(rich.image as Blob).catch(() => undefined);
    if (uri?.startsWith("data:image/")) image(uri);
  }
}

// BrowserRemotePage: agentui's page of a remote browser. A frame's surface (the app's view,
// agentui's canvas or video) given as JSX goes as `true` with a key per surface and comes back
// through `renderSurface`. The reader's input comes as one object per kind (agentui's union);
// a paste's files as `File`s where the runtime has them. `copySelection`'s promises are awaited
// and written by the page's `writeCopy` (a later copy wins). `shortcut` (a function) is said
// here: a key it takes is not passed on, nor a copy or cut it takes.
type RemoteFace = Omit<TsxBrowserRemote, "frame"> & {
  frame?: { width: number; height: number; src?: string; surface?: JSX.Element; ready?: boolean };
};
export function BrowserRemotePage(props: {
  title: string;
  page?: string;
  host?: string;
  remote: RemoteFace;
  inert?: boolean;
  onInput: (input: TsxBrowserRemoteInput) => void;
  copySelection?: (action: "copy" | "cut") => {
    text: Promise<string | undefined>;
    formats?: Promise<{ html?: string; image?: unknown } | undefined>;
  };
  shortcut?: (event: { key: string; code: string; repeat: boolean; modifiers: Record<string, boolean> }) => boolean;
  labels?: Partial<Record<string, unknown>>;
  class?: string;
  testID?: string;
}) {
  let page: native.BrowserRemotePageRef | undefined;
  const surfaces = new Map<unknown, string>();
  let next = 0;
  const keyOf = (surface: unknown) => {
    if (!surfaces.has(surface)) surfaces.set(surface, String(next++));
    return surfaces.get(surface)!;
  };
  const byKey = () => new Map([...surfaces].map(([s, k]) => [k, s]));
  const strings = () =>
    props.labels &&
    (Object.fromEntries(Object.entries(props.labels).filter(([, v]) => typeof v === "string")) as never);
  const says = () => {
    const f = props.labels?.pageSays;
    return typeof f === "function" ? (f as (h: string) => string)(props.host ?? "") : undefined;
  };
  const taken = (key: string, code: string, repeat: boolean, m: { alt: boolean; ctrl: boolean; meta: boolean; shift: boolean }) =>
    props.shortcut?.({ key, code, repeat, modifiers: { alt: m.alt, shift: m.shift, control: m.ctrl, platform: m.meta } }) ??
    false;
  const remote = () => {
    const frame = props.remote.frame;
    if (frame?.surface !== undefined) {
      const key = keyOf(frame.surface);
      for (const [s, k] of surfaces) if (Number(k) < Number(key) - 1) surfaces.delete(s);
      return { ...props.remote, frame: { ...frame, surface: true, surfaceKey: key } };
    }
    return props.remote;
  };
  return (
    <native.BrowserRemotePage
      ref={(r) => {
        page = r;
      }}
      title={props.title}
      host={props.host ?? ""}
      page={props.page}
      inert={props.inert}
      remote={remote() as never}
      labels={strings()}
      pageSays={says()}
      hasCopySelection={props.copySelection !== undefined}
      renderSurface={(part) => <>{byKey().get(part.key) as JSX.Element}</>}
      onInput={(e) => {
        const input = Object.fromEntries(
          Object.entries(e.input).filter(([, v]) => v !== undefined && v !== null),
        ) as Record<string, unknown>;
        if (input.type === "key" && taken(String(input.key), String(input.code), Boolean(input.repeat), input.modifiers as never))
          return;
        // agentui's dialog answer: { type, accept, text }.
        if (input.type === "dialog") {
          const { type, accept, text } = input;
          return props.onInput((text === undefined ? { type, accept } : { type, accept, text }) as TsxBrowserRemoteInput);
        }
        if (input.type === "paste") {
          const files = (input.files ?? []) as { name: string; type: string; size: number; data: Uint8Array }[];
          input.files = files.map((f) =>
            typeof File === "function" ? new File([f.data as BlobPart], f.name, { type: f.type }) : { name: f.name, type: f.type, size: f.size },
          );
        }
        props.onInput(input as unknown as TsxBrowserRemoteInput);
      }}
      onCopySelection={(e) => {
        const letter = e.action === "cut" ? "x" : "c";
        const mac = true;
        if (taken(letter, letter === "x" ? "KeyX" : "KeyC", false, { alt: false, shift: false, ctrl: !mac, meta: mac })) return;
        const selection = props.copySelection?.(e.action as "copy" | "cut");
        if (!selection) return;
        void replyToCopy(
          selection,
          (text, html) => page?.writeCopy(e.copy, text, html),
          (uri) => page?.writeImage(e.copy, uri),
        );
      }}
    />
  );
}

// BrowserWebPage: agentui's web page on nsh's native WebView, screenshot, or BrowserRemotePage.
// Maps agentui's `error: true` to `failed`, forwards remote surfaces through `renderRemoteSurface`,
// awaits `inspectElement` / `copyRemoteSelection` promises back into the Rust methods, and exposes
// `actionsRef` (`reload`, `back`, `forward`, `stop`).
export type BrowserWebPageFaceContent = {
  type: "web";
  url: string;
  html?: string;
  sandbox?: string;
  allow?: string;
  screenshot?: string;
  remote?: RemoteFace;
  running?: boolean;
  error?: string | true;
  agent?: {
    action?: string;
    cursor?: { x: number; y: number; label?: string };
    target?: { x: number; y: number; width: number; height: number };
  };
  console?: readonly { id: string; level: "error" | "warning" | "info" | "log"; text: string; source?: string; count?: number }[];
  network?: readonly { id: string; method: string; url: string; status?: number; time?: number; size?: number }[];
};
export type BrowserWebPageFaceView = {
  device: "fill" | "laptop" | "tablet" | "phone";
  rotated: boolean;
  dark: boolean;
  picking: boolean;
  console: boolean;
  drawer?: "console" | "network";
};
export function BrowserWebPage(props: {
  title: string;
  page?: string;
  location?: string;
  content: BrowserWebPageFaceContent;
  view?: BrowserWebPageFaceView;
  onViewChange?: (view: BrowserWebPageFaceView) => void;
  inspectElement?: (point: { x: number; y: number }) =>
    | { selector: string; tag?: string; text?: string; box: { x: number; y: number; width: number; height: number } }
    | undefined
    | Promise<
        | { selector: string; tag?: string; text?: string; box: { x: number; y: number; width: number; height: number } }
        | undefined
      >;
  onPickElement?: (
    element: { selector: string; tag?: string; text?: string; box: { x: number; y: number; width: number; height: number } },
    request: string,
    options: { screenshot: boolean },
  ) => void;
  onTakeOver?: () => void;
  onAskAgent?: (message: { id: string; level: "error" | "warning" | "info" | "log"; text: string; source?: string; count?: number }) => void;
  onRefreshNetwork?: () => void;
  onRemoteInput?: (input: TsxBrowserRemoteInput) => void;
  copyRemoteSelection?: (action: "copy" | "cut") => {
    text: Promise<string | undefined>;
    formats?: Promise<{ html?: string; image?: unknown } | undefined>;
  };
  remoteShortcut?: (event: { key: string; code: string; repeat: boolean; modifiers: Record<string, boolean> }) => boolean;
  notRunningActions?: JSX.Element;
  recent?: readonly { address: string; meta?: string }[];
  onOpenAddress?: (address: string) => void;
  onOtherAddress?: () => void;
  onRetry?: () => void;
  onLoaded?: () => void;
  onNavigationChange?: (nav: { url: string; title: string; canGoBack: boolean; canGoForward: boolean; loading: boolean }) => void;
  onStageWidth?: (width: number) => void;
  actionsRef?: (actions: { reload: () => void; back: () => void; forward: () => void; stop: () => void }) => void;
  labels?: Partial<Record<string, unknown>>;
  class?: string;
  testID?: string;
}) {
  let page: native.BrowserWebPageRef | undefined;
  const surfaces = new Map<unknown, string>();
  let nextSurface = 0;
  const keyOf = (surface: unknown) => {
    if (!surfaces.has(surface)) surfaces.set(surface, String(nextSurface++));
    return surfaces.get(surface)!;
  };
  const byKey = () => new Map([...surfaces].map(([s, k]) => [k, s]));
  const host = () => {
    const raw = props.location || props.content.url;
    try {
      return new URL(raw).host || raw;
    } catch {
      return raw;
    }
  };
  const strings = () =>
    props.labels &&
    (Object.fromEntries(
      Object.entries(props.labels).filter(([k, v]) => typeof v === "string" || k === "devices" || k === "requestColumns"),
    ) as never);
  const fnLabel = (key: string, arg: unknown) => {
    const f = props.labels?.[key];
    return typeof f === "function" ? (f as (a: unknown) => string)(arg) : undefined;
  };
  const remotePageSays = () => {
    const r = props.labels?.remote as Record<string, unknown> | undefined;
    const f = r?.pageSays;
    return typeof f === "function" ? (f as (h: string) => string)(host()) : undefined;
  };
  const taken = (key: string, code: string, repeat: boolean, m: { alt: boolean; ctrl: boolean; meta: boolean; shift: boolean }) =>
    props.remoteShortcut?.({
      key,
      code,
      repeat,
      modifiers: { alt: m.alt, shift: m.shift, control: m.ctrl, platform: m.meta },
    }) ?? false;
  const content = () => {
    const c = props.content;
    const remote = (() => {
      if (!c.remote) return undefined;
      const frame = c.remote.frame;
      if (frame?.surface !== undefined) {
        const key = keyOf(frame.surface);
        for (const [s, k] of surfaces) if (Number(k) < Number(key) - 1) surfaces.delete(s);
        return { ...c.remote, frame: { ...frame, surface: true, surfaceKey: key } };
      }
      return c.remote;
    })();
    return {
      url: c.url,
      html: c.html,
      sandbox: c.sandbox,
      allow: c.allow,
      screenshot: c.screenshot,
      remote,
      running: c.running,
      error: typeof c.error === "string" ? c.error : undefined,
      failed: c.error === true,
      agent: c.agent,
      console: c.console ? [...c.console] : undefined,
      network: c.network ? [...c.network] : undefined,
    };
  };
  const defaultView: BrowserWebPageFaceView = {
    device: "fill",
    rotated: false,
    dark: false,
    picking: false,
    console: false,
  };
  return (
    <native.BrowserWebPage
      ref={(r) => {
        page = r;
        if (r) {
          props.actionsRef?.({
            reload: () => r.reload(),
            back: () => r.goBack(),
            forward: () => r.goForward(),
            stop: () => r.stopLoading(),
          });
        }
      }}
      testID={props.testID}
      class={props.class}
      title={props.title}
      page={props.page}
      location={props.location}
      content={content() as never}
      view={(props.view ?? defaultView) as never}
      labels={strings()}
      nothingRunningLabel={fnLabel("nothingRunning", host())}
      loadFailedLabel={fnLabel("loadFailed", host())}
      consoleTitle={fnLabel("console", 0)}
      remotePageSays={remotePageSays()}
      hasPick={props.onPickElement !== undefined}
      hasInspect={props.inspectElement !== undefined}
      hasTakeOver={props.onTakeOver !== undefined}
      hasAskAgent={props.onAskAgent !== undefined}
      hasRefreshNetwork={props.onRefreshNetwork !== undefined}
      hasCopyRemoteSelection={props.copyRemoteSelection !== undefined}
      hasOpenAddress={props.onOpenAddress !== undefined}
      hasOtherAddress={props.onOtherAddress !== undefined}
      hasRetry={props.onRetry !== undefined}
      recent={props.recent ? [...props.recent] : []}
      notRunningActions={props.notRunningActions}
      renderRemoteSurface={(part) => <>{byKey().get(part.key) as JSX.Element}</>}
      onViewChange={(e) => props.onViewChange?.(e.view as BrowserWebPageFaceView)}
      onPickElement={(e) => props.onPickElement?.(e.element as never, e.request, e.options)}
      onInspectRequest={(e) => {
        if (!props.inspectElement) return;
        void Promise.resolve(props.inspectElement({ x: e.x, y: e.y }))
          .then((el) => page?.resolveInspect(e.ticket, el as never))
          .catch(() => page?.resolveInspect(e.ticket, undefined));
      }}
      onTakeOver={() => props.onTakeOver?.()}
      onAskAgent={(e) => props.onAskAgent?.(e.message as never)}
      onRefreshNetwork={() => props.onRefreshNetwork?.()}
      onOpenAddress={(e) => props.onOpenAddress?.(e.address)}
      onOtherAddress={() => props.onOtherAddress?.()}
      onRetry={() => props.onRetry?.()}
      onLoaded={() => props.onLoaded?.()}
      onNavigationChange={(e) =>
        props.onNavigationChange?.({
          url: e.url,
          title: e.title,
          canGoBack: e.canGoBack,
          canGoForward: e.canGoForward,
          loading: e.loading,
        })
      }
      onStageWidth={(e) => props.onStageWidth?.(e.width)}
      onRemoteInput={(e) => {
        const input = Object.fromEntries(
          Object.entries(e.input).filter(([, v]) => v !== undefined && v !== null),
        ) as Record<string, unknown>;
        if (input.type === "key" && taken(String(input.key), String(input.code), Boolean(input.repeat), input.modifiers as never))
          return;
        if (input.type === "dialog") {
          const { type, accept, text } = input;
          return props.onRemoteInput?.((text === undefined ? { type, accept } : { type, accept, text }) as TsxBrowserRemoteInput);
        }
        if (input.type === "paste") {
          const files = (input.files ?? []) as { name: string; type: string; size: number; data: Uint8Array }[];
          input.files = files.map((f) =>
            typeof File === "function" ? new File([f.data as BlobPart], f.name, { type: f.type }) : { name: f.name, type: f.type, size: f.size },
          );
        }
        props.onRemoteInput?.(input as unknown as TsxBrowserRemoteInput);
      }}
      onCopyRemoteSelection={(e) => {
        const letter = e.action === "cut" ? "x" : "c";
        const mac = true;
        if (taken(letter, letter === "x" ? "KeyX" : "KeyC", false, { alt: false, shift: false, ctrl: !mac, meta: mac })) return;
        const selection = props.copyRemoteSelection?.(e.action as "copy" | "cut");
        if (!selection) return;
        void replyToCopy(
          selection,
          (text, html) => page?.writeCopy(e.copy, text, html),
          (uri) => page?.writeImage(e.copy, uri),
        );
      }}
    />
  );
}

let nextBrowserBar = 0;

// Browser: agentui's tabbed multi-pane workspace on the Rust Browser + BrowserTabBar.
// Preserves original caller BrowserPage and ViewerFile objects across state changes,
// maps flat TSX BrowserContent variants to Rust's typed sub-structs, stashes JSX slots
// (custom elements, previews, pageActions, pageMenu, notRunningActions, PDF pages, remote
// surfaces) for renderPart / renderRemoteSurface, and supports renderTabBar via BrowserTabBar.
export function Browser(
  props: TsxBrowserProps & {
    inspectElement?: (
      page: TsxBrowserPage,
      point: { x: number; y: number },
    ) => unknown;
    pageMenu?: (page: TsxBrowserPage) => JSX.Element;
    recent?: readonly { address: string; meta?: string }[];
    remoteShortcut?: (event: { key: string; code: string; repeat: boolean; modifiers: Record<string, boolean> }) => boolean;
  },
) {
  let browserRef: native.BrowserRef | undefined;
  const pagesById = new Map<string, TsxBrowserPage>();
  const filesByKey = new Map<string, unknown>();
  const partNodes = new Map<string, JSX.Element>();
  const remoteSurfaces = new Map<unknown, string>();
  const surfaceByKey = new Map<string, JSX.Element>();
  const startActions = new Map<string, () => void>();
  const terminalOutputs = new Map<string, string>();
  const terminalHandles = new Map<string, { text: () => Promise<string> }>();
  const stripAnsi = (s: string) => s.replace(/\u001b\[[0-9;?]*[ -/]*[@-~]/g, "");
  let surfaceSeq = 0;

  const surfaceKey = (surface: unknown) => {
    let key = remoteSurfaces.get(surface);
    if (!key) {
      key = `rs-${++surfaceSeq}`;
      remoteSurfaces.set(surface, key);
    }
    surfaceByKey.set(key, surface as JSX.Element);
    return key;
  };

  const toNativeFile = (file: Record<string, unknown>): Record<string, unknown> => {
    const path = String(file.path ?? file.id ?? "");
    filesByKey.set(path, file);
    const rawChildren = file.children as Record<string, unknown>[] | undefined;
    const isDir = rawChildren !== undefined || file.directory === true;
    return {
      name: String(file.name ?? ""),
      path,
      children: isDir ? (rawChildren ?? []).map(toNativeFile) : undefined,
      size: typeof file.size === "number" ? file.size : undefined,
      modified: typeof file.modified === "number" ? file.modified : undefined,
      status: typeof file.status === "string" ? file.status : undefined,
      description: typeof file.description === "string" ? file.description : undefined,
      disabled: Boolean(file.disabled),
      added: typeof file.added === "number" ? file.added : undefined,
      removed: typeof file.removed === "number" ? file.removed : undefined,
      dimmed: Boolean(file.dimmed),
    };
  };

  const toNativeDetails = (details?: readonly unknown[]) =>
    (details ?? []).filter((d): d is string => typeof d === "string");

  const toNativeContent = (page: TsxBrowserPage, c: TsxBrowserContent): Record<string, unknown> => {
    const anyC = c as Record<string, unknown>;
    switch (c.type) {
      case "web": {
        const remote = anyC.remote as RemoteFace | undefined;
        let nativeRemote: Record<string, unknown> | undefined;
        if (remote) {
          const frame = remote.frame;
          nativeRemote = {
            ...remote,
            frame: frame
              ? {
                  ...frame,
                  surface: frame.surface !== undefined,
                  surfaceKey: frame.surface !== undefined ? surfaceKey(frame.surface) : undefined,
                }
              : undefined,
          };
        }
        return {
          type: "web",
          web: {
            url: c.url,
            html: c.html,
            sandbox: anyC.sandbox,
            allow: anyC.allow,
            screenshot: c.screenshot,
            remote: nativeRemote,
            running: c.running,
            error: typeof c.error === "string" ? c.error : undefined,
            failed: c.error === true,
            agent: c.agent,
            console: c.console ? [...c.console] : undefined,
            network: c.network ? [...c.network] : undefined,
          },
        };
      }
      case "image":
        return {
          type: "image",
          image: {
            src: c.src,
            alt: c.alt ?? page.title,
            width: c.width,
            height: c.height,
            versions: anyC.versions,
            when: anyC.when,
            markable: Boolean(c.markable),
            marks: anyC.marks,
            highlight: anyC.highlight,
            details: toNativeDetails(c.details),
            download: typeof c.download === "string" ? c.download : undefined,
          },
        };
      case "video":
      case "audio":
        return {
          type: c.type,
          media: {
            src: c.src,
            poster: c.poster,
            heading: typeof anyC.heading === "string" ? anyC.heading : undefined,
            description: typeof anyC.description === "string" ? anyC.description : undefined,
            peaks: c.peaks ? [...c.peaks] : undefined,
            transcript: c.transcript ? [...c.transcript] : undefined,
            details: toNativeDetails(c.details),
            download: typeof c.download === "string" ? c.download : undefined,
          },
        };
      case "pdf": {
        const pages = c.pages?.map((pg, idx) => {
          if (pg.content !== undefined && typeof pg.content !== "string") {
            partNodes.set(`pdf:${page.id}:${idx}:content`, pg.content as JSX.Element);
          }
          if (pg.thumbnail !== undefined && typeof pg.thumbnail !== "string") {
            partNodes.set(`pdf:${page.id}:${idx}:thumbnail`, pg.thumbnail as JSX.Element);
          }
          return {
            width: pg.width,
            height: pg.height,
            text: pg.text,
            content: typeof pg.content === "string" ? pg.content : undefined,
            thumbnail: typeof pg.thumbnail === "string" ? pg.thumbnail : undefined,
          };
        });
        return {
          type: "pdf",
          pdf: {
            src: c.src,
            pages,
            pageCount: c.pageCount,
            details: toNativeDetails(c.details),
            download: typeof c.download === "string" ? c.download : undefined,
          },
        };
      }
      case "table": {
        const cols = c.columns?.map((col) => (typeof col === "string" ? { name: col } : col));
        return {
          type: "table",
          table: {
            csv: anyC.csv,
            separator: anyC.separator,
            columns: cols,
            rows: c.rows ? c.rows.map((r) => [...r]) : undefined,
            totalRows: c.totalRows,
            details: toNativeDetails(c.details),
            download: typeof c.download === "string" ? c.download : undefined,
          },
        };
      }
      case "code":
        return {
          type: "code",
          code: {
            code: c.code,
            language: c.language,
            defaultFormatted: anyC.defaultFormatted,
          },
        };
      case "diff": {
        const isText = typeof c.diff === "string";
        let actionsKey: string | undefined;
        if (anyC.actions !== undefined) {
          actionsKey = page.id;
          partNodes.set(`diff-actions:${page.id}`, anyC.actions as JSX.Element);
        }
        return {
          type: "diff",
          diff: {
            diffText: isText ? c.diff : undefined,
            diffFiles: isText ? undefined : [...(c.diff as readonly unknown[])],
            actionsKey,
            status: typeof anyC.status === "string" ? anyC.status : undefined,
            numbers: anyC.numbers,
          },
        };
      }
      case "terminal": {
        terminalOutputs.set(page.id, c.output);
        if (props.terminalRef) {
          let handle = terminalHandles.get(page.id);
          if (!handle) {
            const id = page.id;
            handle = { text: () => Promise.resolve(stripAnsi(terminalOutputs.get(id) ?? "")) };
            terminalHandles.set(id, handle);
            props.terminalRef(page, handle as never);
          }
        }
        return {
          type: "terminal",
          terminal: {
            output: c.output,
            live: c.live,
            status: typeof c.status === "string" ? c.status : undefined,
            sessions: c.sessions ? [...c.sessions] : undefined,
          },
        };
      }
      case "files":
        return {
          type: "files",
          files: {
            files: (c.files as readonly Record<string, unknown>[]).map(toNativeFile),
            view: c.view,
            details: toNativeDetails(c.details),
          },
        };
      case "custom": {
        const key = page.id;
        partNodes.set(`custom:${key}`, c.element);
        return { type: "custom", customKey: key };
      }
      case "start":
        return { type: "start" };
    }
  };

  const toNativePage = (page: TsxBrowserPage): Record<string, unknown> => {
    pagesById.set(page.id, page);
    let previewKey: string | undefined;
    if (page.preview !== undefined) {
      previewKey = page.id;
      partNodes.set(`preview:${previewKey}`, page.preview);
    }
    let iconKey: string | undefined;
    const pageIcon = (page as { icon?: JSX.Element }).icon;
    if (pageIcon !== undefined) {
      iconKey = page.id;
      partNodes.set(`icon:${iconKey}`, pageIcon);
    }
    if (props.pageActions) {
      partNodes.set(`page-actions:${page.id}`, props.pageActions(page));
    }
    if (props.pageMenu) {
      partNodes.set(`page-menu:${page.id}`, props.pageMenu(page));
    }
    const nra = props.notRunningActions ?? props.web?.notRunningActions;
    if (nra !== undefined) {
      partNodes.set(
        `not-running:${page.id}`,
        typeof nra === "function" ? (nra as (p: TsxBrowserPage) => JSX.Element)(page) : (nra as JSX.Element),
      );
    }
    let location = page.location;
    if (!location && page.content.type === "files" && page.content.path?.length) {
      location = [...page.content.path.map((s) => s.label), page.title].join("/");
    }
    return {
      id: page.id,
      title: page.title,
      location,
      count: page.count,
      iconKey,
      previewKey,
      content: toNativeContent(page, page.content),
      toolbar: page.toolbar,
    };
  };

  const toNativeState = (state: TsxBrowserState) => ({
    tabs: state.tabs.map((tab) => ({
      id: tab.id,
      pages: tab.pages.map(toNativePage),
      index: tab.index,
      pane: tab.pane,
      pinned: Boolean(tab.pinned),
    })),
    active: state.active ?? undefined,
    panes: state.panes?.map((pn) => ({ id: pn.id, active: pn.active ?? undefined })),
  });

  const fromNativeState = (raw: {
    tabs: { id: string; pages: { id: string; title: string; location?: string; content: { type: string; web?: { url: string } } }[]; index: number; pane?: string; pinned: boolean }[];
    active?: string;
    panes?: { id: string; active?: string }[];
  }): TsxBrowserState => ({
    tabs: raw.tabs.map((t) => ({
      id: t.id,
      index: t.index,
      ...(t.pane !== undefined ? { pane: t.pane } : {}),
      ...(t.pinned ? { pinned: true } : {}),
      pages: t.pages.map((pg) => {
        const existing = pagesById.get(pg.id);
        if (existing) return existing;
        const fresh: TsxBrowserPage =
          pg.content.type === "start"
            ? { id: pg.id, title: pg.title, content: { type: "start" } }
            : {
                id: pg.id,
                title: pg.title,
                location: pg.location,
                content: { type: "web", url: pg.content.web?.url ?? pg.location ?? "" },
              };
        pagesById.set(pg.id, fresh);
        return fresh;
      }),
    })),
    active: raw.active ?? null,
    ...(raw.panes ? { panes: raw.panes.map((pn) => ({ id: pn.id, active: pn.active ?? null })) } : {}),
  });

  const toNativeStart = () => {
    if (!props.start) return undefined;
    startActions.clear();
    return {
      actions: (props.start.actions ?? []).map((a) => {
        startActions.set(a.id, a.onSelect);
        let iconKey: string | undefined;
        const actionIcon = (a as { icon?: JSX.Element }).icon;
        if (actionIcon !== undefined) {
          iconKey = a.id;
          partNodes.set(`start-action:${iconKey}`, actionIcon);
        }
        return { id: a.id, label: a.label, shortcut: a.shortcut, iconKey };
      }),
      suggested: (props.start.suggested ?? []).map((s) => ({ page: toNativePage(s.page) })),
      recent: (props.start.recent ?? []).map((r) => ({
        page: toNativePage(r.page),
        description: r.description,
        time: r.time,
      })),
    };
  };

  const nativeState = computed(() => toNativeState(props.browser.state()));
  const nativeStart = computed(toNativeStart);
  const hasPdfParts = computed(() =>
    props.browser
      .state()
      .tabs.some((t) => t.pages.some((p) => p.content.type === "pdf" && (p.content.pages?.length ?? 0) > 0)),
  );
  const hasDownloadCallback = computed(() =>
    props.browser
      .state()
      .tabs.some((t) => t.pages.some((p) => typeof p.content.download === "function")),
  );

  const inspectFn = () => props.inspectElement ?? props.web?.inspectElement;
  const pickFn = () => props.onPickElement ?? props.web?.onPickElement;
  const takeOverFn = () => props.onTakeOver ?? props.web?.onTakeOver;
  const askAgentFn = () => props.onAskAgent ?? props.web?.onAskAgent;
  const refreshNetFn = () => props.onRefreshNetwork ?? props.web?.onRefreshNetwork;
  const remoteInFn = () => props.onRemoteInput ?? props.web?.onRemoteInput;
  const copySelFn = () => props.copyRemoteSelection ?? props.web?.copyRemoteSelection;
  const webViewChangeFn = () => props.onWebViewChange ?? props.web?.onWebViewChange;
  const recentList = () => [...(props.recent ?? props.web?.recent ?? [])];
  const remoteShortcutFn = () => props.remoteShortcut ?? props.web?.remoteShortcut;
  const takenShortcut = (
    key: string,
    code: string,
    repeat: boolean,
    m: { alt: boolean; ctrl: boolean; meta: boolean; shift: boolean },
  ) => {
    const fn = remoteShortcutFn();
    return fn
      ? Boolean(
          fn({
            key,
            code,
            repeat,
            modifiers: { alt: m.alt, shift: m.shift, control: m.ctrl, platform: m.meta },
          } as never),
        )
      : false;
  };

  const renderPart = (key: string) => <>{partNodes.get(key) ?? null}</>;

  const lookupPage = (pg: { id: string }): TsxBrowserPage =>
    pagesById.get(pg.id) ?? ({ id: pg.id, title: pg.id, content: { type: "start" } } as TsxBrowserPage);

  // External tab bar host (`renderTabBar`): renders live Rust BrowserTabBar in caller host.
  const externalBarId = props.renderTabBar ? `browser-bar-${++nextBrowserBar}` : undefined;
  const externalPane = computed(() => {
    const st = nativeState();
    return {
      id: st.panes?.[0]?.id ?? "browser-pane",
      tabs: st.tabs,
      active: st.active,
    };
  });
  const externalTabBar = () => (
    <native.BrowserTabBar
      externalBarId={externalBarId}
      pane={externalPane() as never}
      panes={[externalPane() as never]}
      number={1}
      stacked={false}
      hasNewTab={props.start !== undefined}
      appearance={props.tabAppearance ?? "line"}
      actions={props.actions}
      renderPart={renderPart}
      onSelectTab={(e) => props.browser.select(e.tab)}
      onCloseTab={(e) => props.browser.close(e.tab)}
      onNewTab={() => {
        const cur = props.browser.state();
        const ids = new Set(cur.tabs.flatMap((t) => t.pages.map((p) => p.id)));
        let n = 1;
        while (ids.has(`browser-start-${n}`)) n++;
        props.browser.open({ id: `browser-start-${n}`, title: "New tab", content: { type: "start" } });
      }}
    />
  );

  const renderedExternal = props.renderTabBar ? props.renderTabBar(externalTabBar) : null;

  const nativeBrowser = (
    <native.Browser
      ref={(r) => {
        browserRef = r;
      }}
      class={props.class}
      state={nativeState() as never}
      docking={Boolean(props.docking)}
      externalBarId={externalBarId}
      hideTabBar={Boolean(props.renderTabBar)}
      tabAppearance={props.tabAppearance ?? "line"}
      start={nativeStart() as never}
      recent={recentList()}
      hasResolveAddress={props.resolveAddress !== undefined}
      hasAddToChat={props.onAddToChat !== undefined}
      hasDownload={hasDownloadCallback()}
      hasOpenFile={props.onOpenFile !== undefined}
      hasMarkImage={props.onMarkImage !== undefined}
      hasNewTerminal={props.onNewTerminal !== undefined}
      hasStopTerminal={props.onStopTerminal !== undefined}
      hasClearTerminal={props.onClearTerminal !== undefined}
      hasPick={pickFn() !== undefined}
      hasInspect={inspectFn() !== undefined}
      hasTakeOver={takeOverFn() !== undefined}
      hasAskAgent={askAgentFn() !== undefined}
      hasRefreshNetwork={refreshNetFn() !== undefined}
      hasCopyRemoteSelection={copySelFn() !== undefined}
      hasPageActions={props.pageActions !== undefined}
      hasPageMenu={props.pageMenu !== undefined}
      hasNotRunningActions={(props.notRunningActions ?? props.web?.notRunningActions) !== undefined}
      hasPdfParts={hasPdfParts()}
      actions={props.actions}
      renderPart={renderPart}
      renderRemoteSurface={(part) => <>{surfaceByKey.get(part.key) ?? null}</>}
      onStateChange={(e) => {
        props.browser.replaceState(fromNativeState(e.state as never));
      }}
      onAddressSubmit={(e) => {
        const next = props.resolveAddress?.(e.address);
        if (!next) return;
        if (e.tab) props.browser.navigate(next, e.tab);
        else props.browser.open(next);
      }}
      onReload={(e) => props.onReload?.(lookupPage(e.page))}
      onWebViewChange={(e) => {
        const fn = webViewChangeFn();
        if (!fn) return;
        if (props.onWebViewChange) props.onWebViewChange(lookupPage(e.page), e.view as never);
        else props.web?.onWebViewChange?.(e.view as never);
      }}
      onAddToChat={(e) => {
        if (!props.onAddToChat) return;
        const pg = lookupPage(e.page);
        if (!e.part) return props.onAddToChat(pg, undefined);
        if (e.part.cell) return props.onAddToChat(pg, { cell: e.part.cell as never });
        if (e.part.session) return props.onAddToChat(pg, { session: e.part.session as never });
        if (e.part.file) {
          const orig = filesByKey.get(e.part.file.path) ?? e.part.file;
          return props.onAddToChat(pg, { file: orig as never });
        }
        props.onAddToChat(pg, undefined);
      }}
      onDownload={(e) => {
        const pg = lookupPage(e.page);
        if (typeof pg.content.download === "function") pg.content.download();
      }}
      onOpenFile={(e) => {
        const orig = filesByKey.get(e.file.path) ?? { ...e.file, id: e.file.path };
        props.onOpenFile?.(orig as never, { newTab: e.newTab });
      }}
      onMarkImage={(e) => {
        void props.onMarkImage?.(lookupPage(e.page), e.marks as never, e.size as never);
      }}
      onNewTerminal={(e) => props.onNewTerminal?.(lookupPage(e.page))}
      onStopTerminal={(e) => props.onStopTerminal?.(lookupPage(e.page), e.session as never)}
      onClearTerminal={(e) => props.onClearTerminal?.(lookupPage(e.page), e.session as never)}
      onStartAction={(e) => startActions.get(e.id)?.()}
      onPickElement={(e) => {
        const pg = lookupPage(e.page);
        if (props.onPickElement) props.onPickElement(pg, e.element as never, e.request, e.options);
        else props.web?.onPickElement?.(e.element as never, e.request, e.options);
      }}
      onInspectRequest={(e) => {
        const fn = inspectFn();
        if (!fn) return;
        const pg = lookupPage(e.page);
        const result = props.inspectElement
          ? props.inspectElement(pg, { x: e.x, y: e.y })
          : props.web?.inspectElement?.({ x: e.x, y: e.y });
        void Promise.resolve(result)
          .then((el) => browserRef?.resolveInspect(e.page.id, e.ticket, el as never))
          .catch(() => browserRef?.resolveInspect(e.page.id, e.ticket, undefined));
      }}
      onTakeOver={(e) => {
        if (props.onTakeOver) props.onTakeOver(lookupPage(e.page));
        else props.web?.onTakeOver?.();
      }}
      onAskAgent={(e) => {
        if (props.onAskAgent) props.onAskAgent(lookupPage(e.page), e.message as never);
        else props.web?.onAskAgent?.(e.message as never);
      }}
      onRefreshNetwork={(e) => {
        if (props.onRefreshNetwork) props.onRefreshNetwork(lookupPage(e.page));
        else props.web?.onRefreshNetwork?.();
      }}
      onRemoteInput={(e) => {
        const input = Object.fromEntries(
          Object.entries(e.input).filter(([, v]) => v !== undefined && v !== null),
        ) as Record<string, unknown>;
        if (input.type === "key" && takenShortcut(String(input.key), String(input.code), Boolean(input.repeat), input.modifiers as never))
          return;
        const emit = (v: TsxBrowserRemoteInput) => {
          if (props.onRemoteInput) props.onRemoteInput(lookupPage(e.page), v);
          else props.web?.onRemoteInput?.(v);
        };
        if (input.type === "dialog") {
          const { type, accept, text } = input;
          return emit((text === undefined ? { type, accept } : { type, accept, text }) as TsxBrowserRemoteInput);
        }
        if (input.type === "paste") {
          const files = (input.files ?? []) as { name: string; type: string; size: number; data: Uint8Array }[];
          input.files = files.map((f) =>
            typeof File === "function"
              ? new File([f.data as BlobPart], f.name, { type: f.type })
              : { name: f.name, type: f.type, size: f.size },
          );
        }
        emit(input as unknown as TsxBrowserRemoteInput);
      }}
      onCopyRemoteSelection={(e) => {
        const letter = e.action === "cut" ? "x" : "c";
        if (takenShortcut(letter, letter === "x" ? "KeyX" : "KeyC", false, { alt: false, shift: false, ctrl: false, meta: true }))
          return;
        const pg = lookupPage(e.page);
        const selection = props.copyRemoteSelection
          ? props.copyRemoteSelection(pg, e.action as "copy" | "cut")
          : props.web?.copyRemoteSelection?.(e.action as "copy" | "cut");
        if (!selection) return;
        void replyToCopy(
          selection,
          (text, html) => browserRef?.writeCopy(e.page.id, e.copy, text, html),
          (uri) => browserRef?.writeImage(e.page.id, e.copy, uri),
        );
      }}
      onLoaded={() => props.web?.onLoaded?.()}
    />
  );

  if (props.renderTabBar) {
    return (
      <View class={`flex-1 min-h-0 ${props.class ?? ""}`} testID="browser">
        {renderedExternal}
        {nativeBrowser}
      </View>
    );
  }
  return nativeBrowser;
}

// --- wp-conv conversation faces ---

export function AgentEvent(
  props: Omit<
    Native<typeof native.AgentEvent>,
    "icon" | "source" | "title" | "time" | "meta" | "iconSlot" | "sourceSlot" | "titleSlot" | "timeSlot" | "metaSlot" | "onOpenChange"
  > & {
    icon?: native.IconName | JSX.Element;
    source?: JSX.Element;
    title: JSX.Element;
    time?: JSX.Element;
    meta?: JSX.Element;
    details?: JSX.Element;
    onOpenChange?: (open: boolean) => void;
  },
) {
  const [, rest] = split(props, ["icon", "source", "title", "time", "meta", "details", "onOpenChange", "children"]);
  const detailText = () => {
    const details = props.details ?? props.children;
    return props.detailsText ?? (typeof details === "string" ? details : undefined);
  };
  return (
    <native.AgentEvent
      {...rest}
      detailsText={detailText()}
      icon={typeof props.icon === "string" ? (props.icon as native.IconName) : undefined}
      iconSlot={props.icon !== undefined && typeof props.icon !== "string" ? props.icon : undefined}
      source={typeof props.source === "string" ? props.source : undefined}
      sourceSlot={props.source !== undefined && typeof props.source !== "string" ? props.source : undefined}
      title={typeof props.title === "string" ? props.title : ""}
      titleSlot={typeof props.title === "string" ? undefined : props.title}
      time={typeof props.time === "string" ? props.time : undefined}
      timeSlot={props.time !== undefined && typeof props.time !== "string" ? props.time : undefined}
      meta={typeof props.meta === "string" ? props.meta : undefined}
      metaSlot={props.meta !== undefined && typeof props.meta !== "string" ? props.meta : undefined}
      onOpenChange={props.onOpenChange ? (e) => props.onOpenChange?.(e.open) : undefined}
    >
      {props.details ?? props.children}
    </native.AgentEvent>
  );
}

export function TodoList(
  props: Omit<Native<typeof native.TodoList>, "labels" | "doneLabel"> & {
    labels?: {
      done?: (done: number, total: number) => string;
      status?: Partial<{ pending: string; running: string; done: string }>;
    };
  },
) {
  const [, rest] = split(props, ["labels"]);
  const doneLabel = () => {
    const fn = props.labels?.done;
    if (!fn) return undefined;
    const items = props.items ?? [];
    const done = items.filter((i) => i.status === "done").length;
    return fn(done, items.length);
  };
  const nativeLabels = () =>
    props.labels?.status ? { status: props.labels.status as NonNullable<Native<typeof native.TodoList>["labels"]>["status"] } : undefined;
  return <native.TodoList {...rest} labels={nativeLabels()} doneLabel={doneLabel()} />;
}

export function MessageDivider(
  props: Native<typeof native.MessageDivider> & {
    icon?: native.IconName;
    action?: JSX.Element;
  },
) {
  const [, rest] = split(props, ["icon", "action", "children"]);
  return (
    <native.MessageDivider {...rest}>
      <If when={props.icon}>
        <native.Icon
          testID={props.testID ? `${props.testID}:icon` : undefined}
          name={props.icon!}
          class="size-3 shrink-0"
        />
      </If>
      {props.children}
      {props.action}
    </native.MessageDivider>
  );
}

export function Fact(
  props: Omit<Native<typeof native.Fact>, "label"> & {
    label?: JSX.Element;
  },
) {
  const [, rest] = split(props, ["label"]);
  const labelSlot = () =>
    props.label === undefined || props.label === null
      ? undefined
      : typeof props.label === "string" || typeof props.label === "number"
        ? <BaseText>{String(props.label)}</BaseText>
        : props.label;
  return <native.Fact {...rest} label={labelSlot()} />;
}

export function AspectRatioIcon(
  props: Omit<Native<typeof native.AspectRatioIcon>, "ratio"> & {
    ratio?: string | number;
  },
) {
  const [, rest] = split(props, ["ratio"]);
  return <native.AspectRatioIcon {...rest} ratio={props.ratio == null ? undefined : String(props.ratio)} />;
}

// --- UI faces ---

export function IconButton(
  props: Omit<Native<typeof native.IconButton>, "hideTooltip"> & { tooltip?: JSX.Element | string | null },
) {
  const [own, rest] = split(props, ["tooltip"]);
  const hasExplicitTooltip = own.tooltip !== undefined;
  return (
    <native.IconButton
      {...rest}
      hideTooltip={hasExplicitTooltip}
      tooltip={own.tooltip === "" ? null : (own.tooltip as JSX.Element)}
    />
  );
}

export function Toast(props: Omit<Native<typeof native.Toast>, "dismissible">) {
  return <native.Toast {...props} dismissible={props.onDismissRequest !== undefined} />;
}

type ChartConfigEntry = { label?: string; color?: string; tone?: string; light?: string; dark?: string; icon?: () => JSX.Element };
type ChartConfigRecord = Record<string, ChartConfigEntry>;
type ChartSeriesItem = { key: string; label?: string; color?: string; light?: string; dark?: string };
const chartFaceConfig = context<() => ChartConfigRecord>(() => ({}));

function normalizeChartConfig(config: ChartSeriesItem[] | ChartConfigRecord | undefined): {
  list: ChartSeriesItem[];
  record: ChartConfigRecord;
} {
  if (!config) return { list: [], record: {} };
  if (Array.isArray(config)) {
    const record: ChartConfigRecord = {};
    for (const item of config) record[item.key] = item;
    return { list: config, record };
  }
  const list: ChartSeriesItem[] = Object.entries(config).map(([key, entry]) => ({
    key,
    label: entry.label,
    color: entry.color ?? entry.tone,
    light: entry.light,
    dark: entry.dark,
  }));
  return { list, record: config };
}

export function ChartContainer(
  props: Omit<Native<typeof native.ChartContainer>, "config"> & {
    config?: ChartSeriesItem[] | ChartConfigRecord;
    label?: string;
    class?: string;
  },
) {
  const [own, rest] = split(props, ["config", "label", "class", "children"]);
  const normalized = computed(() => normalizeChartConfig(own.config));
  const isPortStyle = () => own.label !== undefined;
  return (
    <chartFaceConfig.Provider value={() => normalized().record}>
      <native.ChartContainer
        {...rest}
        config={normalized().list}
        role={isPortStyle() ? "group" : rest.role}
        accessibilityLabel={own.label ?? rest.accessibilityLabel}
        class={isPortStyle() ? `flex-col aspect-auto gap-3 ${own.class ?? ""}` : own.class}
      >
        {own.children}
      </native.ChartContainer>
    </chartFaceConfig.Provider>
  );
}

type ChartEntry = { [field: string]: unknown; type?: string; key?: string; dataKey?: string; name?: string; color?: string; payload?: Record<string, unknown> };
type TooltipEntry = ChartEntry & { value: number };

function chartKey(config: ChartConfigRecord, item: ChartEntry, key: string) {
  const candidate = typeof item[key] === "string" ? item[key] : item.payload?.[key];
  return typeof candidate === "string" && Object.hasOwn(config, candidate) ? candidate : key;
}

export function ChartLegendContent(
  props: Omit<Native<typeof native.ChartLegendContent>, "payload" | "renderIcon" | "iconKeys"> & {
    payload?: readonly ChartEntry[];
    nameKey?: string;
  },
) {
  const [, rest] = split(props, ["payload", "nameKey"]);
  const config = chartFaceConfig();
  const series = () => props.payload?.filter((item) => item.type !== "none").map((item) => {
    const key = chartKey(config(), item, props.nameKey ?? item.dataKey ?? item.key ?? "value");
    const entry = config()[key];
    return { key, label: entry?.label, color: item.color ?? entry?.color ?? entry?.tone,
      light: item.color ? undefined : entry?.light, dark: item.color ? undefined : entry?.dark };
  });
  return <native.ChartLegendContent {...rest} payload={series()}
    iconKeys={Object.keys(config()).filter((key) => !!config()[key]?.icon)}
    renderIcon={(key) => <>{config()[key]?.icon?.()}</>} />;
}

export function ChartTooltipContent(
  props: Omit<Native<typeof native.ChartTooltipContent>, "payload" | "label" | "renderItem" | "renderIcon" | "iconKeys"> & {
    payload?: readonly TooltipEntry[];
    label?: string;
    labelKey?: string;
    nameKey?: string;
    locale?: string;
    labelFormatter?: (label: string, payload: readonly TooltipEntry[]) => string;
    formatter?: (value: number, name: string, item: TooltipEntry, index: number, payload?: Record<string, unknown>) => string | JSX.Element;
  },
) {
  const [, rest] = split(props, ["label", "payload", "labelKey", "nameKey", "locale", "labelFormatter", "formatter"]);
  const config = chartFaceConfig();
  const title = () => {
    const first = props.payload?.[0];
    if (!first || props.hideLabel) return undefined;
    const key = chartKey(config(), first, props.labelKey ?? first.dataKey ?? first.key ?? first.name ?? "value");
    const label = !props.labelKey && props.label !== undefined
      ? config()[props.label]?.label ?? props.label
      : config()[key]?.label;
    return props.labelFormatter?.(label ?? "", props.payload ?? []) ?? label;
  };
  const rows = computed(() => props.payload?.filter((item) => item.type !== "none") ?? []);
  const numbers = computed(() => new Intl.NumberFormat(props.locale));
  const items = () => rows().map((item) => {
    const key = chartKey(config(), item, props.nameKey ?? item.name ?? item.dataKey ?? item.key ?? "value");
    return { key, name: item.name, value: item.value, color: item.color, formatted: numbers().format(item.value) };
  });
  const renderItem = (index: number) => {
    const item = rows()[index];
    if (!item?.name) return <></>;
    const result = props.formatter?.(item.value, item.name, item, index, item.payload);
    return typeof result === "string" ? <native.Text size="xs">{result}</native.Text> : <>{result}</>;
  };
  return <native.ChartTooltipContent {...rest} label={title()} payload={items()}
    iconKeys={Object.keys(config()).filter((key) => !!config()[key]?.icon)}
    renderIcon={(key) => <>{config()[key]?.icon?.()}</>}
    renderItem={props.formatter ? renderItem : undefined} />;
}

export function ChartPlot<T extends object>(
  props: Omit<Native<typeof native.ChartPlot>, "data"> & {
    data: T[];
    valueFormatter?: (value: number | string, key: string) => string;
    labelFormatter?: (row: T) => string;
  },
) {
  const [own, rest] = split(props, ["valueFormatter", "labelFormatter", "onHoverChange", "accessibilityValue", "tooltipContent"]);
  const config = chartFaceConfig();
  const hovered = signal<number | null>(null);
  const useCustomFormat = () => own.valueFormatter !== undefined || own.labelFormatter !== undefined;
  const row = () => (hovered() === null ? undefined : props.data[hovered()!]);
  const label = () =>
    row() ? (own.labelFormatter?.(row()!) ?? String((props.labelKey ? (row() as Record<string, unknown>)[props.labelKey] : "") ?? "")) : "";
  const payload = () => {
    const current = row() as Record<string, unknown> | undefined;
    if (!current) return [];
    const keys = props.categoryKey ? [String(current[props.categoryKey])] : (props.series ?? Object.keys(config()));
    return keys.flatMap((key) => {
      const value = current[props.categoryKey ? (props.valueKey ?? "value") : key];
      return (typeof value === "number" && Number.isFinite(value)) || typeof value === "string" ? [{ key, value }] : [];
    });
  };
  const valueText = () =>
    [
      label(),
      ...payload().map(
        (item) =>
          `${config()[item.key]?.label ?? item.key}: ${own.valueFormatter?.(item.value, item.key) ?? item.value}`,
      ),
    ]
      .filter(Boolean)
      .join(", ");
  return (
    <native.ChartPlot
      {...(rest as Native<typeof native.ChartPlot>)}
      accessibilityValue={
        own.accessibilityValue ?? (useCustomFormat() ? { text: valueText() } : undefined)
      }
      onHoverChange={(e) => {
        hovered.set(e.index);
        own.onHoverChange?.(e);
      }}
      tooltipContent={
        own.tooltipContent ??
        (useCustomFormat() ? (
          <If when={row() !== undefined && payload().length > 0}>
            <View class="min-w-32 gap-2 rounded-(--radius-lg) border border-border/50 bg-background px-3 py-2">
              <If when={!!label()}>
                <native.Text size="xs" weight="medium">
                  {label()}
                </native.Text>
              </If>
              <Each of={payload()}>
                {(item) => (
                  <View class="flex-row items-center gap-2">
                    <native.Text size="xs" tone="muted" class="flex-1">
                      {config()[item().key]?.label ?? item().key}
                    </native.Text>
                    <native.Text size="xs" mono weight="medium">
                      {own.valueFormatter?.(item().value, item().key) ??
                        (typeof item().value === "number" ? item().value.toLocaleString() : String(item().value))}
                    </native.Text>
                  </View>
                )}
              </Each>
            </View>
          </If>
        ) : undefined)
      }
    />
  );
}

export function Button(
  props: Native<typeof native.Button> & {
    icon?: Native<typeof native.Icon>["name"];
    iconFilled?: boolean;
    iconEnd?: Native<typeof native.Icon>["name"];
    loading?: boolean;
    showSpinner?: boolean;
    iconTone?: Native<typeof native.Icon>["tone"];
    weight?: "normal" | "medium";
    shortcut?: string;
    class?: string;
  },
) {
  const hasExtra =
    props.icon !== undefined ||
    props.iconEnd !== undefined ||
    props.loading !== undefined ||
    props.showSpinner !== undefined ||
    props.shortcut !== undefined ||
    props.weight !== undefined;
  if (!hasExtra) return <native.Button {...props} />;
  const [own, rest] = split(props, [
    "icon",
    "iconFilled",
    "iconEnd",
    "loading",
    "showSpinner",
    "iconTone",
    "weight",
    "shortcut",
    "disabled",
    "busy",
    "accessibilityLabel",
    "children",
  ]);
  const iconSize = () => (props.size === "xs" ? "xs" : props.size === "sm" ? "sm" : "md") as Native<typeof native.Icon>["size"];
  const textSize = () => (props.size === "xs" ? "xs" : props.size === "sm" ? "2sm" : "sm") as Native<typeof native.Text>["size"];
  return (
    <native.Button
      {...rest}
      disabled={!!own.disabled || !!own.loading}
      busy={own.busy ?? !!own.loading}
      accessibilityLabel={own.accessibilityLabel ?? (own.shortcut && typeof own.children === "string" ? own.children : undefined)}
    >
      <If when={own.loading || own.showSpinner}>
        <Spinner size={iconSize()} tone={own.iconTone} />
      </If>
      <If when={!own.loading && !own.showSpinner && own.icon}>
        <native.Icon name={own.icon!} dataIcon="inline-start" size={iconSize()} tone={own.iconTone} filled={own.iconFilled} />
      </If>
      <If when={typeof own.children === "string" || typeof own.children === "number"} else={own.children}>
        <native.Text size={textSize()} weight={own.weight ?? "medium"} tone="inherit" class="min-w-0 shrink line-clamp-1">
          {String(own.children)}
        </native.Text>
      </If>
      <If when={own.shortcut}>
        <native.Text size="xs" weight="medium" tone="inherit" class="opacity-60">
          {own.shortcut}
        </native.Text>
      </If>
      <If when={own.iconEnd}>
        <native.Icon name={own.iconEnd!} dataIcon="inline-end" size={iconSize()} tone={own.iconTone} />
      </If>
    </native.Button>
  );
}

export function Spinner(props: {
  size?: Native<typeof native.Icon>["size"];
  tone?: Native<typeof native.Icon>["tone"];
  label?: string;
  accessibilityLabel?: string;
  testID?: string;
  class?: string;
}) {
  if (props.size === undefined && props.tone === undefined && props.label === undefined) {
    return (
      <native.Spinner
        testID={props.testID}
        class={props.class}
        accessibilityLabel={props.accessibilityLabel}
      />
    );
  }
  return (
    <View
      testID={props.testID}
      role="progressbar"
      accessibilityLabel={props.accessibilityLabel ?? props.label ?? "Loading"}
      class={`animate-spin ${props.class ?? ""}`}
    >
      <native.Icon name="Loading03" size={props.size} tone={props.tone} />
    </View>
  );
}

export function Alert(
  props: Omit<Native<typeof native.Alert>, "role"> & {
    role?: Native<typeof native.Alert>["role"] | "status";
    icon?: Native<typeof native.Icon>["name"];
    action?: JSX.Element;
    stacked?: boolean;
    class?: string;
  },
) {
  const [own, rest] = split(props, ["icon", "action", "stacked", "children", "role"]);
  const role = (): Native<typeof native.Alert>["role"] => (own.role === "status" ? "group" : own.role);
  if (own.icon === undefined && own.action === undefined && !own.stacked) {
    return (
      <native.Alert {...rest} role={role()}>
        {own.children}
      </native.Alert>
    );
  }
  const iconTone = () =>
    (props.variant === "default" || !props.variant ? "default" : props.variant) as Native<typeof native.Icon>["tone"];
  return (
    <native.Alert {...rest} role={role()}>
      <If when={own.icon}>
        <native.Icon name={own.icon!} tone={iconTone()} />
      </If>
      {own.children}
      {own.action}
    </native.Alert>
  );
}

export function AccordionItem(
  props: Native<typeof native.AccordionItem> & { bordered?: boolean; last?: boolean; class?: string },
) {
  const [own, rest] = split(props, ["bordered", "last", "class"]);
  return (
    <native.AccordionItem
      {...rest}
      class={[own.bordered ? "border border-border rounded-(--radius-lg) px-3" : "", own.last ? "border-b-0" : "", own.class ?? ""]
        .filter(Boolean)
        .join(" ")}
    />
  );
}

export function AvatarGroupCount(
  props: Native<typeof native.AvatarGroupCount> & { size?: "default" | "sm" | "lg"; label?: string },
) {
  const [own, rest] = split(props, ["size", "label", "accessibilityLabel"]);
  return <native.AvatarGroupCount {...rest} accessibilityLabel={own.accessibilityLabel ?? own.label} />;
}

export function BreadcrumbLink(
  props: Native<typeof native.BreadcrumbLink> & {
    openWith?: BaseLinkProps["openWith"];
    onOpen?: BaseLinkProps["onOpen"];
  },
) {
  const [own, rest] = split(props, ["openWith", "onOpen"]);
  if (own.openWith === undefined && own.onOpen === undefined) {
    return <native.BreadcrumbLink {...rest} />;
  }
  return (
    <BaseLink
      href={props.href}
      openWith={own.openWith}
      onOpen={own.onOpen}
      onPress={props.onPress}
      disabled={props.disabled}
      testID={props.testID ?? undefined}
      accessibilityLabel={props.accessibilityLabel}
      class={`text-muted-foreground hover:text-foreground ${props.class ?? ""}`}
    >
      <If when={typeof props.children === "string" || typeof props.children === "number"} else={props.children}>
        <native.Text tone="inherit">{String(props.children)}</native.Text>
      </If>
    </BaseLink>
  );
}

export function MarkerIcon(
  props: Native<typeof native.MarkerIcon> & { name?: Native<typeof native.Icon>["name"] },
) {
  const [own, rest] = split(props, ["name", "children"]);
  return (
    <native.MarkerIcon {...rest}>
      <If when={own.name !== undefined} else={own.children}>
        <native.Icon name={own.name!} />
      </If>
    </native.MarkerIcon>
  );
}

export function Pagination(
  props: Native<typeof native.Pagination> & { labels?: { previous?: string; next?: string } },
) {
  const [own, rest] = split(props, ["labels", "previousText", "nextText"]);
  return (
    <native.Pagination
      {...rest}
      previousText={own.previousText ?? own.labels?.previous}
      nextText={own.nextText ?? own.labels?.next}
    />
  );
}

export function ScrollArea(props: Native<typeof native.ScrollArea> & { contentClass?: string }) {
  const [own, rest] = split(props, ["contentClass", "children"]);
  return (
    <native.ScrollArea {...rest}>
      <If when={own.contentClass !== undefined} else={own.children}>
        <View class={own.contentClass}>{own.children}</View>
      </If>
    </native.ScrollArea>
  );
}

export function TableRow(props: Native<typeof native.TableRow> & { selected?: boolean; last?: boolean; class?: string }) {
  const [own, rest] = split(props, ["selected", "last", "class"]);
  return (
    <native.TableRow
      {...rest}
      class={[own.selected ? "bg-muted/50" : "", own.last ? "border-b-0" : "", own.class ?? ""].filter(Boolean).join(" ")}
    />
  );
}

export function TraceIcon(
  props: Native<typeof native.TraceIcon> & { name?: Native<typeof native.Icon>["name"] },
) {
  const [own, rest] = split(props, ["name", "children"]);
  return (
    <native.TraceIcon {...rest}>
      <If when={own.name !== undefined} else={own.children}>
        <native.Icon name={own.name!} />
      </If>
    </native.TraceIcon>
  );
}

export function TraceCollapsible(props: Native<typeof native.TraceCollapsible> & { content?: JSX.Element }) {
  const [own, rest] = split(props, ["content", "children"]);
  return (
    <native.TraceCollapsible {...rest}>
      {own.children}
      {own.content}
    </native.TraceCollapsible>
  );
}

export function TraceCollapsibleTrigger(
  props: Native<typeof native.TraceCollapsibleTrigger> & { label?: string },
) {
  const [own, rest] = split(props, ["label", "accessibilityLabel"]);
  return <native.TraceCollapsibleTrigger {...rest} accessibilityLabel={own.accessibilityLabel ?? own.label} />;
}

export function TraceLine(props: Native<typeof native.TraceLine> & { accessibilityState?: { busy?: boolean } }) {
  return (
    <native.TraceLine
      {...props}
      accessibilityState={props.accessibilityState ?? { busy: props.status === "running" }}
    />
  );
}

export function Input(
  props: Native<typeof native.Input> & { onChange?: (e: { value: string }) => void },
) {
  const [own, rest] = split(props, ["onChange", "onValueChange"]);
  return (
    <native.Input
      {...rest}
      onValueChange={
        own.onChange || own.onValueChange
          ? (e) => {
              own.onValueChange?.(e);
              own.onChange?.(e);
            }
          : undefined
      }
    />
  );
}

export function Checkbox(
  props: Native<typeof native.Checkbox> & { onChange?: (e: { checked: boolean }) => void },
) {
  const [own, rest] = split(props, ["onChange", "onCheckedChange"]);
  return (
    <native.Checkbox
      {...rest}
      onCheckedChange={
        own.onChange || own.onCheckedChange
          ? (e) => {
              own.onCheckedChange?.(e);
              own.onChange?.(e);
            }
          : undefined
      }
    />
  );
}

// Port-only Card extensions (spacing, media, scrollable, maxHeight, label, bordered, edgeToEdge).
const cardSpacingClasses = {
  sm: { root: "gap-3 py-3", inset: "px-3", footer: "p-3 -mb-3", headerBottom: "pb-3" },
  default: { root: "gap-4 py-4", inset: "px-4", footer: "p-4 -mb-4", headerBottom: "pb-4" },
  comfortable: { root: "gap-6 py-6", inset: "px-6", footer: "p-6 -mb-6", headerBottom: "pb-6" },
  spacious: { root: "gap-8 py-8", inset: "px-8", footer: "p-8 -mb-8", headerBottom: "pb-8" },
} as const;
type CardSpaceKey = keyof typeof cardSpacingClasses;
const cardFaceCtx = context<
  (() => { port: boolean; spacing: CardSpaceKey; size: "default" | "sm"; markPort: () => void }) | undefined
>(undefined);

export function Card(
  props: Native<typeof native.Card> & {
    spacing?: "default" | "comfortable" | "spacious";
    media?: JSX.Element;
    scrollable?: boolean;
    maxHeight?: number;
    label?: string;
    class?: string;
  },
) {
  const childPort = signal(false);
  const port = () =>
    childPort() ||
    props.spacing !== undefined ||
    props.media !== undefined ||
    props.scrollable !== undefined ||
    props.maxHeight !== undefined ||
    props.label !== undefined;
  const [own, rest] = split(props, ["spacing", "media", "scrollable", "maxHeight", "label", "class", "children"]);
  const spaceKey = (): CardSpaceKey =>
    own.spacing && own.spacing !== "default" ? own.spacing : props.size === "sm" ? "sm" : "default";
  const baseCard = "bg-card border border-foreground/10 rounded-(--radius-xl) overflow-hidden";
  return (
    <cardFaceCtx.Provider
      value={() => ({ port: port(), spacing: spaceKey(), size: props.size ?? "default", markPort: () => childPort.set(true) })}
    >
      <If
        when={port()}
        else={
          <native.Card {...rest} class={own.class}>
            {own.children}
          </native.Card>
        }
      >
        <If
          when={own.scrollable}
          else={
            <View
              testID={props.testID}
              class={`${baseCard} ${cardSpacingClasses[spaceKey()].root} ${own.media ? "pt-0" : ""} ${own.class ?? ""}`}
            >
              {own.media}
              {own.children}
            </View>
          }
        >
          <Scroll
            testID={props.testID}
            focusable
            accessibilityLabel={own.label}
            class={`${baseCard} ${own.class ?? ""}`}
            style={{ maxHeight: own.maxHeight }}
          >
            <View class={`${cardSpacingClasses[spaceKey()].root} ${own.media ? "pt-0" : ""}`}>
              {own.media}
              {own.children}
            </View>
          </Scroll>
        </If>
      </If>
    </cardFaceCtx.Provider>
  );
}

export function CardHeader(
  props: Native<typeof native.CardHeader> & { action?: JSX.Element; bordered?: boolean; class?: string },
) {
  const ctx = cardFaceCtx();
  if (props.bordered || props.action !== undefined) ctx?.().markPort();
  const [own, rest] = split(props, ["action", "bordered", "class", "children"]);
  if (!ctx?.().port && !own.bordered && own.action === undefined) {
    return (
      <native.CardHeader {...rest} class={own.class}>
        {own.children}
      </native.CardHeader>
    );
  }
  const sp = () => cardSpacingClasses[ctx?.().spacing ?? "default"];
  return (
    <View
      testID={props.testID}
      class={`flex-row items-start gap-1 ${sp().inset} ${own.bordered ? `border-b border-border ${sp().headerBottom}` : ""} ${own.class ?? ""}`}
    >
      <View class="flex-1 gap-1">{own.children}</View>
      {own.action}
    </View>
  );
}

export function CardTitle(props: Native<typeof native.CardTitle> & { class?: string }) {
  const ctx = cardFaceCtx();
  if (!ctx?.().port) return <native.CardTitle {...props} />;
  return (
    <native.Text testID={props.testID} size={ctx().size === "sm" ? "sm" : "base"} weight="medium" class={props.class}>
      {props.children}
    </native.Text>
  );
}

export function CardDescription(props: Native<typeof native.CardDescription> & { class?: string }) {
  const ctx = cardFaceCtx();
  if (!ctx?.().port) return <native.CardDescription {...props} />;
  return (
    <native.Text testID={props.testID} tone="muted" class={props.class}>
      {props.children}
    </native.Text>
  );
}

export function CardAction(props: Native<typeof native.CardAction> & { class?: string }) {
  const ctx = cardFaceCtx();
  if (!ctx?.().port) return <native.CardAction {...props} />;
  return (
    <View testID={props.testID} class={`self-start ${props.class ?? ""}`}>
      {props.children}
    </View>
  );
}

export function CardContent(props: Native<typeof native.CardContent> & { edgeToEdge?: boolean; class?: string }) {
  const ctx = cardFaceCtx();
  if (props.edgeToEdge) ctx?.().markPort();
  const [own, rest] = split(props, ["edgeToEdge", "class", "children"]);
  if (!ctx?.().port && !own.edgeToEdge) {
    return (
      <native.CardContent {...rest} class={own.class}>
        {own.children}
      </native.CardContent>
    );
  }
  const sp = () => cardSpacingClasses[ctx?.().spacing ?? "default"];
  return (
    <View testID={props.testID} class={`${own.edgeToEdge ? "" : sp().inset} ${own.class ?? ""}`}>
      {own.children}
    </View>
  );
}

export function CardFooter(props: Native<typeof native.CardFooter> & { class?: string }) {
  const ctx = cardFaceCtx();
  if (!ctx?.().port) return <native.CardFooter {...props} />;
  const sp = () => cardSpacingClasses[ctx().spacing];
  return (
    <View
      testID={props.testID}
      class={`flex-row items-center border-t border-border bg-muted/50 ${sp().footer} ${props.class ?? ""}`}
    >
      {props.children}
    </View>
  );
}

// Port-only Combobox presentations ("popup" and "inline"), composing Rust Popover, Button, Icon, Text, and nsh/base Input.
export function Combobox(
  props: Native<typeof native.Combobox> & {
    presentation?: "popup" | "inline";
    searchLabel?: string;
    listLabel?: string;
    indicator?: "checkbox" | "check";
    labels?: { empty?: string; clear?: string };
    onCancel?: () => void;
    class?: string;
  },
) {
  if (!props.presentation) {
    const [own, rest] = split(props, ["labels", "onCancel"]);
    return <native.Combobox {...rest} empty={rest.empty ?? own.labels?.empty} />;
  }
  const ownValue = signal<string[]>(props.defaultValue ? [...props.defaultValue] : []);
  const ownQuery = signal(props.defaultQuery ?? "");
  const ownOpen = signal(props.defaultOpen ?? false);
  const focused = signal(false);
  const highlighted = signal(-1);
  const optionRefs = new Map<string, ViewRef>();
  let input: InputRef | undefined;
  let trigger: ViewRef | undefined;
  const selected = () => (props.value ? [...props.value] : ownValue());
  const query = () => props.query ?? ownQuery();
  const opened = () => props.presentation === "inline" || (props.open ?? ownOpen());
  const setOpen = (open: boolean, reason: OpenChangeReason = "inputChange") => {
    ownOpen.set(open);
    props.onOpenChange?.({ open, reason } as never);
  };
  const setQuery = (value: string) => {
    ownQuery.set(value);
    highlighted.set(-1);
    props.onQueryChange?.({ query: value } as never);
  };
  const setValue = (value: string[]) => {
    ownValue.set(value);
    props.onChange?.({ value } as never);
  };
  const items = () => (props.items ?? []) as { value: string; title: string; group?: string; disabled?: boolean }[];
  const shown = () => items().filter((item) => item.title.toLowerCase().includes(query().trim().toLowerCase()));
  const choose = (value: string) => {
    const item = items().find((it) => it.value === value);
    if (!item || item.disabled || props.disabled) return;
    setValue(
      props.multiple
        ? selected().includes(value)
          ? selected().filter((v) => v !== value)
          : [...selected(), value]
        : [value],
    );
    if (props.presentation !== "inline") setQuery("");
    if (!props.multiple) {
      setOpen(false, "select");
      trigger?.focus();
    } else input?.focus();
  };
  const move = (delta: number) => {
    if (!opened()) setOpen(true);
    const list = shown();
    if (!list.length) return;
    let at = highlighted();
    for (let tries = 0; tries < list.length; tries++) {
      at = (at + delta + list.length) % list.length;
      if (!list[at]?.disabled) {
        highlighted.set(at);
        break;
      }
    }
  };
  effect(() => {
    if (!focused() || props.disabled) return;
    return keymap.bind(
      {
        down: () => move(1),
        up: () => move(-1),
        enter: () => {
          const item = shown()[highlighted()] ?? shown().find((it) => !it.disabled);
          if (item) choose(item.value);
        },
        escape: () => {
          setOpen(false, "cancel");
          props.onCancel?.();
        },
        ...(!query() && props.multiple && selected().length
          ? { backspace: () => setValue(selected().slice(0, -1)) }
          : {}),
      },
      { when: "always", overFocused: true },
    );
  });
  const search = () => (
    <BaseInput
      ref={(ref) => {
        input = ref;
      }}
      role="combobox"
      testID={props.inputTestID ?? undefined}
      accessibilityLabel={props.searchLabel ?? props.accessibilityLabel ?? undefined}
      accessibilityActiveDescendant={optionRefs.get(shown()[highlighted()]?.value ?? "")}
      accessibilityState={{ expanded: opened(), invalid: props.invalid }}
      disabled={props.disabled}
      value={query()}
      placeholder={props.placeholder ?? "Search"}
      class="flex-1 min-w-0 h-8 px-2 text-foreground placeholder:text-muted-foreground text-(length:--text-sm) leading-(--leading-sm)"
      onFocus={() => {
        focused.set(true);
        if (props.presentation !== "popup") setOpen(true);
      }}
      onBlur={() => focused.set(false)}
      onChange={(event) => {
        setQuery(event.value);
        if (!opened()) setOpen(true);
      }}
    />
  );
  const list = () => (
    <Scroll
      class="max-h-64"
      role="listbox"
      accessibilityLabel={props.listLabel ?? props.accessibilityLabel ?? undefined}
    >
      <Each of={[...new Set(shown().map((item) => item.group ?? ""))]}>
        {(group) => (
          <View role="group" accessibilityLabel={group() || undefined} class="gap-1">
            <If when={group()}>
              <native.Text size="xs" tone="muted" class="px-2 py-1">
                {group()}
              </native.Text>
            </If>
            <Each of={shown().filter((item) => (item.group ?? "") === group())}>
              {(item) => (
                <View
                  ref={(ref) => {
                    optionRefs.set(item().value, ref);
                  }}
                  onMouseEnter={() => highlighted.set(shown().findIndex((v) => v.value === item().value))}
                  role="option"
                  accessibilityLabel={item().title}
                  accessibilityState={{ selected: selected().includes(item().value), disabled: item().disabled }}
                  class={`h-8 flex-row items-center gap-2 px-2 rounded-(--radius-md) hover:bg-accent ${shown()[highlighted()]?.value === item().value ? "bg-accent" : ""}`}
                  onPress={() => choose(item().value)}
                >
                  <If when={props.indicator === "checkbox"}>
                    <View
                      testID={`combobox-check:${item().value}`}
                      accessibilityElementsHidden
                      class={`size-4 border border-field rounded-(--radius-sm) items-center justify-center ${selected().includes(item().value) ? "bg-primary border-primary" : ""}`}
                    >
                      <If when={selected().includes(item().value)}>
                        <native.Icon name="Tick02" tone="primary-foreground" size="sm" />
                      </If>
                    </View>
                  </If>
                  <native.Text size="sm">{item().title}</native.Text>
                </View>
              )}
            </Each>
          </View>
        )}
      </Each>
      <If when={!shown().length}>
        <native.Text class="p-3" tone="muted">
          {props.labels?.empty ?? "No results found"}
        </native.Text>
      </If>
    </Scroll>
  );
  if (props.presentation === "inline") {
    return (
      <View class={`gap-2 ${props.class ?? ""}`} testID={props.testID}>
        <View class="flex-row flex-wrap items-center gap-1 border border-field rounded-(--radius-lg) p-1">{search()}</View>
        {list()}
      </View>
    );
  }
  return (
    <Popover
      open={opened()}
      onOpenChange={(event) => setOpen(event.open)}
      class="w-80 p-1 gap-1"
      testID={props.testID ?? undefined}
      initialFocus={() => input}
      trigger={
        <BaseButton
          ref={(ref) => {
            trigger = ref;
          }}
          role="combobox"
          accessibilityLabel={props.accessibilityLabel}
          disabled={props.disabled}
          class="flex-row items-center justify-between shrink-0 h-8 gap-2 px-3 rounded-(--radius-lg) border border-border bg-background hover:bg-muted dark:bg-transparent focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 disabled:opacity-50 w-64"
        >
          <native.Text size="sm" weight="medium" class="min-w-0 shrink line-clamp-1">
            {selected()
              .map((value) => items().find((it) => it.value === value)?.title ?? value)
              .join(", ") ||
              props.placeholder ||
              "Choose"}
          </native.Text>
        </BaseButton>
      }
    >
      <View class="flex-row items-center bg-muted rounded-(--radius-md) px-2 h-8">
        <native.Icon name="Search01" size="sm" />
        {search()}
      </View>
      {list()}
    </Popover>
  );
}

// Port-only Textarea submitBehavior / onSubmit with IME guard.
export function Textarea(
  props: Native<typeof native.Textarea> &
    Pick<BaseInputProps, "submitBehavior" | "onSubmit" | "onCompositionChange"> & { class?: string },
) {
  if (props.submitBehavior === undefined && props.onSubmit === undefined) {
    return <native.Textarea {...props} />;
  }
  const [own, rest] = split(props, ["class", "invalid", "onSubmit", "onCompositionChange"]);
  let composing = false;
  return (
    <BaseInput
      {...(rest as BaseInputProps)}
      multiline
      accessibilityState={{ invalid: own.invalid }}
      onCompositionChange={(event) => {
        composing = event.composing;
        own.onCompositionChange?.(event);
      }}
      onSubmit={(event) => {
        if (!composing) own.onSubmit?.(event);
      }}
      class={`border border-field bg-transparent text-foreground placeholder:text-muted-foreground focus:border-ring focus:ring-3 focus:ring-ring/50 disabled:opacity-50 text-(length:--text-sm) leading-(--leading-sm) min-h-16 px-3 py-2 rounded-(--radius-lg) ${own.invalid ? "border-destructive ring-3 ring-destructive/20" : ""} ${own.class ?? ""}`}
    />
  );
}

// Attachment faces: preserve port-only state/progress defaults, tile hover/focus action visibility,
// and AttachmentTrigger focus-on-press + openWith/onOpen, backed by Rust Icon/Spinner/Text/IconButton.
type AttachmentFaceState = {
  variant?: "default" | "tile" | "filled";
  state?: "idle" | "uploading" | "processing" | "error" | "done";
  size?: "default" | "sm" | "xs";
  orientation?: "horizontal" | "vertical";
  progress?: number | null;
  labels?: Partial<{
    idle: string;
    uploading: string;
    processing: string;
    error: string;
    done: string;
    progress: (percent: number) => string;
  }>;
};
const attachmentDefaults = {
  idle: "Ready to upload",
  uploading: "Uploading",
  processing: "Processing document",
  error: "Upload failed. Try again.",
  done: "Uploaded",
  progress: (percent: number) => `Uploading · ${percent}%`,
};
const attachmentTitleShimmer = `
struct Uniforms { band: vec4f, duration: f32 }
fn shade(uv: vec2f) -> vec4f {
  let content = sample_content(uv);
  let center = fract(nsh.time / uniforms.duration) * 2.0 - 0.5;
  let strength = 1.0 - smoothstep(0.0, 0.25, abs(uv.x - center));
  return vec4f(mix(content.rgb, uniforms.band.rgb, strength), content.a);
}
`;
const attachmentFaceCtx = context<AttachmentFaceState>({});
const attachmentPartsCtx = context<
  | {
      triggers: { (): number; set(value: number): void };
      media: { (): number; set(value: number): void };
      content: { (): number; set(value: number): void };
      hover: { (): boolean; set(value: boolean): void };
      focus: { (): boolean; set(value: boolean): void };
    }
  | undefined
>(undefined);

export function Attachment(props: AttachmentFaceState & { children?: JSX.Element; class?: string; testID?: string }) {
  const parts = { triggers: signal(0), media: signal(0), content: signal(0), hover: signal(false), focus: signal(false) };
  return (
    <attachmentPartsCtx.Provider value={parts}>
      <attachmentFaceCtx.Provider value={props}>
        <View
          testID={props.testID}
          onMouseEnter={() => parts.hover.set(true)}
          onMouseLeave={() => parts.hover.set(false)}
          onFocusIn={() => parts.focus.set(true)}
          onFocusOut={() => parts.focus.set(false)}
          accessibilityState={{ busy: props.state === "uploading" || props.state === "processing" }}
          class={[
            "relative shrink-0 min-w-0 border border-border bg-card rounded-(--radius-xl) gap-2",
            props.variant === "tile"
              ? "size-16 overflow-hidden rounded-(--radius-lg) bg-muted"
              : props.variant === "filled"
                ? "h-11 flex-row items-center bg-muted border-0 px-3 py-2 rounded-(--radius-md)"
                : [
                    props.orientation === "vertical"
                      ? parts.content()
                        ? "w-32"
                        : "w-24"
                      : "flex-row items-center min-w-40",
                    parts.media()
                      ? props.size === "xs"
                        ? "p-1 gap-1 rounded-(--radius-lg)"
                        : "p-2"
                      : props.size === "xs"
                        ? "px-2 py-1 gap-1 rounded-(--radius-lg)"
                        : props.size === "sm"
                          ? "p-2"
                          : "px-3 py-2",
                  ].join(" "),
            (!props.variant || props.variant === "default") && parts.triggers() && parts.hover() ? "bg-muted/50" : "",
            props.state === "error" ? "border-destructive/30" : "",
            props.state === "idle" ? "border-dashed" : "",
            props.state === "error" && props.variant === "tile" ? "border-dashed" : "",
            props.class ?? "",
          ].join(" ")}
        >
          {props.children}
        </View>
      </attachmentFaceCtx.Provider>
    </attachmentPartsCtx.Provider>
  );
}

export function AttachmentGroup(props: { children?: JSX.Element; class?: string; testID?: string }) {
  return <native.AttachmentGroup testID={props.testID} class={props.class}>{props.children}</native.AttachmentGroup>;
}

export function AttachmentMedia(props: {
  src?: string;
  children?: JSX.Element;
  class?: string;
  testID?: string;
  variant?: "icon" | "image";
}) {
  const parts = attachmentPartsCtx();
  if (parts) {
    parts.media.set(parts.media() + 1);
    cleanup(() => parts.media.set(parts.media() - 1));
  }
  const a = attachmentFaceCtx();
  return (
    <View
      testID={props.testID}
      class={[
        "items-center justify-center overflow-hidden shrink-0 bg-muted rounded-(--radius-lg)",
        a.variant === "tile"
          ? "absolute inset-0 rounded-none"
          : a.variant === "filled"
            ? "size-8 bg-card rounded-(--radius-md)"
            : a.orientation === "vertical"
              ? "w-full aspect-square"
              : a.size === "xs"
                ? "size-7"
                : a.size === "sm"
                  ? "size-8"
                  : "size-10",
        a.state === "error" ? "bg-destructive/10" : "",
        props.variant === "image" && a.state && !["done", "idle"].includes(a.state) ? "opacity-60" : "",
        props.class ?? "",
      ].join(" ")}
    >
      <If
        when={props.src || props.children}
        else={
          <If
            when={a.state === "uploading" && !reduceMotion() && lifecycle() !== "background"}
            else={
              <native.Icon
                name={
                  a.state === "uploading"
                    ? "Loading03"
                    : a.state === "idle"
                      ? "Clock01"
                      : a.state === "error"
                        ? "Alert02"
                        : a.state === "done"
                          ? "Tick02"
                          : "File01"
                }
                tone={a.state === "error" ? "destructive" : "default"}
              />
            }
          >
            <Spinner label={{ ...attachmentDefaults, ...a.labels }.uploading} />
          </If>
        }
      >
        <If when={props.src} else={props.children}>
          <Image src={props.src ?? ""} class="size-full object-cover" />
        </If>
      </If>
    </View>
  );
}

export function AttachmentContent(props: { children?: JSX.Element; class?: string; testID?: string }) {
  const parts = attachmentPartsCtx();
  if (parts) {
    parts.content.set(parts.content() + 1);
    cleanup(() => parts.content.set(parts.content() - 1));
  }
  const a = attachmentFaceCtx();
  return (
    <View
      testID={props.testID}
      class={`${a.variant === "tile" ? "absolute size-0 overflow-hidden" : "min-w-0 flex-1 gap-1"} ${props.class ?? ""}`}
    >
      {props.children}
    </View>
  );
}

export function AttachmentTitle(props: { children?: JSX.Element; class?: string; testID?: string }) {
  const a = attachmentFaceCtx();
  const busy = () => a.state === "uploading" || a.state === "processing";
  return (
    <ShaderEffect
      testID={props.testID}
      source={busy() && !reduceMotion() ? attachmentTitleShimmer : undefined}
      uniforms={{ band: token("muted-foreground"), duration: 2 }}
      paused={!busy() || reduceMotion() || lifecycle() === "background"}
    >
      <native.Text
        size={a.variant === "filled" ? "2sm" : a.size === "sm" || a.size === "xs" ? "xs" : "sm"}
        weight={a.variant === "filled" ? "normal" : "medium"}
        class={`line-clamp-1 ${props.class ?? ""}`}
      >
        {props.children}
      </native.Text>
    </ShaderEffect>
  );
}

export function AttachmentDescription(props: { children?: JSX.Element; class?: string; testID?: string }) {
  const a = attachmentFaceCtx();
  const description = () => {
    const labels = { ...attachmentDefaults, ...a.labels };
    if (a.state === "uploading" && a.progress !== undefined && a.progress !== null && Number.isFinite(a.progress)) {
      return labels.progress(Math.round(Math.max(0, Math.min(1, a.progress)) * 100));
    }
    return a.state ? labels[a.state] : "";
  };
  return (
    <native.Text
      testID={props.testID}
      size="xs"
      tone={a.state === "error" ? "destructive" : "muted"}
      class={`line-clamp-1 ${props.class ?? ""}`}
    >
      {props.children ?? description()}
    </native.Text>
  );
}

export function AttachmentActions(props: { children?: JSX.Element; class?: string; testID?: string }) {
  const a = attachmentFaceCtx();
  const parts = attachmentPartsCtx();
  return (
    <View
      testID={props.testID}
      style={{
        opacity:
          a.variant !== "tile" ||
          a.state === "error" ||
          platform.idiom === "phone" ||
          platform.idiom === "pad" ||
          parts?.hover() ||
          parts?.focus()
            ? 1
            : 0,
      }}
      class={[
        "relative z-20 flex-row items-center gap-1",
        a.variant === "tile" ? "absolute top-1 right-1" : a.orientation === "vertical" ? "absolute top-3 right-3" : "",
        props.class ?? "",
      ].join(" ")}
    >
      {props.children}
    </View>
  );
}

export function AttachmentAction(
  props: Native<typeof native.AttachmentAction> & {
    icon?: Native<typeof native.Icon>["name"];
    label?: string;
    tooltip?: JSX.Element | string | null;
  },
) {
  if (props.icon !== undefined && props.label !== undefined) {
    return (
      <IconButton
        {...(props as unknown as Parameters<typeof IconButton>[0])}
        size={(props.size ?? "xs") as never}
        variant={props.variant ?? "ghost"}
      />
    );
  }
  return <native.AttachmentAction {...props} />;
}

export function AttachmentTrigger(props: {
  label?: string;
  accessibilityLabel?: string;
  description?: string;
  ref?: ViewRef | ((ref: ViewRef) => void);
  onPress?: () => void;
  testID?: string;
  href?: string;
  openWith?: BaseLinkProps["openWith"];
  onOpen?: BaseLinkProps["onOpen"];
  class?: string;
  children?: JSX.Element;
}) {
  const parts = attachmentPartsCtx();
  if (parts) {
    parts.triggers.set(parts.triggers() + 1);
    cleanup(() => parts.triggers.set(parts.triggers() - 1));
  }
  let node: ViewRef | undefined;
  const register = (ref: ViewRef) => {
    node = ref;
    if (typeof props.ref === "function") props.ref(ref);
    else if (props.ref) Object.assign(props.ref, ref);
  };
  const press = () => {
    node?.focus();
    props.onPress?.();
  };
  const cls = `absolute inset-0 rounded-(--radius-lg) focus-visible:ring-3 focus-visible:ring-ring/50 ${props.class ?? ""}`;
  return (
    <If
      when={props.href}
      else={
        <BaseButton
          ref={register}
          testID={props.testID}
          accessibilityDescription={props.description}
          accessibilityLabel={props.accessibilityLabel ?? props.label}
          onPress={press}
          class={cls}
        >
          {props.children}
        </BaseButton>
      }
    >
      <BaseLink
        ref={register}
        accessibilityDescription={props.description}
        href={props.href}
        openWith={props.openWith}
        onOpen={props.onOpen}
        testID={props.testID}
        accessibilityLabel={props.accessibilityLabel ?? props.label}
        onPress={press}
        class={cls}
      >
        {props.children}
      </BaseLink>
    </If>
  );
}

// Reactive hook face for `useBrowser` backed by Rust `browser/model` transitions:
// `nsh 0.8.1` cannot return a synchronous JS `Signal`/`Accessor` from a native
// module function (`nsh-core-0.8.1/src/element/accessor.rs:144-168`), so JS keeps
// only the reactive signal and opaque TSX page payload slots while Rust owns all
// tab, history, and pane state algebra.
export function useBrowser(
  options: {
    value?: () => TsxBrowserState;
    defaultValue?: TsxBrowserState;
    onValueChange?: (state: TsxBrowserState) => void;
  } = {},
) {
  const own = signal<TsxBrowserState>(options.defaultValue ?? { tabs: [], active: null });
  const state = () => options.value?.() ?? own();
  const slots = new Map<string, TsxBrowserPage>();
  const keys = new WeakMap<TsxBrowserPage, string>();
  let seq = 0;
  const refOf = (page: TsxBrowserPage): native.JsBrowserPageRef => {
    let key = keys.get(page);
    if (!key) {
      key = String(++seq);
      keys.set(page, key);
    }
    slots.set(key, page);
    return { id: page.id, key };
  };
  const toStub = (s: TsxBrowserState): native.JsBrowserStateStub => ({
    tabs: s.tabs.map((t) => ({
      id: t.id,
      pages: t.pages.map(refOf),
      index: t.index,
      pane: t.pane,
      pinned: t.pinned ?? false,
    })),
    active: s.active ?? undefined,
    panes: s.panes?.map((p) => ({ id: p.id, active: p.active ?? undefined })),
  });
  const fromStub = (stub: native.JsBrowserStateStub): TsxBrowserState => ({
    tabs: (stub.tabs ?? []).map((t) => ({
      id: t.id,
      pages: t.pages.map((p) => slots.get(p.key)!),
      index: t.index,
      ...(t.pane ? { pane: t.pane } : {}),
      ...(t.pinned ? { pinned: true } : {}),
    })),
    active: stub.active ?? null,
    ...(stub.panes
      ? { panes: stub.panes.map((p) => ({ id: p.id, active: p.active ?? null })) }
      : {}),
  });
  const set = (next: TsxBrowserState) => {
    if (!options.value) own.set(next);
    options.onValueChange?.(next);
  };
  const apply = (fn: (stub: native.JsBrowserStateStub) => native.JsBrowserStateStub) =>
    set(fromStub(fn(toStub(state()))));
  return {
    state,
    replaceState: set,
    open: (page: TsxBrowserPage) => apply((s) => native.browserOpenPage(s, refOf(page))),
    navigate: (page: TsxBrowserPage, id = state().active) =>
      apply((s) => native.browserNavigatePage(s, refOf(page), id ?? undefined)),
    select: (id: string) => {
      if (state().tabs.some((t) => t.id === id)) apply((s) => native.browserSelectTab(s, id));
    },
    back: (id = state().active) => apply((s) => native.browserStepBack(s, id ?? undefined)),
    forward: (id = state().active) => apply((s) => native.browserStepForward(s, id ?? undefined)),
    update: (page: TsxBrowserPage) => apply((s) => native.browserUpdatePage(s, refOf(page))),
    close: (id: string) => apply((s) => native.browserCloseTab(s, id)),
    moveTab: (id: string, delta: number) => apply((s) => native.browserMoveTab(s, id, delta)),
  };
}

// Reactive hook face for `useFollowEnd` backed by Rust `FollowEndController`:
// `nsh 0.8.1` cannot return a synchronous JS `Signal` from a native module function
// (`nsh-core-0.8.1/src/element/accessor.rs:144-168`), so JS mirrors `atEnd` and calls
// `ScrollRef.scrollTo` while Rust owns anchor, threshold, and scroll-target logic.
export function useFollowEnd(options: { threshold?: number } = {}) {
  const ctrl = new native.FollowEndController(options.threshold);
  const atEnd = signal(true);
  let ref: ScrollRef | undefined;
  let pending = false;
  cleanup(() => {
    ctrl.close();
    ref = undefined;
  });
  const sync = (next: boolean) => {
    if (atEnd() !== next) atEnd.set(next);
  };
  const settle = () => {
    if (pending) return;
    pending = true;
    queueMicrotask(() => {
      pending = false;
      if (!ref) return;
      const next = ctrl.settle();
      if (next !== null && next !== undefined) ref.scrollTo({ y: next, animated: false });
    });
  };
  return {
    atEnd,
    ref: (node: ScrollRef) => {
      ref = node;
      settle();
    },
    onLayout: (e: { bounds: Bounds }) => {
      ctrl.onLayout(e.bounds.size.height);
      settle();
    },
    onContentLayout: (e: { bounds: Bounds }) => {
      ctrl.onContentLayout(e.bounds.size.height);
      settle();
    },
    onItemLayout: (id: string, bounds: Bounds) => {
      ctrl.onItemLayout(id, bounds.origin.y, bounds.size.height);
      settle();
    },
    removeItem: (id: string) => ctrl.removeItem(id),
    onWheel: (event: WheelEvent) => sync(ctrl.onWheel(event.delta.y)),
    onScrollDragStart: () => ctrl.onDragStart(),
    onScrollDragEnd: () => ctrl.onDragEnd(),
    onKeyDown: (event: KeyEvent) => sync(ctrl.onKeyDown(event.key)),
    onScroll: (e: ScrollEvent) => sync(ctrl.onScroll(e.offset.y, e.size.height, e.contentSize.height)),
    scrollToEnd: () => {
      sync(ctrl.scrollToEnd());
      settle();
    },
  };
}
