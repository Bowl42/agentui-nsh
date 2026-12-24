// The TSX library's FolderPicker over agentui's Rust FolderPicker (gallery/ui-faces.tsx exports
// it): the Rust FolderPicker (a dialog, or a CoverPage on a touch-first screen) or, `embedded`,
// FolderPickerPanel, which embeds the Rust FilesViewer directly. The face keeps the picked folder
// (the TSX library's `selected` is where it opens), answers the panel's events with the TSX
// callbacks (loads with their abort signals, a new folder's promise, `canChoose`), and passes the
// keyboard's height a test's stand-in gives JS.
import { cleanup, computed, effect, keyboardFrame, signal } from "nsh";
import * as native from "agentui/native";
import { type ViewerFile } from "../src/components/files-viewer";
import { type FolderPickerProps } from "../src/components/folder-picker";

/** A file as Rust takes it: its data, without the TSX library's JSX. */
function plain(file: ViewerFile): native.ViewerFile {
  return {
    id: file.id,
    name: file.name,
    directory: file.directory ?? false,
    children: file.children?.map(plain),
    size: file.size,
    modified: file.modified,
    status: file.status,
    description: file.description,
    disabled: file.disabled ?? false,
  };
}

function findViewerFile(files: readonly ViewerFile[], id: string): ViewerFile | undefined {
  for (const file of files) {
    if (file.id === id) return file;
    if (file.children) {
      const found = findViewerFile(file.children, id);
      if (found) return found;
    }
  }
  return undefined;
}

type Ref = native.FolderPickerRef | native.FolderPickerPanelRef;

/** The TSX library's FolderPicker over agentui's Rust FolderPicker + embedded Rust FilesViewer. */
export function FolderPickerFace(props: FolderPickerProps) {
  let ref: Ref | undefined;
  const listing = signal<native.FolderPickerListing | undefined>(undefined);
  const picked = signal<string | null>(props.selected ?? null);
  let wasOpen = false;
  effect(() => {
    const open = props.open;
    if (open && !wasOpen) picked.set(props.selected ?? null);
    wasOpen = open;
  });
  const find = (id: string) => findViewerFile([props.folder], id);
  const loads = new Map<string, AbortController>();
  cleanup(() => {
    for (const controller of loads.values()) controller.abort();
    loads.clear();
  });
  const choosable = computed(() => {
    const id = listing()?.picked;
    const file = id ? find(id) : undefined;
    return !file || props.canChoose?.(file) !== false;
  });
  const select = (id: string) => {
    picked.set(id);
    const file = find(id);
    if (file) props.onSelect?.(file);
  };
  const labels = () => ({
    title: props.labels?.title ?? "Choose a folder",
    choose: props.labels?.choose ?? "Choose",
    cancel: props.labels?.cancel ?? "Cancel",
    newFolder: props.labels?.newFolder ?? "New folder",
    folderName: props.labels?.folderName ?? "Folder name",
    path: props.labels?.path ?? "Path",
    pathPlaceholder: props.labels?.typePath ?? "Type a path",
    places: props.labels?.places ?? "Places",
  });
  const places = () =>
    props.places?.map((place) => ({ id: place.id, name: place.name, icon: "Folder01" as const })) ?? [];
  const events = {
    onListingChange: (e: { listing: native.FolderPickerListing }) => listing.set(e.listing),
    onSelect: (e: { folder: native.ViewerFile }) => select(e.folder.id),
    onChoose: (e: { folder: native.ViewerFile }) => {
      props.onChoose(find(e.folder.id) ?? (e.folder as ViewerFile));
      props.onOpenChange(false);
    },
    // The TSX library resolved a typed path itself; agentui asks the app (`onNavigate`): a folder
    // of that path is gone to.
    onNavigate: (e: { path: string }) => {
      const file = find(e.path);
      if (file?.directory && file.id !== picked()) select(file.id);
      props.onNavigate?.(e.path);
    },
    onPlaceChange: (e: { id: string }) => {
      picked.set(null);
      props.onPlaceChange?.(e.id);
    },
    onCreateFolder: (e: { parent: native.ViewerFile; name: string }) => {
      Promise.resolve()
        .then(() => props.onCreateFolder?.(find(e.parent.id) ?? (e.parent as ViewerFile), e.name))
        .then(
          () => ref?.created(),
          (error) => ref?.createFailed(error instanceof Error ? error.message : String(error)),
        );
    },
    onLoad: (e: { folder: native.ViewerFile }) => {
      const id = e.folder.id;
      const controller = new AbortController();
      loads.set(id, controller);
      const finish = () => {
        if (loads.get(id) === controller) loads.delete(id);
        ref?.loaded(id);
      };
      try {
        const result = props.onLoad?.(find(id) ?? (e.folder as ViewerFile), { signal: controller.signal });
        if (result) void Promise.resolve(result).then(finish, finish);
      } catch {
        finish();
      }
    },
    onAbortLoad: (e: { id: string }) => {
      loads.get(e.id)?.abort();
      loads.delete(e.id);
    },
  };
  return (
    <If
      when={props.embedded}
      else={
        <native.FolderPicker
          ref={(r) => {
            ref = r;
          }}
          open={props.open}
          onOpenChange={(e) => props.onOpenChange(e.open)}
          keyboard={keyboardFrame().height}
          folder={plain(props.folder)}
          selected={picked()}
          files={props.files}
          view={props.view}
          defaultView={props.defaultView}
          places={places()}
          place={props.place ?? undefined}
          createsFolder={props.onCreateFolder !== undefined}
          status={props.status}
          choosable={choosable()}
          labels={labels()}
          {...events}
        />
      }
    >
      {() => (
        <native.FolderPickerPanel
          ref={(r) => {
            ref = r;
          }}
          autoFocus={props.autoFocus}
          cancels
          onCancel={() => props.onOpenChange(false)}
          folder={plain(props.folder)}
          selected={picked()}
          files={props.files}
          view={props.view}
          defaultView={props.defaultView}
          places={places()}
          place={props.place ?? undefined}
          createsFolder={props.onCreateFolder !== undefined}
          status={props.status}
          choosable={choosable()}
          labels={labels()}
          {...events}
        />
      )}
    </If>
  );
}
