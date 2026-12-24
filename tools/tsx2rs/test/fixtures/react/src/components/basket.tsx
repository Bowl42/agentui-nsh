// The translator's data constructs on plain React, for the core's tests:
// module consts and functions, object literals and spreads, destructuring,
// loops and list methods, Map and Set, and TS's narrowing of an Option.
import { useMemo, useState } from "react";

type Fruit = { id: string; name: string; price: number; tags: string[] };

type Totals = { count: number; sum: number; label: string };

const SEP = " · ";
const PREFIX = `#${SEP}`;
const LIMIT = 10;
const LIMIT_TWICE = LIMIT * 2;

const emptyTotals: Totals = { count: 0, sum: 0, label: "none" };

/** The price of the fruits whose names are in `picked`. */
function priceOf(fruits: Fruit[], picked: string[]): number {
  const wanted = new Set(picked);
  let sum = 0;
  for (const { name, price } of fruits) {
    if (!wanted.has(name)) continue;
    sum += price;
  }
  return sum;
}

export function Basket({ fruits, selected, extra }: { fruits: Fruit[]; selected?: string; extra?: Partial<Totals> }) {
  const [totals, setTotals] = useState<Totals>({ count: 0, sum: 0, label: "start" });
  const byId = useMemo(() => new Map(fruits.map((f) => [f.id, f])), [fruits]);
  const tags = useMemo(() => fruits.flatMap((f) => f.tags), [fruits]);
  const cheap = useMemo(() => fruits.filter(({ price }) => price < LIMIT).map((f) => f.name), [fruits]);
  const sum = fruits.reduce((acc, f) => acc + f.price, 0);
  const shown = { ...emptyTotals, ...extra };
  const { count, label } = totals;
  const pick = selected ? byId.get(selected) : undefined;
  const name = pick ? pick.name : "nothing";
  const all = [...cheap, name];
  const dear = Math.max(0, ...fruits.map((f) => f.price));
  return (
    <div className="flex flex-col gap-2">
      <span>
        {PREFIX}
        {count} {label}
      </span>
      <span>Sum {sum}</span>
      <span>Picked {name}</span>
      <span>Tags {tags.length}</span>
      <span>Cheap {all.join(", ")}</span>
      <span>Dear {dear}</span>
      <span>Shown {shown.label}</span>
      <span>Twice {LIMIT_TWICE}</span>
      <button type="button" onClick={() => setTotals({ ...totals, count: totals.count + 1, sum: priceOf(fruits, cheap) })}>
        Count
      </button>
    </div>
  );
}
