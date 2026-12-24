import { type JSX } from "nsh";

export type ModelEffort = { value: string; label: string };

export type ModelOption = {
  id: string;
  label: string;
  detail?: string;
  badge?: string;
  efforts?: ModelEffort[];
  defaultEffort?: string;
  effortToggle?: boolean;
  disabled?: boolean;
  disabledReason?: string;
  section?: string;
};

export type ModelGroup = {
  id: string;
  label: string;
  section?: string;
  models: ModelOption[];
  /** Optional scope and destination; omitted tags match every selection. */
  scope?: string;
  place?: string;
  sectionIcon?: JSX.Element;
  icon?: JSX.Element;
  labelEnd?: JSX.Element;
  /** Caller-owned usage summary above this group's models. */
  header?: JSX.Element;
  subtitle?: JSX.Element;
};

export type ModelScope = { id: string; label: string; icon: JSX.Element };

export type ModelPlace = { id: string; label: string; icon?: JSX.Element; dot?: boolean; loading?: boolean };

export type ModelPickerPage = {
  id: string;
  label: string;
  icon?: JSX.Element;
  detail?: string;
  groups: ModelGroup[];
  loading?: boolean;
};

export type ModelCustomPlace = { group?: string; page?: string; scope?: string; place?: string };

export type ModelSetting = {
  id: string;
  label: string;
  value: string;
  options: { value: string; label: string; hint?: string }[];
};

export type ModelPurpose = {
  id: string;
  label: string;
  icon?: JSX.Element;
  value: string | null;
  models: ModelOption[];
  settings?: ModelSetting[];
  note?: string;
  empty?: JSX.Element;
};

export type ModelUnset = { label: string; detail?: string; onSelect: () => void };

export type ModelPickerLabels = {
  purposes: string;
  purposeNote: string;
  purposeEmpty: string;
  title: string;
  trigger: (shown: string) => string;
  unavailable: string;
  search: string;
  empty: string;
  effort: string;
  none: string;
  retry: string;
  loading: string;
  pin: string;
  unpin: string;
  saving: string;
  saveFailed: string;
  unavailableValue: (name: string) => string;
  valueGone: (name: string) => string;
  done: string;
  manage: string;
  cancel: string;
  back: string;
  scope: string;
  places: string;
  groups: string;
  recent: string;
  customInput: string;
  custom: (id: string) => string;
  groupCount: (count: number) => string;
  more: (count: number) => string;
  results: (shown: number, total: number) => string;
};

export type ModelPickerProps = {
  /** Whether its popup is open (controlled), as ComposerSelect's: a composer needs to know. */
  open?: boolean;
  defaultOpen?: boolean;
  onOpenChange?: (open: boolean, reason: string) => void;
  groups: ModelGroup[];
  /** Recently used model ids, newest first; unavailable ids are ignored. */
  recent?: string[];
  pages?: ModelPickerPage[];
  purposes?: ModelPurpose[];
  onPurposeChange?: (purpose: string, model: string) => void;
  onPurposeSettingChange?: (purpose: string, setting: string, value: string) => void;
  /** Reports entering a further page, and null on leaving or closing it. */
  onPageChange?: (page: string | null) => void;
  showGroupIcon?: boolean;
  /** Limits each group's initial list; searching always considers every model. */
  groupLimit?: number;
  scopes?: ModelScope[];
  /** Supporting content under the touch scope-page heading. */
  scopesSubtitle?: JSX.Element;
  scope?: string;
  onScopeChange?: (scope: string) => void;
  places?: ModelPlace[];
  place?: string;
  onPlaceChange?: (place: string) => void;
  /** Sections are open unless explicitly false; the caller persists folding. */
  sectionOpen?: Record<string, boolean>;
  onSectionOpenChange?: (section: string, open: boolean) => void;
  /** The lead stays outside the model name's truncation. */
  triggerLead?: { icon?: JSX.Element; label?: string };
  customInput?: boolean;
  onCustomModel?: (id: string, place: ModelCustomPlace) => void;
  value: string | null;
  valueLabel?: string;
  onValueChange: (id: string) => void;
  effort?: string | null;
  onEffortChange?: (value: string) => void;
  unset?: ModelUnset;
  field?: boolean;
  disabled?: boolean;
  loading?: boolean;
  error?: string;
  onRetry?: () => void;
  source?: string;
  pinned?: boolean;
  onPinnedChange?: (pinned: boolean) => void | Promise<void>;
  showGroup?: boolean;
  /** Hide the thinking suffix while retaining effort controls in the popup. */
  showEffort?: boolean;
  searchFrom?: number;
  onManage?: () => void;
  labels?: Partial<ModelPickerLabels>;
  header?: JSX.Element;
  triggerEnd?: JSX.Element;
  children?: JSX.Element;
  class?: string;
  testID?: string;
};
