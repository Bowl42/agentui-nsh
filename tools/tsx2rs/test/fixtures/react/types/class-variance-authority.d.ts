type Config = { variants?: Record<string, Record<string, string>>; defaultVariants?: Record<string, string>; compoundVariants?: unknown[] };
type Props<C extends Config> = { [K in keyof C["variants"]]?: keyof NonNullable<C["variants"]>[K] | null } & { className?: string };
export function cva<C extends Config>(base: string, config?: C): (props?: Props<C>) => string;
export type VariantProps<F extends (...args: any) => any> = Omit<NonNullable<Parameters<F>[0]>, "className">;
