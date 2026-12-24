import { type ViewerFile } from "./files-viewer";

export type FolderPickerPlace = { id: string; name: string };

export type FolderPickerProps = {
  view?: "list" | "columns";
  defaultView?: "list" | "columns";
  places?: readonly FolderPickerPlace[];
  place?: string | null;
  onPlaceChange?: (id: string) => void;
  onCreateFolder?: (parent: ViewerFile, name: string) => Promise<void> | void;
  open: boolean;
  embedded?: boolean;
  autoFocus?: boolean;
  onOpenChange: (open: boolean) => void;
  folder: ViewerFile;
  selected?: string | null;
  onSelect?: (folder: ViewerFile) => void;
  onChoose: (folder: ViewerFile) => void;
  canChoose?: (folder: ViewerFile) => boolean;
  onNavigate?: (path: string) => void;
  onLoad?: (folder: ViewerFile, options: { signal: AbortSignal }) => Promise<void> | void;
  files?: "hidden" | "dimmed";
  status?: string;
  labels?: {
    places?: string;
    typePath?: string;
    newFolder?: string;
    folderName?: string;
    create?: string;
    title?: string;
    path?: string;
    choose?: string;
    cancel?: string;
    invalidPath?: string;
  };
};
