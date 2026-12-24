// Placeholder lines, for the back end's tests: a list keyed by its index,
// a class string read at run time, a line-tall box and a name of a prop.
export function Lines({ widths = ["w-4/5", "w-3/5"], label = "Loading" }: { widths?: readonly string[]; label?: string }) {
  return (
    <div role="status" aria-label={label} className="flex flex-col">
      {widths.map((width, index) => (
        <div key={index} className="flex h-lh items-center">
          <div className={width} />
        </div>
      ))}
    </div>
  )
}
