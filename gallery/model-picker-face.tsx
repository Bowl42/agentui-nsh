// The TSX library's ModelPicker props over agentui's Rust ModelPicker (gallery/ui-faces.tsx
// exports it): every use, desktop and touch, pages and purposes. JSX slots are renderers keyed by
// id; the face answers the pin's promise through `pinSave` and passes the JS keyboard's height.
//, "ModelPicker".
import { Text, keyboardFrame, signal, type JSX } from "nsh";
import * as native from "agentui/native";
import { type ModelPickerProps } from "../src/components/model-picker";

/** The app's node, its words in a text (agentui takes any node; nsh shows words in a Text). */
function words(node: JSX.Element | string | undefined) {
  return typeof node === "string" ? <Text>{node}</Text> : node;
}

/** The TSX library's ModelPicker's props over agentui's Rust picker. */
export function ModelPickerFace(props: ModelPickerProps) {
  const save = signal<"idle" | "saving" | "failed">("idle");
  const pin = (next: boolean) => {
    const result = props.onPinnedChange?.(next);
    if (!(result instanceof Promise)) return;
    save.set("saving");
    result.then(
      () => save.set("idle"),
      () => save.set("failed"),
    );
  };
  return (

        <native.ModelPicker
          groups={props.groups.map((g) => ({
            id: g.id,
            label: g.label,
            section: g.section,
            scope: g.scope,
            place: g.place,
            models: g.models.map((m) => ({ ...m, efforts: m.efforts ?? [] })),
          }))}
          value={props.value ?? undefined}
          valueLabel={props.valueLabel}
          effort={props.effort ?? undefined}
          choosesEffort={props.onEffortChange !== undefined}
          unset={props.unset ? { label: props.unset.label, detail: props.unset.detail } : undefined}
          field={props.field}
          disabled={props.disabled}
          loading={props.loading}
          error={props.error}
          retries={props.onRetry !== undefined}
          source={props.source}
          pinned={props.pinned}
          pins={props.onPinnedChange !== undefined}
          pinSave={save()}
          showGroup={props.showGroup}
          showEffort={props.showEffort}
          searchFrom={props.searchFrom}
          recent={props.recent}
          groupLimit={props.groupLimit}
          customModel={props.onCustomModel !== undefined}
          customInput={props.customInput}
          manages={props.onManage !== undefined}
          scopes={props.scopes?.map((s) => ({ id: s.id, label: s.label }))}
          scope={props.scope}
          places={props.places?.map((p) => ({ id: p.id, label: p.label, dot: p.dot, loading: p.loading }))}
          place={props.place}
          folds={props.onSectionOpenChange !== undefined}
          closedSections={Object.entries(props.sectionOpen ?? {})
            .filter(([, open]) => open === false)
            .map(([section]) => section)}
          lead={props.triggerLead?.label}
          leadIcon={props.triggerLead?.icon ? () => props.triggerLead!.icon : undefined}
          scopeIcon={
            props.scopes?.some((s) => s.icon) ? (id: string) => props.scopes!.find((s) => s.id === id)?.icon : undefined
          }
          groupHeader={
            props.groups.some((g) => g.header) ? (id: string) => props.groups.find((g) => g.id === id)?.header : undefined
          }
          showGroupIcon={props.showGroupIcon}
          groupIcon={props.groups.some((g) => g.icon) ? (id: string) => props.groups.find((g) => g.id === id)?.icon : undefined}
          sectionIcon={
            props.groups.some((g) => g.sectionIcon)
              ? (section: string) => props.groups.find((g) => g.section === section && g.sectionIcon)?.sectionIcon
              : undefined
          }
          header={props.header ? () => words(props.header) : undefined}
          triggerEnd={props.triggerEnd ? () => words(props.triggerEnd) : undefined}
          keyboard={keyboardFrame().height}
          pages={props.pages?.map((pg) => ({
            id: pg.id,
            label: pg.label,
            detail: pg.detail,
            loading: pg.loading,
            groups: pg.groups.map((g) => ({
              id: g.id,
              label: g.label,
              section: g.section,
              models: g.models.map((m) => ({ ...m, efforts: m.efforts ?? [] })),
            })),
          }))}
          pageIcon={props.pages?.some((pg) => pg.icon) ? (id: string) => props.pages!.find((pg) => pg.id === id)?.icon : undefined}
          purposes={props.purposes?.map((x) => ({
            id: x.id,
            label: x.label,
            value: x.value ?? undefined,
            note: x.note,
            models: x.models.map((m) => ({ ...m, efforts: m.efforts ?? [] })),
            settings: x.settings ?? [],
          }))}
          purposeIcon={
            props.purposes?.some((x) => x.icon) ? (id: string) => props.purposes!.find((x) => x.id === id)?.icon : undefined
          }
          purposeEmpty={
            props.purposes?.some((x) => x.empty) ? (id: string) => words(props.purposes!.find((x) => x.id === id)?.empty) : undefined
          }
          scopesSubtitle={props.scopesSubtitle ? () => words(props.scopesSubtitle) : undefined}
          groupSubtitle={
            props.groups.some((g) => g.subtitle) ? (id: string) => words(props.groups.find((g) => g.id === id)?.subtitle) : undefined
          }
          groupLabelEnd={
            props.groups.some((g) => g.labelEnd)
              ? (id: string) => words(props.groups.find((g) => g.id === id)?.labelEnd)
              : undefined
          }
          open={props.open}
          defaultOpen={props.defaultOpen}
          testID={props.testID}
          class={props.class}
          labels={{
            title: props.labels?.title,
            unavailable: props.labels?.unavailable,
            search: props.labels?.search,
            empty: props.labels?.empty,
            none: props.labels?.none,
            effort: props.labels?.effort,
            done: props.labels?.done,
            retry: props.labels?.retry,
            loading: props.labels?.loading,
            pin: props.labels?.pin,
            unpin: props.labels?.unpin,
            saving: props.labels?.saving,
            saveFailed: props.labels?.saveFailed,
            manage: props.labels?.manage,
            recent: props.labels?.recent,
            groups: props.labels?.groups,
            customInput: props.labels?.customInput,
            scope: props.labels?.scope,
            places: props.labels?.places,
            back: props.labels?.back,
            cancel: props.labels?.cancel,
          }}
          onValueChange={(e) => props.onValueChange(e.id)}
          onEffortChange={(e) => props.onEffortChange?.(e.effort)}
          onUnsetSelect={() => props.unset?.onSelect()}
          onRetry={() => props.onRetry?.()}
          onPinnedChange={(e) => pin(e.pinned)}
          onManage={() => props.onManage?.()}
          onCustomModel={(e) =>
            props.onCustomModel?.(e.id, {
              ...(e.group ? { group: e.group } : {}),
              ...(e.scope ? { scope: e.scope } : {}),
              ...(e.place ? { place: e.place } : {}),
              ...(e.page ? { page: e.page } : {}),
            })
          }
          onScopeChange={(e) => props.onScopeChange?.(e.id)}
          onPageChange={(e) => props.onPageChange?.(e.page ?? null)}
          lazyPages={props.onPageChange !== undefined}
          onPurposeChange={(e) => props.onPurposeChange?.(e.purpose, e.model)}
          onPurposeSettingChange={(e) => props.onPurposeSettingChange?.(e.purpose, e.setting, e.value)}
          onPlaceChange={(e) => props.onPlaceChange?.(e.id)}
          onSectionOpenChange={(e) => props.onSectionOpenChange?.(e.section, e.open)}
          onOpenChange={(e) => props.onOpenChange?.(e.open, e.reason)}
        >
          {props.children}
        </native.ModelPicker>
  );
}
