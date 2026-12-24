import { type JSX } from "nsh";

import { type LongTextLabels } from "../components/long-text";

import type { ComposerValue, ComposerLink } from "../components/composer";

export type ComposerMessageProps = {
  value: ComposerValue;
  /** Localized disclosure and copy actions for long unbroken text. */
  longTextLabels?: Partial<LongTextLabels>;
  /** Opens application-owned file, mention or quote records. */
  onOpen?: (part: Exclude<ComposerValue[number], string>) => void;
  /** When provided, links open inside the application; otherwise native Link opens the system URL. */
  onOpenLink?: (link: ComposerLink) => void;
  /** Application-specific link glyph; omitted uses the shared link icon. */
  renderLinkIcon?: (link: ComposerLink) => JSX.Element;
  class?: string;
  testID?: string;
};
