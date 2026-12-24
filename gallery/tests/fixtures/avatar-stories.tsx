// Avatar stories use a local geometric portrait and fictional names only.
// agentui's AvatarGroupCount is named by `aria-label` (accessibilityLabel), not the TSX `label`.
import { mount, signal, View } from "nsh";
import { Window } from "nsh/desktop";
import {
  Avatar,
  AvatarFallback,
  AvatarBadge,
  AvatarGroup,
  AvatarGroupCount,
  Icon,
  Empty,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
  Text,
} from "agentui-nsh/ui";
const classes = { root: "p-4 gap-4", row: "flex-row gap-2 items-center", empty: "w-112", ink: "size-2 bg-warning" };
const portrait =
  "data:image/svg+xml," +
  encodeURIComponent(
    '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><rect width="32" height="32" fill="#737373"/><circle cx="16" cy="12" r="6" fill="#fafafa"/><rect x="6" y="21" width="20" height="14" rx="6" fill="#fafafa"/></svg>',
  );
mount(() => {
  const status = signal("");
  return (
    <Window id="main" title="Avatar stories" defaultSize={{ width: 650, height: 700 }}>
      <View class={classes.root}>
        <Avatar testID="portrait" name="sam" src={portrait} onStatusChange={(event) => status.set(event.status)} />
        <Text>Image: {status()}</Text>
        <View class={classes.row}>
          {(["sm", "default", "lg"] as const).map((size) => (
            <Avatar
              testID={`size-${size}`}
              name={`sam ${size}`}
              size={size}
              fallback={<AvatarFallback>SA</AvatarFallback>}
            />
          ))}
        </View>
        {(["sm", "default", "lg"] as const).map((size) => (
          <AvatarGroup testID={`group-${size}`} accessibilityLabel={`${size} members`}>
            {["sam", "acme", "example"].map((name) => (
              <Avatar testID={`${size}-${name}`} name={name} size={size} />
            ))}
          </AvatarGroup>
        ))}
        <AvatarGroup
          testID="icon-count"
          accessibilityLabel="Project members"
          limit={2}
          total={4}
          overflow={
            <AvatarGroupCount accessibilityLabel="More people">
              <Icon name="Add01" />
            </AvatarGroupCount>
          }
        >
          <Avatar name="sam" />
          <Avatar name="acme" />
        </AvatarGroup>
        <Avatar name="sam, warning">
          <AvatarBadge variant="warning" testID="warning-badge" />
        </Avatar>
        <View testID="warning-ink" class={classes.ink} />
        <View testID="empty" class={classes.empty}>
          <Empty class="border border-border">
            <EmptyHeader>
              <EmptyMedia>
                <AvatarGroup testID="empty-group">
                  <Avatar name="sam" size="lg" />
                  <Avatar name="acme" size="lg" />
                  <Avatar name="example" size="lg" />
                </AvatarGroup>
              </EmptyMedia>
              <EmptyTitle>No team members</EmptyTitle>
            </EmptyHeader>
          </Empty>
        </View>
      </View>
    </Window>
  );
});
