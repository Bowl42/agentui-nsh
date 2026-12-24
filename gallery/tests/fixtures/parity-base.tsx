// Base Rust UI primitives alongside plain nsh token probes: tests/parity-base.test.tsx
// verifies every variant, size, hover fill, disabled state, role, name and type-scale
// measurement against agentui (af666c4) in light and dark. Sample data only.
import { mount, Text as RawText, View } from "nsh";
import { Window } from "nsh/desktop";
import * as rs from "agentui-nsh/ui";

const classes = { root: "flex-1 min-w-0 p-4 gap-2", row: "flex-row gap-2 items-start flex-wrap" };
const buttonVariants = ["default", "secondary", "outline", "ghost", "destructive", "link"] as const;
const buttonSizes = ["xs", "sm", "default", "lg"] as const;
const badgeVariants = [
  "default",
  "secondary",
  "destructive",
  "success",
  "warning",
  "info",
  "outline",
  "ghost",
  "link",
] as const;
const badgeTones = {
  default: "primary-foreground",
  secondary: "secondary-foreground",
  destructive: "destructive",
  success: "success",
  warning: "warning",
  info: "info",
  outline: "default",
  ghost: "default",
  link: "primary",
} as const;
const tones = ["default", "muted", "subtle", "destructive", "success", "warning", "info"] as const;
const itemVariants = ["outline", "muted"] as const;
const itemSizes = ["sm", "compact"] as const;
const spinnerSizes = { xs: "size-3", sm: "size-3.5", md: "size-4", lg: "size-5", xl: "size-6", "2xl": "size-8" };
const sizes = ["2xs", "xs", "2sm", "sm", "md", "base", "lg", "display", "readout"] as const;

const surfaceProbes: Record<string, string> = {
  primary: "bg-primary",
  "primary-hover": "bg-primary/80",
  secondary: "bg-secondary",
  background: "bg-background",
  muted: "bg-muted",
  "muted-50": "bg-muted/50",
  border: "bg-border",
  "destructive-10": "bg-destructive/10",
  "destructive-20": "bg-destructive/20",
  "destructive-30": "bg-destructive/30",
  "success-10": "bg-success/10",
  "success-20": "bg-success/20",
  "warning-10": "bg-warning/10",
  "warning-20": "bg-warning/20",
  "info-10": "bg-info/10",
  "info-20": "bg-info/20",
};

const inkProbes: Record<string, string> = {
  default: "text-foreground",
  muted: "text-muted-foreground",
  subtle: "text-subtle-foreground",
  destructive: "text-destructive",
  success: "text-success",
  warning: "text-warning",
  info: "text-info",
  primary: "text-primary",
  "primary-foreground": "text-primary-foreground",
  "secondary-foreground": "text-secondary-foreground",
};

mount(() => (
  <Window id="main" title="Parity base" defaultSize={{ width: 1600, height: 1000 }}>
    <View class={classes.root}>
      <View class={classes.row}>
        {buttonVariants.map((variant) =>
          buttonSizes.map((size) => (
            <rs.Button testID={`rs:button:${variant}:${size}`} variant={variant} size={size}>
              <rs.Icon name="Add01" size={size === "xs" ? "xs" : size === "sm" ? "sm" : "md"} />
              Save
            </rs.Button>
          )),
        )}
        {buttonVariants.map((variant) => (
          <rs.Button testID={`rs:button:${variant}:disabled`} variant={variant} disabled>
            Save
          </rs.Button>
        ))}
        {buttonVariants.map((variant) => (
          <rs.IconButton testID={`rs:icon:${variant}`} variant={variant} icon="Copy01" label="Copy" />
        ))}
        <rs.Button testID="rs:button:shortcut">
          Close
          <rs.Kbd>Esc</rs.Kbd>
        </rs.Button>
      </View>
      <View class={classes.row}>
        {badgeVariants.map((variant) => (
          <rs.Badge testID={`rs:badge:${variant}`} variant={variant}>
            <rs.Icon name="Tick02" size="xs" tone={badgeTones[variant]} />
            Ready
          </rs.Badge>
        ))}
        {badgeVariants.map((variant) => (
          <rs.Badge testID={`rs:badge:${variant}:press`} variant={variant} onPress={() => {}}>
            Open
          </rs.Badge>
        ))}
      </View>
      <View class={classes.row}>
        {sizes.map((size) => (
          <rs.Text testID={`rs:text:${size}`} size={size}>
            {`Size ${size} rs`}
          </rs.Text>
        ))}
        {tones.map((tone) => (
          <rs.Text testID={`rs:tone:${tone}`} tone={tone} weight="medium">
            {`Tone ${tone} rs`}
          </rs.Text>
        ))}
        <rs.Separator testID="rs:separator" />
        {(["xs", "sm", "md", "lg", "xl", "2xl"] as const).map((size) => (
          <rs.Spinner class={spinnerSizes[size]} accessibilityLabel={`Loading ${size} rs`} />
        ))}
      </View>
      <rs.ItemGroup testID="rs:items" columns={2}>
        {itemVariants.map((variant) =>
          itemSizes.map((size) => (
            <rs.Item
              testID={`rs:item:${variant}:${size}`}
              variant={variant}
              size={size}
              selected={variant === "muted" && size === "sm"}
              onPress={variant === "outline" ? undefined : () => {}}
            >
              <rs.ItemMedia variant="number">3</rs.ItemMedia>
              <rs.ItemContent>
                <rs.ItemTitle>Review example</rs.ItemTitle>
                <rs.ItemDescription>Queued by sam</rs.ItemDescription>
              </rs.ItemContent>
              <rs.ItemMeta>$0.42</rs.ItemMeta>
              <rs.ItemMeta>{size === "sm" ? "2 minutes" : "2m"}</rs.ItemMeta>
            </rs.Item>
          )),
        )}
      </rs.ItemGroup>
      <View class={classes.row}>
        {Object.entries(surfaceProbes).map(([name, cls]) => (
          <View testID={`probe:bg:${name}`} class={`size-2 ${cls}`} />
        ))}
        {Object.entries(inkProbes).map(([name, cls]) => (
          <RawText testID={`probe:ink:${name}`} class={cls}>
            {`Ink ${name}`}
          </RawText>
        ))}
      </View>
    </View>
  </Window>
));
