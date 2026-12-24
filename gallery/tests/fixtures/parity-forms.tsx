// Group A Rust primitives (Empty, Kbd, Table, Breadcrumb, Skeleton, AspectRatio)
// alongside plain nsh token probes: tests/parity-forms.test.tsx verifies geometry,
// surfaces, roles and text styles against agentui (af666c4) in light and dark.
import { mount, Text as RawText, View } from "nsh";
import { Window } from "nsh/desktop";
import * as rs from "agentui-nsh/ui";

const classes = { root: "flex-1 min-w-0 p-4 gap-2", row: "flex-row gap-2 items-start flex-wrap" };

mount(() => (
  <Window id="main" title="Parity forms" defaultSize={{ width: 1600, height: 1600 }}>
    <View class={classes.root}>
      <View class={classes.row}>
        <View class="w-96">
          <rs.Empty testID="rs:empty" class="border border-border">
            <rs.EmptyHeader>
              <rs.EmptyMedia variant="icon" testID="rs:empty-media">
                <rs.Icon name="Folder01" />
              </rs.EmptyMedia>
              <rs.EmptyTitle>No projects</rs.EmptyTitle>
              <rs.EmptyDescription>Add one from ~/code/app.</rs.EmptyDescription>
            </rs.EmptyHeader>
          </rs.Empty>
        </View>
        <View class="w-96">
          <rs.Empty testID="rs:empty-muted" class="bg-muted">
            <rs.EmptyTitle>Nothing here</rs.EmptyTitle>
          </rs.Empty>
        </View>
      </View>
      <View class={classes.row}>
        <rs.Kbd testID="rs:kbd">⌘K</rs.Kbd>
        <rs.Kbd testID="rs:kbd-icons">
          <rs.Icon name="ArrowLeft01" size="xs" tone="muted" />
          Move
          <rs.Icon name="ArrowRight01" size="xs" tone="muted" />
        </rs.Kbd>
        <rs.Kbd testID="rs:kbd-mono">
          <rs.Text size="xs" tone="muted" weight="medium" mono>
            File
          </rs.Text>
        </rs.Kbd>
        <rs.KbdGroup testID="rs:kbd-group">
          <rs.Kbd>Ctrl</rs.Kbd>
          <rs.Kbd>P</rs.Kbd>
        </rs.KbdGroup>
        <View class="w-96">
          <rs.Table testID="rs:table" accessibilityLabel="Agents">
            <rs.TableHeader>
              <rs.TableRow>
                <rs.TableHead>
                  <rs.Text>Name</rs.Text>
                </rs.TableHead>
                <rs.TableHead>
                  <rs.Text>Host</rs.Text>
                </rs.TableHead>
              </rs.TableRow>
            </rs.TableHeader>
            <rs.TableBody>
              <rs.TableRow testID="rs:table-row">
                <rs.TableCell>
                  <rs.Text>sam</rs.Text>
                </rs.TableCell>
                <rs.TableCell>
                  <rs.Text>linux-box</rs.Text>
                </rs.TableCell>
              </rs.TableRow>
              <rs.TableRow testID="rs:table-selected">
                <rs.TableCell>
                  <rs.Text>acme</rs.Text>
                </rs.TableCell>
                <rs.TableCell>
                  <rs.Text>example.com</rs.Text>
                </rs.TableCell>
              </rs.TableRow>
            </rs.TableBody>
          </rs.Table>
        </View>
        <rs.BreadcrumbList testID="rs:breadcrumb">
          <rs.BreadcrumbItem testID="rs:breadcrumb-item">
            <rs.Text tone="muted">acme</rs.Text>
          </rs.BreadcrumbItem>
          <rs.BreadcrumbItem>
            <rs.Text>app</rs.Text>
          </rs.BreadcrumbItem>
        </rs.BreadcrumbList>
        <rs.Skeleton testID="rs:skeleton" class="h-4 w-24" />
        <rs.Skeleton testID="rs:skeleton-circle" class="size-8 rounded-full" />
        <View class="w-40">
          <rs.AspectRatio testID="rs:aspect" ratio={16 / 9}>
            <View class="flex-1 bg-muted" />
          </rs.AspectRatio>
        </View>
      </View>
      <View class={classes.row}>
        <View testID="probe:bg:muted" class="size-2 bg-muted" />
        <RawText testID="probe:ink:foreground" class="text-foreground">
          Ink foreground
        </RawText>
        <RawText testID="probe:ink:muted" class="text-muted-foreground">
          Ink muted
        </RawText>
      </View>
    </View>
  </Window>
));
