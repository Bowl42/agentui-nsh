// Labels that hold functions, for the core's tests: agentui's
// `{ ...defaultLabels, ...labels }` over a `Partial` of them, a function
// label called with a count, and a caller giving some of another's labels.
export type TallyLabels = {
  /** Over the count. */
  title: string;
  /** How many there are: "3 items". */
  count: (n: number) => string;
  /** Beside a total: "3 of 5". */
  of: (n: number, total: number) => string;
};

const defaultTallyLabels: TallyLabels = {
  title: "Items",
  count: (n) => `${n} ${n === 1 ? "item" : "items"}`,
  of: (n, total) => `${n} of ${total}`,
};

export function Tally({ items, total, labels }: { items: string[]; total: number; labels?: Partial<TallyLabels> }) {
  const all = { ...defaultTallyLabels, ...labels };
  return (
    <div className="flex flex-col gap-1">
      <span>{all.title}</span>
      <span>{all.count(items.length)}</span>
      <span>{all.of(items.length, total)}</span>
    </div>
  );
}

export function TallyRows({ items }: { items: string[] }) {
  return <Tally items={items} total={10} labels={{ title: "Rows" }} />;
}

// String children are a text prop; a branch of null shows nothing.
export function TallyNote({ children, open }: { children: string; open: boolean }) {
  return <div>{open ? <span>{children}</span> : null}</div>;
}

// A prop renamed by the destructuring is read by its local name.
export function TallyTitle({ labels: labelsProp }: { labels?: Partial<TallyLabels> }) {
  const labels = { ...defaultTallyLabels, ...labelsProp };
  return <span>{labels.title}</span>;
}
