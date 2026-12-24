// agentui's API over the Rust shell (gallery/ui-faces.tsx exports these): agentui's value
// events (`onSelect(target)`, `onValueChange(project, group)`), its `href` function and its
// `projectsOpen` record. `href` is called here over the rows the app gives, and Rust takes the
// addresses (`{ target, href }[]`): nsh calls a JS function only inside a call from JS, so a row
// cannot ask for its address as it is drawn., "The gallery's shell
// pages on Rust".
import { context, signal, type JSX, split } from "nsh";
import * as native from "agentui/native";

type Native<T extends (props: never) => unknown> = Parameters<T>[0];
type Target = native.AppTarget;
type Href = (target: Target) => string | undefined;

/** A row's target as the Rust rows make it: only the fields that are set. */
function target(of: { conversation?: string; project?: string; noProject?: boolean; group?: string }): Target {
  const out: Target = {};
  if (of.conversation !== undefined) out.conversation = of.conversation;
  if (of.project !== undefined) out.project = of.project;
  if (of.noProject) out.noProject = true;
  if (of.group !== undefined) out.group = of.group;
  return out;
}

/** The addresses of every row `href` can be asked for: conversations (and their children), projects, groups. */
export function addresses(
  href: Href | undefined,
  rows: {
    projects?: readonly native.AppSidebarProject[] | null;
    groups?: readonly native.AppSidebarGroup[] | null;
    conversations?: readonly native.AppConversation[] | null;
    extra?: readonly Target[];
  },
): native.AppAddress[] | undefined {
  if (!href) return undefined;
  const out: native.AppAddress[] = [];
  const seen = new Set<string>();
  const add = (t: Target) => {
    const key = JSON.stringify(t);
    if (seen.has(key)) return;
    seen.add(key);
    const at = href(t);
    if (at !== undefined) out.push({ target: t, href: at });
  };
  const conversations = (list: readonly native.AppConversation[] | undefined | null) => {
    for (const c of list ?? []) {
      add(target({ conversation: c.id }));
      conversations(c.children);
    }
  };
  const projects = (list: readonly native.AppSidebarProject[] | undefined | null) => {
    for (const p of list ?? []) {
      add(target({ project: p.id }));
      conversations(p.conversations);
    }
  };
  projects(rows.projects);
  conversations(rows.conversations);
  add(target({ noProject: true }));
  for (const g of rows.groups ?? []) {
    add(target({ noProject: true, group: g.id }));
    projects(g.projects);
    conversations(g.conversations);
  }
  for (const t of rows.extra ?? []) add(t);
  return out;
}

type SidebarFace = Omit<
  Native<typeof native.AgentAppSidebar>,
  | "href"
  | "projectsOpen"
  | "onSelect"
  | "onNewConversation"
  | "onAddProject"
  | "onGroupByChange"
  | "onProjectOpenChange"
> & {
  href?: Href;
  projectsOpen?: Record<string, boolean>;
  onSelect?: (target: Target) => void;
  onNewConversation?: (project?: string) => void;
  onAddProject?: (group?: string) => void;
  onGroupByChange?: (groupBy: native.AgentAppSidebarGroupBy) => void;
  onProjectOpenChange?: (project: string, open: boolean) => void;
};

export function AgentAppSidebarFace(props: SidebarFace) {
  const [, rest] = split(props, [
    "href",
    "projectsOpen",
    "onSelect",
    "onNewConversation",
    "onAddProject",
    "onGroupByChange",
    "onProjectOpenChange",
  ]);
  return (
    <native.AgentAppSidebar
      {...rest}
      href={addresses(props.href, {
        projects: props.projects,
        groups: props.groups,
        conversations: props.conversations,
        extra: props.conversationsTarget ? [target(props.conversationsTarget as never)] : [],
      })}
      projectsOpen={
        props.projectsOpen && Object.entries(props.projectsOpen).map(([project, open]) => ({ project, open }))
      }
      newConversations={props.newConversations ?? props.onNewConversation !== undefined}
      searchable={props.searchable ?? props.onSearch !== undefined}
      addable={props.addable ?? props.onAddProject !== undefined}
      onSelect={(e) => props.onSelect?.(e.target)}
      onNewConversation={(e) => props.onNewConversation?.(e.project ?? undefined)}
      onAddProject={(e) => props.onAddProject?.(e.group ?? undefined)}
      onGroupByChange={(e) => props.onGroupByChange?.(e.groupBy)}
      onProjectOpenChange={(e) => props.onProjectOpenChange?.(e.project, e.open)}
    />
  );
}

/** agentui's `AppConversation`: its icon a name or a node (an agent's mark). */
type ConversationFace = Omit<native.AppConversation, "icon" | "drawnIcon"> & {
  icon?: native.AppConversation["icon"] | JSX.Element;
};
type ListFace<P> = Omit<P, "href" | "onSelect" | "onNewConversation" | "conversations" | "renderIcon"> & {
  conversations?: ConversationFace[];
  href?: Href;
  onSelect?: (target: Target) => void;
};

/** The rows as Rust takes them (a node icon drawn by `renderIcon`), and that renderer. */
function rowIcons(list: () => ConversationFace[] | undefined) {
  const named = (c: ConversationFace) => typeof c.icon === "string" || c.icon === undefined;
  return {
    conversations: () =>
      list()?.map((c) =>
        named(c)
          ? (c as native.AppConversation)
          : ({ ...c, icon: undefined, drawnIcon: true } as native.AppConversation),
      ),
    renderIcon: () =>
      list()?.some((c) => !named(c))
        ? (row: native.AppConversation) => {
            const icon = list()?.find((c) => c.id === row.id)?.icon;
            return icon !== undefined && typeof icon !== "string" ? (icon as JSX.Element) : <></>;
          }
        : undefined,
  };
}

export function AgentAppConversationListFace(
  props: ListFace<Native<typeof native.AgentAppConversationList>> & { onNewConversation?: () => void },
) {
  const [, rest] = split(props, ["href", "onSelect", "onNewConversation", "conversations"]);
  const rows = rowIcons(() => props.conversations);
  return (
    <native.AgentAppConversationList
      {...rest}
      conversations={rows.conversations()}
      renderIcon={rows.renderIcon()}
      href={addresses(props.href, { conversations: rows.conversations() })}
      selectable={props.selectable ?? props.onSelect !== undefined}
      newConversations={props.newConversations ?? props.onNewConversation !== undefined}
      more={props.more ?? props.onLoadMore !== undefined}
      onSelect={(e) => props.onSelect?.(e.target)}
      onNewConversation={() => props.onNewConversation?.()}
    />
  );
}

export function AgentAppConversationsFace(
  props: ListFace<Native<typeof native.AgentAppConversations>> & { onNewConversation?: () => void },
) {
  const [, rest] = split(props, ["href", "onSelect", "onNewConversation", "conversations"]);
  const rows = rowIcons(() => props.conversations);
  return (
    <native.AgentAppConversations
      {...rest}
      conversations={rows.conversations()}
      renderIcon={rows.renderIcon()}
      href={addresses(props.href, { conversations: rows.conversations() })}
      selectable={props.selectable ?? props.onSelect !== undefined}
      newConversations={props.newConversations ?? props.onNewConversation !== undefined}
      more={props.more ?? props.onLoadMore !== undefined}
      onSelect={(e) => props.onSelect?.(e.target)}
      onNewConversation={() => props.onNewConversation?.()}
    />
  );
}

export function AgentAppProjectFace(
  props: ListFace<Native<typeof native.AgentAppProject>> & { onNewConversation?: (project: string) => void },
) {
  const [, rest] = split(props, ["href", "onSelect", "onNewConversation", "conversations"]);
  const rows = rowIcons(() => props.conversations);
  return (
    <native.AgentAppProject
      {...rest}
      conversations={rows.conversations()}
      renderIcon={rows.renderIcon()}
      href={addresses(props.href, { conversations: rows.conversations() })}
      selectable={props.selectable ?? props.onSelect !== undefined}
      newConversations={props.newConversations ?? props.onNewConversation !== undefined}
      more={props.more ?? props.onLoadMore !== undefined}
      onSelect={(e) => props.onSelect?.(e.target)}
      onNewConversation={(e) => props.onNewConversation?.(e.project)}
    />
  );
}

/** A project whose detail is a node (agentui's `detail: ReactNode`), named by `detailLabel`. */
type ProjectFace = Omit<native.AppProject, "detail"> & {
  detail?: string | null | (() => JSX.Element);
  detailLabel?: string;
};

export function ProjectPickerFace(
  props: Omit<
    Native<typeof native.ProjectPicker>,
    "onValueChange" | "onAddProject" | "onQueryChange" | "onOpenChange" | "projects" | "renderDetail"
  > & {
    projects?: ProjectFace[];
    onValueChange?: (project: string | null, group: string | undefined) => void;
    onAddProject?: (group: string | undefined, query: string) => void;
    onQueryChange?: (query: string) => void;
    onOpenChange?: (open: boolean) => void;
  },
) {
  const [, rest] = split(props, ["onValueChange", "onAddProject", "onQueryChange", "onOpenChange", "projects"]);
  // A node detail goes to Rust as its label (a screen reader's and the search's words) and is
  // drawn by `renderDetail`.
  const nodes = () => {
    const out = new Map<string, () => JSX.Element>();
    for (const p of props.projects ?? []) if (typeof p.detail === "function") out.set(p.id, p.detail);
    return out;
  };
  const projects = () =>
    props.projects?.map((p) =>
      typeof p.detail === "function" ? { ...p, detail: p.detailLabel ?? "" } : (p as native.AppProject),
    );
  return (
    <native.ProjectPicker
      {...rest}
      projects={projects()}
      renderDetail={
        nodes().size
          ? (p) =>
              nodes().get(p.id)?.() ?? (
                <native.Text size="xs" tone="muted" class="truncate">
                  {p.detail ?? ""}
                </native.Text>
              )
          : undefined
      }
      addable={props.addable ?? props.onAddProject !== undefined}
      remote={props.remote ?? props.onQueryChange !== undefined}
      more={props.more ?? props.onLoadMore !== undefined}
      onValueChange={(e) => props.onValueChange?.(e.project, e.group ?? undefined)}
      onAddProject={(e) => props.onAddProject?.(e.group ?? undefined, e.query)}
      onQueryChange={(e) => props.onQueryChange?.(e.query)}
      onOpenChange={(e) => props.onOpenChange?.(e.open)}
    />
  );
}

export function AgentAppRailItemFace(
  props: Omit<Native<typeof native.AgentAppRailItem>, "onPress"> & { onClick?: () => void; onPress?: () => void },
) {
  const [, rest] = split(props, ["onClick", "onPress"]);
  return (
    <native.AgentAppRailItem
      {...rest}
      onPress={() => {
        props.onClick?.();
        props.onPress?.();
      }}
    />
  );
}

// AgentAppRailBrand: agentui's letters given as its children (`<AgentAppRailBrand>A</…>`) are
// Rust's `letters` (the filled tile); a node is the mark itself.
export function AgentAppRailBrandFace(props: Native<typeof native.AgentAppRailBrand>) {
  const [, rest] = split(props, ["children", "letters"]);
  const letters = () => props.letters ?? (typeof props.children === "string" ? props.children : undefined);
  return (
    <native.AgentAppRailBrand {...rest} letters={letters()}>
      {typeof props.children === "string" ? undefined : props.children}
    </native.AgentAppRailBrand>
  );
}

// ComposerContext: agentui's ProjectPicker props (`projects`, `value`, `onValueChange` …) make
// its picker (Rust takes the picker as `picker`); its children are the app's other context.
export function ComposerContextFace(
  props: Omit<Native<typeof native.ComposerContext>, "picker" | "more"> &
    Omit<Parameters<typeof ProjectPickerFace>[0], "children" | "class" | "testID"> & { more?: boolean },
) {
  const [own, picker] = split(props, ["started", "project", "children", "more", "class", "testID"]);
  return (
    <native.ComposerContext
      started={own.started}
      project={own.project}
      more={own.more ?? own.children !== undefined}
      class={own.class}
      testID={own.testID}
      picker={() => <ProjectPickerFace {...picker} />}
    >
      {own.children}
    </native.ComposerContext>
  );
}

/** agentui's `AppAreaItem`: an icon by name or a node, a count of any kind, its own `onSelect`. */
type AreaItemFace = Omit<native.AppAreaItem, "icon" | "count" | "drawnIcon"> & {
  icon?: native.AppAreaItem["icon"] | JSX.Element;
  count?: string | number;
  onSelect?: () => void;
};
type AreaSectionFace = { id?: string; label?: string; items: AreaItemFace[] };

// AgentAppAreaSidebar: agentui's sections (each row's `onSelect`, a node icon drawn by
// `renderIcon`, `onNewConversation` and `onSearch` as the buttons they make).
export function AgentAppAreaSidebarFace(
  props: Omit<
    Native<typeof native.AgentAppAreaSidebar>,
    "sections" | "onSelect" | "onNewConversation" | "onSearch" | "renderIcon"
  > & {
    sections: AreaSectionFace[];
    /** The TSX library's sheet title: agentui's sidebar names itself. */
    title?: string;
    onNewConversation?: () => void;
    onSearch?: () => void;
  },
) {
  const [, rest] = split(props, ["sections", "title", "onNewConversation", "onSearch"]);
  const items = () => props.sections.flatMap((s) => s.items);
  const sections = () =>
    props.sections.map((s, i) => ({
      id: s.id ?? s.label ?? String(i),
      label: s.label,
      items: s.items.map((item) => ({
        id: item.id,
        label: item.label,
        icon: typeof item.icon === "string" ? (item.icon as native.AppAreaItem["icon"]) : undefined,
        drawnIcon: item.icon !== undefined && typeof item.icon !== "string",
        count: item.count === undefined ? undefined : String(item.count),
        current: item.current,
        href: item.href,
      })),
    }));
  return (
    <native.AgentAppAreaSidebar
      {...rest}
      sections={sections()}
      newConversations={props.newConversations ?? props.onNewConversation !== undefined}
      searchable={props.searchable ?? props.onSearch !== undefined}
      renderIcon={(item) => {
        const icon = items().find((i) => i.id === item.id)?.icon;
        return icon !== undefined && typeof icon !== "string" ? (icon as JSX.Element) : <></>;
      }}
      onSelect={(e) => items().find((i) => i.id === e.item)?.onSelect?.()}
      onNewConversation={() => props.onNewConversation?.()}
      onSearch={() => props.onSearch?.()}
    />
  );
}

// AgentAppSidebarTitle: agentui's words as its children and `onClick`; the TSX library's `label`
// its name.
export function AgentAppSidebarTitleFace(
  props: Omit<Native<typeof native.AgentAppSidebarTitle>, "title" | "onPress"> & {
    children?: string;
    title?: string;
    label?: string;
    onClick?: () => void;
  },
) {
  const [, rest] = split(props, ["children", "title", "label", "onClick"]);
  return (
    <native.AgentAppSidebarTitle
      {...rest}
      title={props.title ?? props.children ?? ""}
      accessibilityLabel={props.accessibilityLabel ?? props.label}
      onPress={() => props.onClick?.()}
    />
  );
}

// AgentAppPage: agentui's `back` with its own `onClick` (the link's press).
export function AgentAppPageFace(
  props: Omit<Native<typeof native.AgentAppPage>, "back" | "onBack"> & {
    back?: { label: string; href?: string; onClick?: () => void };
  },
) {
  const [, rest] = split(props, ["back"]);
  return (
    <native.AgentAppPage
      {...rest}
      back={props.back && { label: props.back.label, href: props.back.href }}
      onBack={() => props.back?.onClick?.()}
    />
  );
}

// AgentAppConversationRow: standalone row with menu function and href/onNavigate callbacks.
export function AgentAppConversationRowFace(
  props: Omit<
    Native<typeof native.AgentAppConversationRow>,
    "href" | "hasNavigate" | "hasMenu" | "menu" | "menuLabel" | "onSelect" | "onNavigate" | "onSelected"
  > & {
    href?: Href;
    onSelect?: (target: Target) => void;
    onNavigate?: (href: string, target: Target) => void;
    onSelected?: () => void;
    menu?: (conversation: native.AppConversation) => JSX.Element;
    menuLabel?: (name: string) => string;
  },
) {
  const [, rest] = split(props, ["href", "onSelect", "onNavigate", "onSelected", "menu", "menuLabel"]);
  const rowHref = () => props.href?.(target({ conversation: props.conversation.id }));
  return (
    <native.AgentAppConversationRow
      {...rest}
      href={rowHref()}
      hasNavigate={props.onNavigate !== undefined}
      hasMenu={props.menu !== undefined}
      menu={props.menu?.(props.conversation)}
      menuLabel={props.menuLabel?.(props.conversation.title)}
      onSelect={(e) => props.onSelect?.(e.value)}
      onNavigate={(e) => props.onNavigate?.(e.value.href, e.value.target)}
      onSelected={() => props.onSelected?.()}
    />
  );
}

type FoldStore = { get: (key: string) => boolean | undefined; set: (key: string, open: boolean) => void };
const foldBridge = context<FoldStore | null>(null);

export function FoldProviderFace(props: {
  defaultValue?: Record<string, boolean>;
  onValueChange?: (choices: Record<string, boolean>) => void;
  children?: JSX.Element;
}) {
  let nativeRef: native.FoldProviderRef | undefined;
  const choices = signal<Record<string, boolean>>({ ...props.defaultValue });
  const store: FoldStore = {
    get: (key) => choices()[key],
    set: (key, open) => {
      if (choices()[key] === open) return;
      if (nativeRef) {
        nativeRef.set(key, open);
      } else {
        const next = { ...choices(), [key]: open };
        choices.set(next);
        props.onValueChange?.(next);
      }
    },
  };
  return (
    <native.FoldProvider
      ref={(r) => {
        nativeRef = r;
      }}
      defaultValue={props.defaultValue}
      onValueChange={(e) => {
        const next = e.value;
        choices.set(next);
        props.onValueChange?.(next);
      }}
    >
      <foldBridge.Provider value={store}>{props.children}</foldBridge.Provider>
    </native.FoldProvider>
  );
}

export function useFoldStoreFace(): FoldStore {
  const inherited = foldBridge();
  const local = signal<Record<string, boolean>>({});
  return (
    inherited ?? {
      get: (key) => local()[key],
      set: (key, open) => local.update((old) => ({ ...old, [key]: open })),
    }
  );
}

export function useFoldFace(key: string | (() => string), defaultOpen: boolean | (() => boolean)) {
  const store = useFoldStoreFace();
  const name = () => (typeof key === "function" ? key() : key);
  return [
    () => store.get(name()) ?? (typeof defaultOpen === "function" ? defaultOpen() : defaultOpen),
    (open: boolean) => store.set(name(), open),
  ] as const;
}

export function useSetFoldFace() {
  const store = foldBridge();
  return (key: string, open: boolean) => store?.set(key, open);
}
