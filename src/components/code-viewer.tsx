export function formatJson(code: string): string | undefined {
  try {
    const formatted = JSON.stringify(JSON.parse(code), null, 2);
    return formatted === code.trim() ? undefined : formatted;
  } catch {
    return undefined;
  }
}
