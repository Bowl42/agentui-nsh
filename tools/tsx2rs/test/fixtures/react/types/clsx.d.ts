export type ClassValue = string | number | boolean | null | undefined | ClassValue[] | Record<string, boolean>;
export function clsx(...inputs: ClassValue[]): string;
