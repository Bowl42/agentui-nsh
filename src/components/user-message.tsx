import { type JSX } from "nsh";

import { type LinkProps } from "nsh/base";

import { type ClampLabels } from "./clamp";

type Part = { children?: JSX.Element; class?: string; testID?: string };

export type UserMessageLabels = { author: string };

export type UserMessageFrom = { icon?: JSX.Element; label: string; summary: string };

export type UserMessageTextLabels = ClampLabels & { title: string; open: string };

export type UserMessageTextProps = Part & {
  /** Lay out composed block content, including ComposerMessage disclosure controls, outside a text span. */
  block?: boolean;
  lines?: number;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  onOpen?: () => void;
  actions?: JSX.Element;
  labels?: Partial<UserMessageTextLabels>;
};

export declare function UserMessage(
  props: Part & {
    labels?: Partial<UserMessageLabels>;
    headingLevel?: 2 | 3 | 4 | 5 | 6;
    from?: UserMessageFrom;
    open?: boolean;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
  },
): import("nsh").JSX.Element;

export declare function UserMessageText(props: UserMessageTextProps): import("nsh").JSX.Element;

export declare function MessageMention(
  props: Part & { detail?: JSX.Element; onPress?: () => void; label?: string },
): import("nsh").JSX.Element;

export declare function MessageLink(
  props: Omit<LinkProps, "style"> & { icon?: JSX.Element },
): import("nsh").JSX.Element;
