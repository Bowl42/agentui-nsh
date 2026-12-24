// Labels that are an intersection, for the core's tests: another
// module's labels and this file's, with no defaults const of their own
// (agentui's `DiffLabels & CodeBlockLabels`).
import type { TallyLabels } from "@/components/tally";

type FootLabels = {
  /** Under the count. */
  left: (n: number) => string;
};

const defaultFootLabels: FootLabels = {
  left: (n) => `${n} left`,
};

type TallyFootLabels = FootLabels & TallyLabels;

export function TallyFoot({ items, labels: labelsProp }: { items: string[]; labels?: Partial<TallyFootLabels> }) {
  const labels = { ...defaultFootLabels, ...labelsProp };
  return (
    <div className="flex flex-col gap-1">
      <span>{labels.title}</span>
      <span>{labels.left(10 - items.length)}</span>
    </div>
  );
}
