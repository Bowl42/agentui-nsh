// Records read by a literal union's value, for the back end's tests: class
// records chosen by a flag, a record of another union's values, a status
// that may be undefined, and a screen reader's text of an expression.
/** A mark's tone. */
type MarkTone = "calm" | "sharp"

/** A row's state. */
type RowState = "idle" | "busy" | undefined

const shapes: Record<MarkTone, string> = {
  calm: "size-2 rounded-full bg-muted-foreground",
  sharp: "size-2 rotate-45 bg-destructive",
}

const plain: Record<MarkTone, string> = {
  calm: "size-2 rounded-full bg-muted-foreground",
  sharp: "size-2 rotate-45 bg-foreground",
}

export function Mark({ tone = "calm", grey = false, label }: { tone?: MarkTone; grey?: boolean; label: string }) {
  return (
    <span className="flex size-4 items-center justify-center">
      <span aria-hidden="true" className={(grey ? plain : shapes)[tone]} />
      <span className="sr-only">{label}</span>
    </span>
  )
}

const tones: Record<"idle" | "busy", MarkTone> = { idle: "calm", busy: "sharp" }

export function RowMark({ state, label }: { state: RowState; label: string }) {
  if (!state) return null
  return <Mark tone={tones[state]} label={label} />
}
