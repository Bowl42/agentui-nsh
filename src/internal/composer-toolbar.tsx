export type ComposerToolbarLayout = {
  /** Tool labels yield below 512pt; hints yield below 576pt. */
  compact: boolean;
  /** Fold optional tools below 384pt or when their intrinsic row cannot fit. */
  folded: boolean;
  /** The second overflow step hides compact optional tools, retaining kept controls. */
  level: 0 | 1 | 2;
  showHint: boolean;
};
