import { type JSX } from "nsh";

export type ViewerLabels = {
  edit: string;
  moveBar: string;
  back: string;
  forward: string;
  path: string;
  foldersAbove: string;
  addToChat: string;
  download: string;
  more: string;
  previous: string;
  next: string;
  unsupported: string;
  unsupportedDescription: string;
  loading: string;
  error: string;
  retry: string;
};

export type ViewerPathSegment = { label: string; onSelect?: () => void };

export type ViewerFrameProps = {
  name: string;
  path?: readonly ViewerPathSegment[];
  icon?: JSX.Element;
  titleActions?: JSX.Element;
  start?: JSX.Element;
  onBack?: () => void;
  onForward?: () => void;
  onAddToChat?: () => void;
  download?: () => void;
  tools?: JSX.Element;
  edits?: JSX.Element;
  actions?: JSX.Element;
  menu?: JSX.Element;
  controls?: JSX.Element;
  facts?: readonly string[];
  details?: readonly string[];
  children?: JSX.Element;
  position?: { index: number; count: number };
  onPrevious?: () => void;
  onNext?: () => void;
  labels?: Partial<ViewerLabels>;
  class?: string;
  testID?: string;
};
