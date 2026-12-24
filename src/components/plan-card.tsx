import { type JSX } from "nsh";

import { type CopyButtonLabels } from "./copy-button";

import { type ClampLabels } from "./clamp";

export type PlanCardStatus = "proposed" | "accepted" | "revising" | "rejected";

export type PlanCardLabels = {
  title: string;
  accept: string;
  revise: string;
  status: Record<Exclude<PlanCardStatus, "proposed">, string>;
  copy: CopyButtonLabels;
  clamp: ClampLabels;
};

export type PlanCardProps = {
  title?: string;
  children: string;
  status?: PlanCardStatus;
  actions?: JSX.Element;
  onAccept?: () => void;
  onRevise?: () => void;
  meta?: JSX.Element;
  lines?: number;
  icon?: JSX.Element;
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean) => void;
  labels?: Partial<Omit<PlanCardLabels, "status" | "copy" | "clamp">> & {
    status?: Partial<PlanCardLabels["status"]>;
    copy?: Partial<CopyButtonLabels>;
    clamp?: Partial<ClampLabels>;
  };
  class?: string;
  testID?: string;
};
