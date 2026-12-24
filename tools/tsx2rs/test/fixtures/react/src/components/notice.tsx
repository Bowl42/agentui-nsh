// Early returns on plain React, for the core's tests: a guard returning
// nothing, one returning other JSX, and the names a guard narrows below it.

type Message = { text: string; urgent: boolean; place: "top" | "bottom" };

export function Notice({ message, hidden }: { message?: Message; hidden?: boolean }) {
  if (!message || hidden) return null;
  const where = message.place === "top" ? "above" : "below";
  if (message.urgent) return <span className="font-semibold">Urgent: {message.text}</span>;
  return (
    <span>
      {message.text} ({where})
    </span>
  );
}
