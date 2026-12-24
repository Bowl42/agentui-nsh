export type MarkdownHeading = {
  id: string;
  level: number;
  text: string;
  /** Layout coordinates relative to the Markdown root, plus current surface coordinates. */
  layout?: { x: number; y: number; width: number; height: number; pageX: number; pageY: number };
};

export type MarkdownHandle = {
  headings: () => readonly MarkdownHeading[];
  measureHeadings: () => Promise<readonly MarkdownHeading[]>;
  scrollToHeading: (id: string) => boolean;
};
