# Changelog

## 0.1.41

First public release of `agentui-nsh`, licensed under the MIT License (see
[LICENSE](LICENSE) and [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)).

### Library and packaging

- Ships the Rust `nshm` library from the root `agentui-nsh` package targeting
  `nsh` `=0.8.1` (Rust edition 2024):
  - Rust apps depend on `agentui-nsh` directly (`agentui::ui`,
    `agentui::components`, `agentui::theme`, `agentui::scroll`) with no
    JavaScript runtime.
  - TSX apps import the registered native module from `agentui/native`.
- Implements all 142 `agentui` components (tracked in [parity.json](parity.json)
  against `agentui` `v0.1.59`):
  - **UI primitives:** buttons, badges, inputs, textareas, selects, comboboxes,
    dialogs, alert dialogs, sheets, drawers, popovers, hover cards, menus,
    command palette, tabs, accordion, calendar, carousel, charts, tables,
    tooltips, toasts, sliders, progress, skeletons, and questionnaires.
  - **Conversation and reading:** virtualized `MessageScroller`, `AgentTurn`,
    `AgentEvent`, `AgentRequest`, `AgentLaunch`, `PlanCard`, `TodoList`,
    `UserMessage`, `Markdown` (with headings, math, search, and caller diagram
    hooks), `CodeBlock` / `CodeChunks` (with incremental `syntect` syntax
    highlighting), `DiffBlock`, `ConversationFind`, `ConversationMinimap`,
    `MessageOutline`, `MessageReader`, and `SelectionActions`.
  - **Composer and pickers:** rich `Composer` (attachments, native drop and
    Finder-paste file access, mixed text+file paste preservation, expanded
    writing and Markdown preview, suggestions, queue, voice controls, takeover),
    `ComposerSelect`, `ModelPicker`, `ProjectPicker`, `FolderPicker`,
    `FieldDialog`, `UsageMeter`, and `VoiceMode`.
  - **Viewers and app shell:** `Viewer`, `ViewerOverlay`, `Browser` (web and
    remote panes), `FilesViewer`, `CodeViewer`, `TerminalViewer`,
    `TableViewer`, `TablePreview`, `PdfViewer`, `MediaViewer`, `MediaGallery`,
    `ImageEditor`, `ImageComparison`, `PictureInPicture`, `QrCode`, and the
    `AgentApp` desktop/mobile shell (`AgentAppSidebar`, `AgentAppRail`,
    `AgentAppProject`, `AuthPage`, `CoverPage`, `Connection`).
- Includes evaluated theme tokens (`theme.json` and `agentui::theme`) and 164
  bundled Hugeicons Free Icons (`agentui::ui::IconName`).
- Scroll views and lists default to `KeyboardTaps::Handled` (also exposed via
  `agentui::scroll::scroll()` and `agentui::scroll::virtual_list()`), and phone
  bottom dialogs stay above the software keyboard. Apps wrapping components in
  their own `Scroll` should also set `keyboardShouldPersistTaps="handled"`
  (TSX) or `.keyboard_taps(KeyboardTaps::Handled)` (Rust).
- Includes the interactive component gallery (`gallery/`), a pure-Rust chat
  example (`examples/chat-rs`), a TSX consumer example (`examples/consumer-app`),
  and benchmark/scroll suites (`bench/`, `spike/scroll/`).

### Platform support and known limitations

- macOS is the verified native platform; headless tests run anywhere `nsh`
  runs. Full iOS, Android, physical-device, and VoiceOver verification are not
  yet complete.
- Component-level differences and native `nsh` constraints are recorded per
  component in [parity.json](parity.json).
