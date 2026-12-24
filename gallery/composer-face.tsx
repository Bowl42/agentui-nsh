// The TSX library's single Composer as agentui's composition (gallery/ui-faces.tsx
// exports it): Composer, ComposerAttachments, ComposerEditor and ComposerToolbar
// with its tools and ComposerSubmit, all unconditionally backed by the Rust crate.
import { type JSX, Image, View, Picker, context, effect, signal, keyboardFrame } from "nsh";
import { composerAccepts, composerFileExtensions } from "agentui/native";
import * as native from "agentui/native";
import {
  type Composer as TsxComposer,
  type ComposerTakeover as TsxComposerTakeover,
  type ComposerActions,
  type ComposerAttachment,
  type ComposerLink,
  type ComposerMessageProps as TsxComposerMessageProps,
  type ComposerToolbarLayout,
  type ComposerValue,
} from "../src/components/composer";
import { type AttachmentLabels } from "../src/ui/attachment";

type TsxComposerProps = Parameters<typeof TsxComposer>[0];
type Part = NonNullable<Parameters<typeof native.Composer>[0]["value"]>[number];

type Upload = NonNullable<NonNullable<Part["attachment"]>["upload"]>;
// The TSX library's upload states as agentui's: uploading (its progress, or
// none; its detail, given, says what it does), a step after it
// (`processing`, said by its detail), failed (why).
const uploadOf = (part: ComposerAttachment, labels?: Partial<AttachmentLabels>): Upload | undefined =>
  part.state === "uploading"
    ? {
        progress: part.progress ?? undefined,
        status:
          part.detail ??
          (part.progress != null && labels?.progress
            ? labels.progress(Math.round(part.progress * 100))
            : labels?.uploading),
      }
    : part.state === "processing"
      ? { status: part.detail ?? labels?.processing ?? "Processing" }
      : part.state === "error"
        ? { error: part.detail ?? labels?.error ?? "Failed" }
        : undefined;

const toRust = (value: ComposerValue, attachmentLabels?: Partial<AttachmentLabels>): Part[] =>
  value.flatMap((part): Part[] =>
    typeof part === "string"
      ? [{ text: part }]
      : part.type === "attachment"
        ? [
            {
              attachment: {
                id: part.id,
                name: part.name,
                mime: part.mediaType,
                preview: part.preview,
                detail: part.detail,
                upload: uploadOf(part, attachmentLabels),
              },
            },
          ]
        : part.type === "mention"
          ? [{ mention: { id: part.id, label: part.label, trigger: part.trigger } }]
          : part.type === "link"
            ? [
                {
                  link: {
                    url: part.url,
                    // A resolving link's title is its address (the face's).
                    title: part.state === "resolving" ? undefined : part.title,
                    detail: part.detail,
                    icon: part.icon,
                    kind: part.kind,
                    description: part.description,
                    fetched: part.fetched,
                    image: (part as { image?: string }).image,
                    preview: !!part.preview,
                    resolving: part.state === "resolving",
                  },
                },
              ]
            : part.type === "quote"
              ? [{ quote: { id: (part as { id?: string }).id, text: part.text, source: part.source } }]
              : [],
  );

const plainTextOf = (value: ComposerValue): string =>
  value
    .map((part) => {
      if (typeof part === "string") return part;
      if (part.type === "mention") return `${part.trigger}${part.label}`;
      if (part.type === "link") return part.url;
      if (part.type === "quote")
        return `${part.text
          .split("\n")
          .map((line) => `> ${line}`)
          .join("\n")}\n\n`;
      return "";
    })
    .join("");

type TsxSuggestion = NonNullable<TsxComposerProps["suggestions"]>[number];
type Suggestion = NonNullable<Parameters<typeof native.Composer>[0]["suggestions"]>[number];

// A suggestion's `execute` is a JS callback: Rust says it runs (`executes`)
// and gives back its id.
const toSuggestion = (item: TsxSuggestion): Suggestion => ({
  id: item.id,
  label: item.label,
  trigger: item.trigger,
  detail: item.detail,
  description: item.description,
  icon: item.icon as native.IconName | undefined,
  group: item.group,
  opens: item.opens?.map(toSuggestion),
  executes: item.execute !== undefined,
});
const findSuggestion = (items: readonly TsxSuggestion[], id: string): TsxSuggestion | undefined => {
  for (const item of items) {
    if (item.id === id) return item;
    const inner = item.opens && findSuggestion(item.opens, id);
    if (inner) return inner;
  }
  return undefined;
};

// The TSX library's voice labels as agentui's (its own words where they
// differ from agentui's defaults).
type TsxVoice = NonNullable<TsxComposerProps["voiceInput"]>;
const voiceLabels = (labels: TsxVoice["labels"] = {}) => ({
  record: labels.start ?? "Voice input",
  recording: labels.recordingStatus ?? "Recording",
  cancel: labels.cancel ?? "Cancel recording",
  finish: labels.done ?? "Done",
  listening: labels.recording ?? "Listening…",
  failed: labels.failed ?? "Transcription failed",
  retry: labels.retry ?? "Retry",
  slide: labels.cancelHeld ?? "Cancel",
  release: labels.releaseToCancel ?? "Release to cancel",
  denied: labels.denied ?? "Microphone access is off: allow it in system settings",
  noMicrophone: labels.missing ?? "No microphone found",
  unavailable: labels.unavailable ?? "Voice input is unavailable",
  dismiss: labels.dismiss ?? "Dismiss",
  input: labels.chooseInput ?? "Choose microphone",
  systemDefault: labels.defaultInput ?? "System default",
  ready: labels.ready ?? "Microphone ready",
  starting: labels.startingDescription ?? "Starting the microphone",
  startingStatus: labels.starting ?? "Starting…",
  releaseToSend: labels.releaseToSend ?? "Release to send",
  cancelHeld: labels.cancelHeld ?? "Cancel",
  edit: labels.edit ?? "Edit",
  releaseToEdit: labels.releaseToEdit ?? "Release to edit",
  shortcut: (labels as { shortcut?: string }).shortcut,
  escape: (labels as { escape?: string }).escape ?? "Esc to cancel",
});
// The app's recorder answers the Rust mic: its promises settle a take.
const voiceError = (error: unknown) =>
  error instanceof Error && error.name === "NotAllowedError"
    ? "denied"
    : error instanceof Error && error.name === "NotFoundError"
      ? "missing"
      : "unavailable";

// A face composer inside a face takeover: Rust contexts do not cross the
// JS between them, so the faces tell each other (agentui's takeover
// context): typing and sending, and the focus back as the request goes.
type TakeoverLink = { typed: () => void; release: () => void; register: (focus: () => void) => void };
const TakeoverContext = context<TakeoverLink | undefined>(undefined);

type ComposerFaceProps = Omit<TsxComposerProps, "onValueChange"> & {
  /**
   * Wrapping `u32` revision echoed back by an async controlled parent (React
   * Native's `mostRecentEventCount`, matching `nsh`'s `InputValue::count`).
   * Only `Composer` allocates revisions and delivers `(value, revision)` on
   * every `onValueChange`. Echo back the latest revision seen paired with your
   * value; never increment revisions in the parent. Omit for synchronous callers.
   */
  valueRevision?: number;
  onValueChange: (value: ComposerValue, revision?: number) => void;
};

export function ComposerFace(props: ComposerFaceProps): JSX.Element {
  let ref: native.ComposerRef | undefined;
  const takeover = TakeoverContext();
  takeover?.register(() => ref?.focus());
  let voiceRef: native.ComposerVoiceRef | undefined;
  const voiceStart = async (take: number) => {
    try {
      await props.voiceInput?.onStart();
      voiceRef?.started(take);
    } catch (error) {
      voiceRef?.startFailed(take, voiceError(error));
    }
  };
  const voiceFinish = async (take: number) => {
    try {
      const words = await props.voiceInput?.onFinish();
      voiceRef?.finished(take, typeof words === "string" ? words : undefined);
    } catch {
      voiceRef?.finishFailed(take);
    }
  };
  // Mirror Rust's single-allocator reconciliation (`rev === currentRevision`)
  // so JS-side consumers (Save Secret, detectSecret, attachment lookups,
  // maxFiles, wordCount) read the accepted draft rather than stale props.value.
  let currentRevision = props.valueRevision ?? 0;
  const acceptedDraft = signal<ComposerValue>(props.value);
  effect(() => {
    const rev = props.valueRevision;
    const incoming = props.value;
    if (rev === undefined) return;
    if (rev === currentRevision) {
      acceptedDraft.set(incoming);
    }
  });
  const reconciled = () => (props.valueRevision === undefined ? props.value : acceptedDraft());
  // Back to the TSX value: a file keeps the object the app gave (its detail,
  // its upload state).
  // Files the app made (`onAddFiles`) before they reach the value: read
  // back as the objects it gave.
  const made = new Map<string, ComposerAttachment>();
  const fromRust = (parts: Part[]): ComposerValue => {
    const current = reconciled();
    return parts.map((part) => {
      if (part.attachment) {
        const id = part.attachment.id;
        return (
          current.find(
            (old): old is ComposerAttachment => typeof old !== "string" && old.type === "attachment" && old.id === id,
          ) ??
          made.get(id) ?? {
            type: "attachment" as const,
            id,
            name: part.attachment.name,
            mediaType: part.attachment.mime ?? undefined,
          }
        );
      }
      if (part.link) {
        // The TSX library's shape: a resolving link titled by its address.
        const l = part.link;
        if (l.resolving)
          return {
            type: "link" as const,
            url: l.url,
            title: l.url.replace(/^https?:\/\//, ""),
            state: "resolving" as const,
            ...(l.preview ? { preview: true } : {}),
          };
        const link: ComposerLink = { type: "link", url: l.url };
        for (const key of ["title", "detail", "icon", "kind", "description", "fetched"] as const)
          if (l[key] != null) link[key] = l[key]!;
        if (l.image != null) (link as { image?: string }).image = l.image;
        if (l.preview) link.preview = true;
        return link;
      }
      if (part.quote) {
        const text = part.quote.text;
        return (
          current.find((old) => typeof old !== "string" && old.type === "quote" && old.text === text) ?? {
            type: "quote" as const,
            ...(part.quote.id != null ? { id: part.quote.id } : {}),
            text,
            source: part.quote.source ?? undefined,
          }
        );
      }
      if (part.mention)
        return {
          type: "mention" as const,
          id: part.mention.id,
          label: part.mention.label,
          trigger: part.mention.trigger,
        };
      return part.text ?? "";
    });
  };
  const files = () =>
    reconciled().filter((part): part is ComposerAttachment => typeof part !== "string" && part.type === "attachment");
  const running = () => props.status === "running" || props.status === "stopping";
  const canAttach = () => !props.disabled && (props.maxFiles === undefined || files().length < props.maxFiles);
  const labels = () => props.labels ?? {};
  // The app's detection; a secret kept as text is not offered again.
  const kept = signal<string[]>([]);
  const secret = () => {
    const text = reconciled()
      .filter((part): part is string => typeof part === "string")
      .join("");
    const found = props.detectSecret?.(text);
    return found && !kept().includes(found.text) ? found : null;
  };
  // Saving: the app's parts in the secret's place (the TSX library's), applied
  // through Rust `replace` so it allocates a fresh single-allocator revision
  // and delayed pre-save echoes cannot restore the unsaved secret.
  const saveSecret = (found: { text: string; name: string }) => {
    const current = reconciled();
    if (!current.some((part) => typeof part === "string" && part.includes(found.text))) return;
    const replacement = props.onSaveSecret?.(found);
    if (!replacement) return;
    for (const part of replacement) {
      if (typeof part !== "string" && part.type === "attachment") made.set(part.id, part);
    }
    let replaced = false;
    // As the editor reads it back: its chips in the value's shape.
    const next = current.flatMap((part): ComposerValue => {
      if (replaced || typeof part !== "string") return [part];
      const at = part.indexOf(found.text);
      if (at < 0) return [part];
      replaced = true;
      return [part.slice(0, at), ...replacement, part.slice(at + found.text.length)].filter((piece) => piece !== "");
    });
    if (!replaced) return;
    if (ref) {
      ref.replace(toRust(next, props.attachmentLabels));
    } else {
      const replacedValue = fromRust(toRust(next, props.attachmentLabels));
      if (props.valueRevision !== undefined) props.onValueChange(replacedValue, currentRevision);
      else props.onValueChange(replacedValue);
    }
  };
  // Files: the app makes their parts (`onAddFiles`, the TSX library's),
  // which go at the caret with a space after each (inline), or in the row.
  const fileError = signal("");
  const failed = () => fileError.set(labels().filePickerFailed ?? "The files could not be opened.");
  const toFile = (file: { name: string; mime: string; data: ArrayLike<number> }) =>
    new File([new Uint8Array(Array.from(file.data))], file.name, { type: file.mime });
  const addFiles = async (files: File[], inline: boolean, tail = "", uris?: string[]) => {
    if (!props.onAddFiles) return;
    const accepted = files.filter((file) => composerAccepts(file, props.accept));
    const rejected = files.filter((file) => !composerAccepts(file, props.accept));
    try {
      const parts = uris?.length
        ? await props.onAddFiles(accepted, rejected, uris)
        : await props.onAddFiles(accepted, rejected);
      for (const part of parts) made.set(part.id, part);
      fileError.set("");
      if (inline && props.attachmentPlacement === "inline")
        ref?.insert(toRust([...parts.flatMap((part): ComposerValue => [part, " "]), ...(tail ? [tail] : [])]));
      else {
        ref?.attach(toRust(parts));
        if (tail) ref?.insert([{ text: tail }]);
      }
    } catch {
      failed();
    }
  };
  const pickFiles = async () => {
    if (!canAttach()) return;
    if (props.onAttach) {
      props.onAttach();
      return;
    }
    if (!props.onAddFiles) return;
    try {
      if (props.pickFiles) {
        const files = await props.pickFiles();
        if (files.length) await addFiles(files, true);
        return;
      }
      const extensions = composerFileExtensions(props.accept);
      const chosen = await Picker.pickFiles({
        multiple: true,
        filters: extensions.length ? [{ name: labels().fileTypes ?? "Attachments", extensions }] : undefined,
      });
      if (chosen.some((item) => !item.file)) failed();
      const files = chosen.flatMap((item) => (item.file ? [item.file] : []));
      if (files.length) await addFiles(files, true);
    } catch {
      failed();
    }
  };
  const paste = (text: string, html: string, files: File[], code = false, uris: string[] = []) => {
    let taken = false;
    props.onPaste?.({ text, html, files, uris, preventDefault: () => (taken = true) });
    if (taken) return;
    if ((files.length || uris.length) && props.onAddFiles) {
      void addFiles(files, true, text, uris);
      return;
    }
    const pasted = labels().pastedFile ?? "Pasted text.txt";
    // In code, text stays text (agentui's `inFence`).
    if (
      !code &&
      props.onAddFiles &&
      props.pasteAsFile &&
      text.length >= props.pasteAsFile.minLength &&
      composerAccepts({ name: pasted, type: "text/plain" }, props.accept)
    ) {
      void addFiles([new File([text], pasted, { type: "text/plain" })], true);
      return;
    }
    if (text) ref?.insert([{ text }]);
  };
  const drop = async (event: {
    uris: string[];
    mimeTypes: string[];
    files: { name: string; mime: string; data: ArrayLike<number> }[];
    inline: boolean;
  }) => {
    let taken = false;
    props.onDrop?.({
      uris: event.uris,
      mimeTypes: event.mimeTypes,
      files: [],
      preventDefault: () => (taken = true),
    } as unknown as Parameters<NonNullable<TsxComposerProps["onDrop"]>>[0]);
    if (taken || props.disabled || !props.onAddFiles) return;
    try {
      const files = event.files.length
        ? event.files.map(toFile)
        : await props.readDroppedFiles?.(event.uris, event.mimeTypes);
      if (!files) failed();
      if (files?.length) await addFiles(files, event.inline);
    } catch {
      failed();
    }
  };
  const actions: ComposerActions = {
    insert: (value) => ref?.insert(toRust(value)),
    focus: () => ref?.focus(),
    pickFiles: () => void pickFiles(),
    setSelection: (start, end = start) => ref?.setSelection(start, end),
  };
  props.actions?.(actions);
  // Talk (`voiceMode`): agentui's VoiceMode bar in the composer's place,
  // the draft kept (the app swaps them in agentui).
  const talk = () => props.voiceMode;
  // The TSX library's `renderToolbar` layout, from the Rust row's measure: the
  // composer's width and how far its tools folded (agentui's useToolbarFold).
  const toolbarWidth = signal(0);
  const toolbarLevel = signal<0 | 1 | 2>(0);
  const toolbarLayout: ComposerToolbarLayout = {
    get compact() {
      return toolbarWidth() < 512 || toolbarLevel() > 0;
    },
    get folded() {
      return toolbarWidth() < 384 || toolbarLevel() > 0;
    },
    get level() {
      return toolbarLevel();
    },
    get showHint() {
      return toolbarWidth() >= 576 && toolbarLevel() === 0;
    },
  };
  return (
    <>
      <If when={talk()}>
        <native.VoiceMode
          state={talk()!.state}
          level={talk()?.level ?? 0}
          muted={!!talk()?.muted}
          variant="bar"
          interruptible={talk()?.onInterrupt !== undefined}
          labels={talk()?.labels}
          onMutedChange={(e) => talk()?.onMutedChange?.(e.value)}
          onInterrupt={() => talk()?.onInterrupt?.()}
        >
          <native.VoiceModeOrb />
          <native.VoiceModeStatus />
          <native.VoiceModeCaptions>
            <Each of={talk()?.captions ?? []}>
              {(caption) => (
                <native.VoiceModeCaption speaker={caption().speaker} interim={!!caption().interim}>
                  {caption().text}
                </native.VoiceModeCaption>
              )}
            </Each>
          </native.VoiceModeCaptions>
          <native.VoiceModeControls>
            <native.VoiceModeMute />
            <native.VoiceModeEnd
              onPress={() => {
                talk()?.onEnd?.();
                setTimeout(() => ref?.focus(), 0);
              }}
            />
          </native.VoiceModeControls>
        </native.VoiceMode>
      </If>
      <native.Composer
        ref={(r) => {
          ref = r;
        }}
        testID={props.testID}
        class={talk() ? `${props.class ?? ""} hidden` : props.class}
        value={props.valueRevision === undefined ? toRust(props.value, props.attachmentLabels) : undefined}
        revisionedValue={
          props.valueRevision !== undefined
            ? { value: toRust(props.value, props.attachmentLabels), revision: props.valueRevision }
            : undefined
        }
        popups={props.popups === "trigger" ? "trigger" : "composer"}
        wordCount={props.countWords ? props.countWords(plainTextOf(reconciled())) : undefined}
        status={props.status}
        // Without follow-ups, a running response is only stopped (agentui:
        // while it runs, a submit it cannot send is the stop).
        submitDisabled={!!props.submitDisabled || (running() && !props.followUps && !props.editing)}
        followUp={props.followUp}
        disabled={props.disabled}
        submitOnEnter={props.submitOnEnter}
        editing={props.editing ? "sent" : "none"}
        cancellable={props.onCancelEdit !== undefined}
        error={props.error ?? (fileError() || undefined)}
        retryable={props.onRetry !== undefined}
        labels={{
          submit: labels().submit,
          stop: labels().stop,
          queue: labels().queue,
          steer: labels().steer,
          update: labels().update,
          input: labels().message,
          cancel: labels().cancel,
          editing: labels().editing,
          retry: labels().retry,
          tools: labels().tools,
          // The TSX library's folded button is its `tools`; agentui's is ComposerOptions.
          options: props.labels?.tools ?? "Options",
          expand: labels().expand,
          collapse: labels().collapse,
          draft: labels().draft,
          write: labels().write,
          preview: labels().preview,
          upload: labels().upload,
          suggestions: labels().suggestions,
          suggestionsLoading: labels().suggestionsLoading,
          suggestionsFailed: labels().suggestionsFailed,
          suggestionsEmpty: labels().suggestionsEmpty,
          drop: (labels() as { drop?: string }).drop,
          dropDetail: (labels() as { dropDetail?: string }).dropDetail,
        }}
        oneLine={props.oneLine}
        foldTools={!!props.foldTools}
        expandable={props.expandable !== false}
        secret={secret()}
        secretSavable={props.onSaveSecret !== undefined}
        onKeepSecret={(e) => kept.set([...kept(), e.secret.text])}
        onSaveSecret={(e) => saveSecret(e.secret)}
        history={(props.history ?? []).map((item) => toRust(item))}
        context={props.context}
        popupOpen={!!props.popupOpen}
        shelves={props.shelves}
        suggestions={(props.suggestions ?? []).map(toSuggestion)}
        suggestionStatus={props.suggestionStatus}
        suggestionTitles={Object.entries(props.suggestionTitles ?? {}).map(([trigger, title]) => ({ trigger, title }))}
        onSuggestionExecute={(e) => findSuggestion(props.suggestions ?? [], e.id)?.execute?.()}
        onSuggestionPathChange={(e) => props.onSuggestionPathChange?.(e.path)}
        onSuggestionQueryChange={(e) => props.onSuggestionQueryChange?.(e.query ?? null)}
        toolItems={(props.toolItems ?? []).map((item) => ({
          id: item.id,
          label: item.label,
          value: item.value,
          icon: item.icon as native.IconName | undefined,
          disabled: !!item.disabled,
          content: item.content !== undefined,
        }))}
        renderToolContent={
          props.toolItems?.some((item) => item.content !== undefined)
            ? (id) => props.toolItems?.find((item) => item.id === id)?.content ?? <View />
            : undefined
        }
        attachable={props.onAttach !== undefined || props.onAddFiles !== undefined}
        attachmentPlacement={props.attachmentPlacement === "inline" ? "inline" : "row"}
        pasteBehavior={props.onPaste || props.onAddFiles || props.pasteAsFile ? "report" : "insert"}
        onPaste={(e) =>
          paste(e.paste.text, e.paste.html, e.paste.files.map(toFile), e.paste.code, e.paste.uris)
        }
        onDropFiles={(e) => void drop(e.drop)}
        attachDisabled={!canAttach()}
        onToolPress={(e) => props.toolItems?.find((item) => item.id === e.id)?.onPress?.()}
        onTyped={() => takeover?.typed()}
        onValueChange={(e) => {
          const next = fromRust(e.value);
          currentRevision = e.revision;
          acceptedDraft.set(next);
          if (props.valueRevision !== undefined) {
            props.onValueChange(next, e.revision);
          } else {
            props.onValueChange(next);
          }
        }}
        onSubmit={(e) => {
          takeover?.release();
          props.onSubmit(fromRust(e.submission.value), {
            interrupt: e.submission.interrupt,
            followUp: e.submission.followUp,
            talk: e.submission.talk,
          });
        }}
        onStop={() => props.onStop?.()}
        onCancelEdit={() => props.onCancelEdit?.()}
        onRetry={() => props.onRetry?.()}
        onAttach={() => actions.pickFiles()}
        opensAttachments={props.onOpenAttachment !== undefined}
        retriesAttachments={props.onRetryAttachment !== undefined}
        onOpenAttachment={(e) => {
          const part = files().find((file) => file.id === e.id);
          if (part) props.onOpenAttachment?.(part);
        }}
        onRetryAttachment={(e) => {
          const part = files().find((file) => file.id === e.id);
          if (part) props.onRetryAttachment?.(part);
        }}
        // Of the preview's Markdown props, its heading offset, math and codeWrap.
        previewHeadingOffset={props.previewProps?.headingOffset ?? 0}
        previewMath={!!(props.previewProps as { math?: boolean } | undefined)?.math}
        previewCodeWrap={!!(props.previewProps as { codeWrap?: boolean } | undefined)?.codeWrap}
        completion={props.completion}
        onCompletionAccept={() => props.onCompletionAccepted?.()}
        resolvesLinks={props.resolveLink !== undefined}
        onResolveLink={(e) => {
          const url = e.url;
          props.resolveLink?.(url).then(
            (link) => ref?.resolved(url, link ? toRust([link])[0]?.link : undefined),
            () => ref?.resolved(url, undefined),
          );
        }}
        opensLinks={props.onOpenLink !== undefined}
        onOpenLink={(e) => {
          const part = fromRust([{ link: e.link }])[0];
          if (typeof part !== "string" && part.type === "link") props.onOpenLink?.(part);
        }}
        opensQuotes={props.onOpenQuote !== undefined}
        onOpenQuote={(e) => {
          const part = fromRust([{ quote: e.quote }])[0];
          if (typeof part !== "string" && part.type === "quote") props.onOpenQuote?.(part);
        }}
        // The app's icon, its site's icon, or agentui's globe where it gives none.
        renderLinkIcon={
          props.renderLinkIcon
            ? (link) => {
                const part = fromRust([{ link }])[0];
                const custom =
                  typeof part !== "string" && part.type === "link" ? props.renderLinkIcon?.(part) : undefined;
                if (custom !== undefined && custom !== null) return custom;
                if (link.icon) return <Image src={link.icon} class="size-4 rounded-(--radius-xs)" />;
                return <native.Icon name="Globe02" size="sm" />;
              }
            : undefined
        }
      >
        <native.ComposerAttachments variant={props.attachmentVariant === "chip" ? "chip" : "card"} />
        <native.ComposerEditor placeholder={props.placeholder} />
        <native.ComposerToolbar>
          <native.ComposerTools keep>
            <If when={props.onAttach || props.onAddFiles}>
              <native.ComposerButton
                accessibilityLabel={labels().attach ?? "Attach files"}
                disabled={!canAttach()}
                onPress={() => actions.pickFiles()}
              >
                <native.Icon name="Add01" />
              </native.ComposerButton>
            </If>
          </native.ComposerTools>
          <If
            when={props.renderToolbar}
            else={
              <>
                <native.ComposerTools>{props.tools}</native.ComposerTools>
                <native.ComposerHistoryHint />
                <If when={props.pinned}>
                  <native.ComposerPinned>{props.pinned}</native.ComposerPinned>
                </If>
                <native.ComposerSpacer />
              </>
            }
          >
            <native.ComposerTools
              measure
              onLayoutChange={(e) => {
                toolbarWidth.set(e.width);
                toolbarLevel.set(e.level as 0 | 1 | 2);
              }}
            >
              {props.renderToolbar?.(toolbarLayout)}
            </native.ComposerTools>
          </If>
          <If when={props.trailing !== undefined}>
            <native.ComposerPinned>
              <View testID={`${props.testID ?? "composer"}:trailing`} class="flex-row items-center gap-0.5 shrink-0">
                {props.trailing}
              </View>
            </native.ComposerPinned>
          </If>
          <If when={props.voice && !props.voiceInput}>
            <native.ComposerVoiceSlot>{props.voice}</native.ComposerVoiceSlot>
          </If>
          <If when={props.voiceInput}>
            <native.ComposerVoice
              ref={(r) => {
                voiceRef = r;
              }}
              transcript={props.voiceInput?.transcript}
              interim={props.voiceInput?.interim}
              live={!!props.voiceInput?.live}
              ready={!!props.voiceInput?.ready}
              inputs={props.voiceInput?.inputs}
              input={props.voiceInput?.input ?? ""}
              level={props.voiceInput?.level ?? 0}
              levels={(props.voiceInput as { levels?: number[] } | undefined)?.levels}
              shortcut={(props.voiceInput as { shortcut?: string } | undefined)?.shortcut}
              duration={props.voiceInput?.duration}
              maxDuration={props.voiceInput?.maxDuration}
              submitOnFinish={
                (props.voiceInput?.submitOnFinish as boolean | "hold" | undefined) === true
                  ? "always"
                  : props.voiceInput?.submitOnFinish === "hold"
                    ? "hold"
                    : "never"
              }
              holdToTalk={!!props.holdToTalk}
              holdToTalkDelay={props.holdToTalkDelay ?? 600}
              // The keyboard as nsh's JS sees it (a test's stand-in for it
              // reaches only JS).
              keyboardUp={keyboardFrame().height > 0}
              labels={voiceLabels(props.voiceInput?.labels)}
              onStart={(e) => void voiceStart(e.take)}
              onFinish={(e) => void voiceFinish(e.take)}
              onCancel={() => props.voiceInput?.onCancel?.()}
              onInputChange={(e) => props.voiceInput?.onInputChange?.(e.id)}
              onInputsOpen={() => props.voiceInput?.onInputsOpen?.()}
            />
          </If>
          <native.ComposerSubmit reason={props.submitReason} reasonElsewhere={!!props.renderToolbar} />
        </native.ComposerToolbar>
      </native.Composer>
    </>
  );
}

// The TSX library's ComposerTakeover over agentui's (Rust): its callbacks
// given are flags, `initialFocus` the app's focus on `Reveal`.
export function ComposerTakeoverFace(props: Parameters<typeof TsxComposerTakeover>[0]): JSX.Element {
  let ref: native.ComposerTakeoverRef | undefined;
  let focus: (() => void) | undefined;
  const link: TakeoverLink = {
    typed: () => ref?.typed(),
    release: () => ref?.release(),
    register: (next) => {
      focus = next;
    },
  };
  return (
    <TakeoverContext.Provider value={link}>
      <native.ComposerTakeover
        ref={(r) => {
          ref = r;
        }}
        onHide={() => focus?.()}
        request={props.request}
        requestId={props.requestId}
        status={props.status}
        stoppable={props.onStop !== undefined}
        aside={!!props.aside}
        canSetAside={props.onAsideChange !== undefined}
        holdWhileTyping={props.holdWhileTyping === false ? 0 : (props.holdWhileTyping ?? 1500)}
        focusesRequest={props.initialFocus === undefined}
        labels={{
          held: props.labels?.held,
          stop: props.labels?.stop,
          setAside: props.labels?.setAside,
          resume: props.labels?.resume,
        }}
        onStop={() => props.onStop?.()}
        onAsideChange={(e) => props.onAsideChange?.(e.aside)}
        onReveal={() => props.initialFocus?.()?.focus()}
      >
        {props.children}
      </native.ComposerTakeover>
    </TakeoverContext.Provider>
  );
}

// Converts a single Rust ComposerPart back into a TSX ComposerValue item for
// ComposerMessage events (onOpen / onOpenLink / renderLinkIcon).
function chipFromRust(part: Part): ComposerValue[number] {
  if (part.attachment) {
    return {
      type: "attachment",
      id: part.attachment.id,
      name: part.attachment.name,
      mediaType: part.attachment.mime ?? undefined,
      preview: part.attachment.preview ?? undefined,
      detail: part.attachment.detail ?? undefined,
    };
  }
  if (part.link) {
    const l = part.link;
    const link: ComposerLink = { type: "link", url: l.url };
    for (const key of ["title", "detail", "icon", "kind", "description", "fetched"] as const)
      if (l[key] != null) link[key] = l[key]!;
    if (l.preview) link.preview = true;
    return link;
  }
  if (part.quote) {
    return {
      type: "quote",
      text: part.quote.text,
      source: part.quote.source ?? undefined,
    };
  }
  if (part.mention) {
    return {
      type: "mention",
      id: part.mention.id,
      label: part.mention.label,
      trigger: part.mention.trigger,
    };
  }
  return part.text ?? "";
}

// The TSX library's ComposerMessage over Rust native.ComposerMessage.
export function ComposerMessageFace(props: TsxComposerMessageProps): JSX.Element {
  return (
    <native.ComposerMessage
      value={toRust(props.value)}
      opens={props.onOpen !== undefined}
      opensLinks={props.onOpenLink !== undefined}
      longTextLabels={
        props.longTextLabels?.longRunCopy
          ? { longRunCopy: props.longTextLabels.longRunCopy }
          : undefined
      }
      testID={props.testID}
      class={props.class}
      onOpen={(e) => {
        const part = chipFromRust(e.part);
        if (typeof part !== "string") props.onOpen?.(part);
      }}
      onOpenLink={(e) => {
        const part = chipFromRust({ link: e.link });
        if (typeof part !== "string" && part.type === "link") props.onOpenLink?.(part);
      }}
      renderLinkIcon={
        props.renderLinkIcon
          ? (link) => {
              const part = chipFromRust({ link });
              return (
                (typeof part !== "string" && part.type === "link" ? props.renderLinkIcon?.(part) : undefined) ?? (
                  <native.Icon name="Link01" size="sm" />
                )
              );
            }
          : undefined
      }
    />
  );
}
