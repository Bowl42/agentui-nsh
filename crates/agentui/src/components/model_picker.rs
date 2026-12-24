//! ModelPicker: agentui's `src/components/model-picker.tsx`, written by
//! hand. agentui's
//! picker is a ComposerSelect page holding cmdk's Command: here the crate's
//! ComposerSelect parts around nsh-base's `command`, at agentui's
//! `searchLook`, its rows agentui's ModelLabel and Detail. All of it: one
//! list or a search, the rail of groups (its sections, folding where the
//! app says) beside the shown group's pane, recent models, `groupLimit`,
//! custom ids, scopes and places, pages of further groups, the purposes
//! and their settings, a touch-first screen's page (group cards, a group's
//! page, the scopes' page; the scope, place, model and thinking held until
//! Done), the thinking (a slider, a switch, or steps on a touch screen),
//! and the foot. The app's nodes are renderers keyed by id.
// tsx2rs-override: src/components/model-picker.tsx#ModelPicker
// source-sha256: 1037084e0015dfe5eddce5a636c401d25c0620b17234b24d6ee8901eb9d55e8b
// source-rev: 52c651d

use std::rc::Rc;

use nsh_base::{CommandApi, CommandEntry, CommandGroup, CommandItem};
use nsh_core::{LineHeight, LiveRegion, element::StyleRefinement, prelude::*};

use crate::scroll::scroll;
use crate::{
    components::composer_select::{
        ComposerSelectCx, ComposerSelectEvent, composer_select, composer_select_content,
        composer_select_row, composer_select_trigger, composer_select_value, reason,
    },
    func::Func,
    theme::{color, number},
    ui::{
        button::{ButtonSize, ButtonVariant, button},
        icon::{IconName, glyph_stroked},
    },
};

/// A named thinking step (agentui's `ModelEffort`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelEffort {
    /// What the app calls it.
    pub value: SharedString,
    /// Its name.
    pub label: SharedString,
}

/// A model (agentui's `ModelOption`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelOption {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Words at its row's end, shown on the highlighted row.
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// A tag after its name: its route.
    #[prop(skip_none)]
    pub badge: Option<SharedString>,
    /// Its thinking steps.
    #[prop(default)]
    pub efforts: Vec<ModelEffort>,
    /// The step it uses unless one is chosen.
    #[prop(skip_none)]
    pub default_effort: Option<SharedString>,
    /// Thinking only turns on or off: a switch.
    #[prop(default)]
    pub effort_toggle: bool,
    /// It cannot be chosen.
    #[prop(default)]
    pub disabled: bool,
    /// Why it cannot be chosen, shown at its row's end.
    #[prop(skip_none)]
    pub disabled_reason: Option<SharedString>,
    /// A heading of its own in its group.
    #[prop(skip_none)]
    pub section: Option<SharedString>,
}

impl ModelOption {
    fn unusable(&self) -> bool {
        self.disabled || self.disabled_reason.is_some()
    }

    /// As agentui's `ModelItem` lists it in `group`: a tag that is the
    /// group's own name goes (its route is said by where it is).
    fn listed_in(&self, group: &SharedString) -> ModelOption {
        let mut m = self.clone();
        if m.badge.as_ref() == Some(group) {
            m.badge = None;
        }
        m
    }

    /// As agentui's plain rows have it (a recent model's, a search's in
    /// one group): its words and detail, disabled only by `disabled`, its
    /// tag kept where `badge`.
    fn plain(&self, badge: bool) -> ModelOption {
        let mut m = self.clone();
        m.disabled_reason = None;
        if !badge {
            m.badge = None;
        }
        m
    }
}

/// Models of a source or a family (agentui's `ModelGroup`, its data).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelGroup {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// Its section's name, before its own: "Local · Claude".
    #[prop(skip_none)]
    pub section: Option<SharedString>,
    /// The scope it is of (with `scopes`; none: every one's).
    #[prop(skip_none)]
    pub scope: Option<SharedString>,
    /// The place it is at (with `places`; none: every one's).
    #[prop(skip_none)]
    pub place: Option<SharedString>,
    /// Its models.
    #[prop(default)]
    pub models: Vec<ModelOption>,
}

/// Who the model is for (agentui's `ModelScope`): a tab of the scope rail,
/// its icon the app's (`scopeIcon`, by its id).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelScope {
    /// Its id.
    pub id: SharedString,
    /// Its name, the tab's.
    pub label: SharedString,
}

/// Where the models run (agentui's `ModelPlace`): a button of the places'
/// row.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelPlace {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// A dot after its name: something there wants a look.
    #[prop(default)]
    pub dot: bool,
    /// Its models are still coming.
    #[prop(default)]
    pub loading: bool,
}

impl ModelGroup {
    /// agentui's `fullName`.
    fn full_name(&self) -> SharedString {
        match &self.section {
            Some(s) => format!("{s} · {}", self.label).into(),
            None => self.label.clone(),
        }
    }
}

/// A page of further groups (agentui's `ModelPickerPage`), opened by a row
/// under the list, with a back header: another machine's models, say.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelPickerPage {
    /// Its id.
    pub id: SharedString,
    /// Its name, its row's and its title.
    pub label: SharedString,
    /// At its row's end, faint: "12 models".
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
    /// Its groups.
    #[prop(default)]
    pub groups: Vec<ModelGroup>,
    /// Its groups are still coming: the refreshing row, no "No models".
    #[prop(default)]
    pub loading: bool,
}

/// A choice of a purpose's setting (agentui's `ModelSetting.options`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelSettingOption {
    /// Its value.
    pub value: SharedString,
    /// Its name.
    pub label: SharedString,
    /// After its name in the list, faint: "Default".
    #[prop(skip_none)]
    pub hint: Option<SharedString>,
}

/// A setting of a purpose's model for the conversation (agentui's
/// `ModelSetting`): "Aspect".
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelSetting {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// The choice made.
    pub value: SharedString,
    /// Its choices.
    #[prop(default)]
    pub options: Vec<ModelSettingOption>,
}

/// What the agent uses a model for besides the conversation (agentui's
/// `ModelPurpose`): images, video, speech.
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelPurpose {
    /// Its id.
    pub id: SharedString,
    /// Its name.
    pub label: SharedString,
    /// The model it uses, by id.
    #[prop(skip_none)]
    pub value: Option<SharedString>,
    /// Its models.
    #[prop(default)]
    pub models: Vec<ModelOption>,
    /// Its settings for the conversation.
    #[prop(default)]
    pub settings: Vec<ModelSetting>,
    /// A line under it: what it costs.
    #[prop(skip_none)]
    pub note: Option<SharedString>,
}

/// A first row for no model (agentui's `ModelUnset`; its `onSelect` is the
/// picker's `UnsetSelect`).
#[derive(Debug, Clone, PartialEq, Default, JsObject)]
pub struct ModelUnset {
    /// Its name: "Auto".
    pub label: SharedString,
    /// Words at its end.
    #[prop(skip_none)]
    pub detail: Option<SharedString>,
}

/// Saving the pin (port-only: agentui's promise from `onPinnedChange`, which
/// the app answers here).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PropEnum)]
pub enum ModelPinSave {
    /// Nothing under way.
    #[default]
    Idle,
    /// Saving.
    Saving,
    /// It failed.
    Failed,
}

/// agentui's `ModelPickerLabels` (those this picker says).
#[derive(Debug, Clone, PartialEq, JsObject)]
pub struct ModelPickerLabels {
    /// The list's name and the sheet's title (`"Model"`).
    #[prop(default = ModelPickerLabels::default().title)]
    pub title: SharedString,
    /// The trigger's name, of what it shows (`"Model: {shown}"`).
    #[prop(default = ModelPickerLabels::default().trigger)]
    pub trigger: Func<dyn Fn(SharedString) -> SharedString>,
    /// No model chosen (`"Pick a model"`).
    #[prop(default = ModelPickerLabels::default().unavailable)]
    pub unavailable: SharedString,
    /// The search's placeholder and name (`"Search models"`).
    #[prop(default = ModelPickerLabels::default().search)]
    pub search: SharedString,
    /// A search's count (`"{shown} of {total}"`).
    #[prop(default = ModelPickerLabels::default().count)]
    pub count: Func<dyn Fn(f64, f64) -> SharedString>,
    /// A search with no match (`"No models found"`).
    #[prop(default = ModelPickerLabels::default().empty)]
    pub empty: SharedString,
    /// No models at all (`"No models yet"`).
    #[prop(default = ModelPickerLabels::default().none)]
    pub none: SharedString,
    /// The thinking's name (`"Thinking"`).
    #[prop(default = ModelPickerLabels::default().effort)]
    pub effort: SharedString,
    /// The default step as the slider says it.
    #[prop(default = ModelPickerLabels::default().effort_default)]
    pub effort_default: Func<dyn Fn(SharedString) -> SharedString>,
    /// The button back to the default step.
    #[prop(default = ModelPickerLabels::default().effort_reset)]
    pub effort_reset: Func<dyn Fn(SharedString) -> SharedString>,
    /// The chosen model not available, in the trigger.
    #[prop(default = ModelPickerLabels::default().unavailable_value)]
    pub unavailable_value: Func<dyn Fn(SharedString) -> SharedString>,
    /// The chosen model not available, over the list.
    #[prop(default = ModelPickerLabels::default().value_gone)]
    pub value_gone: Func<dyn Fn(SharedString) -> SharedString>,
    /// The sheet's Done (`"Done"`).
    #[prop(default = ModelPickerLabels::default().done)]
    pub done: SharedString,
    /// The error's button (`"Retry"`).
    #[prop(default = ModelPickerLabels::default().retry)]
    pub retry: SharedString,
    /// While the models are fetched (`"Refreshing models…"`).
    #[prop(default = ModelPickerLabels::default().loading)]
    pub loading: SharedString,
    /// Pin (`"Pin"`).
    #[prop(default = ModelPickerLabels::default().pin)]
    pub pin: SharedString,
    /// Unpin (`"Unpin"`).
    #[prop(default = ModelPickerLabels::default().unpin)]
    pub unpin: SharedString,
    /// While the pin saves (`"Saving…"`).
    #[prop(default = ModelPickerLabels::default().saving)]
    pub saving: SharedString,
    /// The pin not saved (`"Couldn't save"`).
    #[prop(default = ModelPickerLabels::default().save_failed)]
    pub save_failed: SharedString,
    /// The app's place to manage models (`"Manage models"`).
    #[prop(default = ModelPickerLabels::default().manage)]
    pub manage: SharedString,
    /// The recent models' tab and heading (`"Recent"`).
    #[prop(default = ModelPickerLabels::default().recent)]
    pub recent: SharedString,
    /// The rail's name (`"Model groups"`).
    #[prop(default = ModelPickerLabels::default().groups)]
    pub groups: SharedString,
    /// Under a list cut short (`"{n} more · type to search"`).
    #[prop(default = ModelPickerLabels::default().more)]
    pub more: Func<dyn Fn(f64) -> SharedString>,
    /// The row offering a typed id (`"Use “{id}”"`).
    #[prop(default = ModelPickerLabels::default().custom)]
    pub custom: Func<dyn Fn(SharedString) -> SharedString>,
    /// The field for another model's id (`"Another model's id"`).
    #[prop(default = ModelPickerLabels::default().custom_input)]
    pub custom_input: SharedString,
    /// The scope rail's name (`"Scope"`).
    #[prop(default = ModelPickerLabels::default().scope)]
    pub scope: SharedString,
    /// The places' name (`"Places"`).
    #[prop(default = ModelPickerLabels::default().places)]
    pub places: SharedString,
    /// The row to the purposes and their page's title.
    #[prop(default = ModelPickerLabels::default().purposes)]
    pub purposes: SharedString,
    /// How many purposes have a model (`"{n} set"`).
    #[prop(default = ModelPickerLabels::default().purposes_set)]
    pub purposes_set: Func<dyn Fn(f64) -> SharedString>,
    /// A purpose's row with no model set (`"Not set"`).
    #[prop(default = ModelPickerLabels::default().purpose_not_set)]
    pub purpose_not_set: SharedString,
    /// A purpose's page with no models (`"No models for this yet."`).
    #[prop(default = ModelPickerLabels::default().purpose_empty)]
    pub purpose_empty: SharedString,
    /// Under the purposes: what they are; none for none.
    #[prop(default = ModelPickerLabels::default().purposes_note)]
    pub purposes_note: Option<SharedString>,
    /// A purpose's settings' heading (`"This conversation"`).
    #[prop(default = ModelPickerLabels::default().conversation)]
    pub conversation: SharedString,
    /// A page's way back (`"Back"`).
    #[prop(default = ModelPickerLabels::default().back)]
    pub back: SharedString,
    /// A touch page's button dropping what was changed (`"Cancel"`).
    #[prop(default = ModelPickerLabels::default().cancel)]
    pub cancel: SharedString,
    /// A folded section's count, said (`"{n} groups"`).
    #[prop(default = ModelPickerLabels::default().section_groups)]
    pub section_groups: Func<dyn Fn(f64) -> SharedString>,
}

impl Default for ModelPickerLabels {
    fn default() -> Self {
        Self {
            title: "Model".into(),
            trigger: Func(Rc::new(|s| format!("Model: {s}").into())),
            unavailable: "Pick a model".into(),
            search: "Search models".into(),
            count: Func(Rc::new(|shown, total| format!("{shown} of {total}").into())),
            empty: "No models found".into(),
            none: "No models yet".into(),
            effort: "Thinking".into(),
            effort_default: Func(Rc::new(|l| format!("{l}, the default").into())),
            effort_reset: Func(Rc::new(|l| format!("Back to the default, {l}").into())),
            unavailable_value: Func(Rc::new(|n| format!("{n}, not available").into())),
            value_gone: Func(Rc::new(|n| {
                format!("{n} is not available now. It stays chosen until you pick another.").into()
            })),
            done: "Done".into(),
            retry: "Retry".into(),
            loading: "Refreshing models…".into(),
            pin: "Pin".into(),
            unpin: "Unpin".into(),
            saving: "Saving…".into(),
            save_failed: "Couldn't save".into(),
            manage: "Manage models".into(),
            recent: "Recent".into(),
            groups: "Model groups".into(),
            more: Func(Rc::new(|n| format!("{n} more · type to search").into())),
            custom: Func(Rc::new(|id| format!("Use “{id}”").into())),
            custom_input: "Another model's id".into(),
            scope: "Scope".into(),
            places: "Places".into(),
            purposes: "Images, video and speech".into(),
            purposes_set: Func(Rc::new(|n| format!("{n} set").into())),
            purpose_not_set: "Not set".into(),
            purpose_empty: "No models for this yet.".into(),
            purposes_note: Some(
                "What the agent uses when it makes an image, a video or audio. Set for every conversation."
                    .into(),
            ),
            conversation: "This conversation".into(),
            back: "Back".into(),
            cancel: "Cancel".into(),
            section_groups: Func(Rc::new(|n| {
                format!("{n} {}", if n == 1.0 { "group" } else { "groups" }).into()
            })),
        }
    }
}

/// The props of [`ModelPicker`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct ModelPickerProps {
    /// The models, by group.
    #[prop(default)]
    pub groups: Prop<Vec<ModelGroup>>,
    /// The conversation's model, by id; none for none yet.
    pub value: Prop<Option<SharedString>>,
    /// The chosen model's name where it is not in the list.
    pub value_label: Prop<Option<SharedString>>,
    /// The conversation's thinking step; the model's default when unset.
    pub effort: Prop<Option<SharedString>>,
    /// The thinking can be chosen (agentui's `onEffortChange` given).
    #[prop(default)]
    pub chooses_effort: Prop<bool>,
    /// A first row for no model.
    pub unset: Prop<Option<ModelUnset>>,
    /// A form's field, as a Select's trigger; else a toolbar's pill.
    #[prop(default)]
    pub field: Prop<bool>,
    /// Its trigger takes no presses.
    #[prop(default)]
    pub disabled: Prop<bool>,
    /// The app is fetching its models.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Why the models could not be fetched.
    pub error: Prop<Option<SharedString>>,
    /// Retry by the error (agentui's `onRetry` given).
    #[prop(default)]
    pub retries: Prop<bool>,
    /// Where the chosen model comes from, in the app's words.
    pub source: Prop<Option<SharedString>>,
    /// The chosen model is kept.
    #[prop(default)]
    pub pinned: Prop<bool>,
    /// Pin by the source (agentui's `onPinnedChange` given).
    #[prop(default)]
    pub pins: Prop<bool>,
    /// The pin's saving (port-only: agentui's promise, answered).
    #[prop(default)]
    pub pin_save: Prop<ModelPinSave>,
    /// The trigger names the chosen model's group before it.
    #[prop(default)]
    pub show_group: Prop<bool>,
    /// The trigger says the thinking step (by default it does, but as a
    /// field without a choice of it).
    pub show_effort: Prop<Option<bool>>,
    /// Ids of the models used lately, most recent first.
    #[prop(default)]
    pub recent: Prop<Vec<SharedString>>,
    /// How many of a group's models its list shows; typing searches all.
    pub group_limit: Prop<Option<f64>>,
    /// A typed id that matches none can be used (agentui's `onCustomModel`
    /// given): the `CustomModel` event.
    #[prop(default)]
    pub custom_model: Prop<bool>,
    /// A field for a model id at the list's bottom (with `customModel`).
    #[prop(default)]
    pub custom_input: Prop<bool>,
    /// Who the model is for: a rail of them at the popup's start.
    #[prop(default)]
    pub scopes: Prop<Vec<ModelScope>>,
    /// The scope shown (the first by default).
    pub scope: Prop<Option<SharedString>>,
    /// Where the models run: a row of them over the lists.
    #[prop(default)]
    pub places: Prop<Vec<ModelPlace>>,
    /// The place shown (the first by default).
    pub place: Prop<Option<SharedString>>,
    /// The rail's sections fold (agentui's `onSectionOpenChange` given):
    /// the `SectionOpenChange` event.
    #[prop(default)]
    pub folds: Prop<bool>,
    /// The rail's sections folded (agentui's `sectionOpen` false).
    #[prop(default)]
    pub closed_sections: Prop<Vec<SharedString>>,
    /// Words before the model in the trigger (agentui's `triggerLead.label`).
    pub lead: Prop<Option<SharedString>>,
    /// The trigger's lead icon, the app's (`triggerLead.icon`; its key
    /// is `"lead"`).
    pub lead_icon: Prop<Option<Renderer<SharedString>>>,
    /// A scope's icon, the app's, by the scope's id.
    pub scope_icon: Prop<Option<Renderer<SharedString>>>,
    /// A group's header over its models, the app's, by the group's id.
    pub group_header: Prop<Option<Renderer<SharedString>>>,
    /// What follows a group's name, the app's, by the group's id
    /// (agentui's `labelEnd`).
    pub group_label_end: Prop<Option<Renderer<SharedString>>>,
    /// A group's mark, the app's, by the group's id (agentui's `icon`): on
    /// its tab, and in the trigger with `show_group_icon`.
    pub group_icon: Prop<Option<Renderer<SharedString>>>,
    /// The trigger shows the chosen model's group's mark before its name.
    #[prop(default)]
    pub show_group_icon: Prop<bool>,
    /// A rail section's mark, the app's, by the section's name (agentui's
    /// `sectionIcon`, its first group's).
    pub section_icon: Prop<Option<Renderer<SharedString>>>,
    /// The app's node at the top of the popup, over its search (agentui's
    /// `header`; its key is `"header"`).
    pub header: Prop<Option<Renderer<SharedString>>>,
    /// The app's node at the trigger's end (agentui's `triggerEnd`; its
    /// key is `"trigger-end"`).
    pub trigger_end: Prop<Option<Renderer<SharedString>>>,
    /// The on-screen keyboard's height in points (port-only; unset, nsh's
    /// `keyboard_height()`): a touch page ends at its top.
    pub keyboard: Prop<Option<f32>>,
    /// Pages of further groups, a row each under the list.
    #[prop(default)]
    pub pages: Prop<Vec<ModelPickerPage>>,
    /// The app loads a page's groups as it opens (agentui's `onPageChange`
    /// given): a page with none yet may still get them, so the popup stays
    /// wide for its rail.
    #[prop(default)]
    pub lazy_pages: Prop<bool>,
    /// A page's row's mark, the app's, by the page's id.
    pub page_icon: Prop<Option<Renderer<SharedString>>>,
    /// What the agent uses models for besides the conversation: a row to
    /// their page.
    #[prop(default)]
    pub purposes: Prop<Vec<ModelPurpose>>,
    /// A purpose's mark, the app's, by its id.
    pub purpose_icon: Prop<Option<Renderer<SharedString>>>,
    /// A purpose with no models: the app's next step, by its id (agentui's
    /// `empty`).
    pub purpose_empty: Prop<Option<Renderer<SharedString>>>,
    /// A line on a touch screen's page of scopes, the app's (agentui's
    /// `scopesSubtitle`; its key is `"scopes-subtitle"`).
    pub scopes_subtitle: Prop<Option<Renderer<SharedString>>>,
    /// A group's line on its touch page, the app's, by its id (agentui's
    /// `subtitle`).
    pub group_subtitle: Prop<Option<Renderer<SharedString>>>,
    /// From how many models it has a search (10; 0 always).
    #[prop(default = 10.0)]
    pub search_from: Prop<f64>,
    /// Manage models under the list (agentui's `onManage` given).
    #[prop(default)]
    pub manages: Prop<bool>,
    /// The key that opens it, the app's to bind: in the trigger's hint.
    pub shortcut: Prop<Option<SharedString>>,
    /// Its words.
    #[prop(default)]
    pub labels: Prop<ModelPickerLabels>,
    /// Open (controlled).
    pub open: Prop<Option<bool>>,
    /// Open at first, uncontrolled.
    #[prop(default)]
    pub default_open: Prop<bool>,
    /// Its trigger's test id.
    #[prop(rename = "testID")]
    pub test_id: Prop<Option<SharedString>>,
    /// Its trigger's classes.
    pub class: Prop<Option<SharedString>>,
    /// The app's rows under the list.
    pub children: Prop<Children>,
}

/// The events of a [`ModelPicker`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModelPickerEvent {
    /// A model was chosen (`onValueChange`).
    #[args(id)]
    ValueChange(SharedString),
    /// A thinking step was chosen (`onEffortChange`).
    #[args(effort)]
    EffortChange(SharedString),
    /// The unset row was chosen (`unset.onSelect`).
    UnsetSelect,
    /// Retry (`onRetry`).
    Retry,
    /// Pin or Unpin (`onPinnedChange`): the app saves and says how by
    /// `pinSave`.
    #[args(pinned)]
    PinnedChange(bool),
    /// Manage models (`onManage`).
    Manage,
    /// A model id typed that is not in the list (`onCustomModel`), and the
    /// group shown where it was typed.
    CustomModel {
        /// The id.
        id: SharedString,
        /// The pane's group (none in a search across groups).
        group: Option<SharedString>,
        /// The scope shown.
        scope: Option<SharedString>,
        /// The place shown.
        place: Option<SharedString>,
        /// The page of further groups, none for the main one.
        page: Option<SharedString>,
    },
    /// Another scope shown, or a model chosen of another (`onScopeChange`).
    #[args(id)]
    ScopeChange(SharedString),
    /// Another place shown, or a model chosen at another (`onPlaceChange`).
    #[args(id)]
    PlaceChange(SharedString),
    /// A page of further groups opened, or none (`onPageChange`).
    #[args(page)]
    PageChange(Option<SharedString>),
    /// A purpose's model chosen (`onPurposeChange`).
    #[args(purpose, model)]
    PurposeChange(SharedString, SharedString),
    /// A purpose's setting chosen (`onPurposeSettingChange`).
    #[args(purpose, setting, value)]
    PurposeSettingChange(SharedString, SharedString, SharedString),
    /// A rail's section folded or opened (`onSectionOpenChange`).
    #[args(section, open)]
    SectionOpenChange(SharedString, bool),
    /// It opened or closed, and why (`onOpenChange`).
    #[args(open, reason)]
    OpenChange(bool, SharedString),
}

/// agentui's `searchLook`: a flush search over the list, a hairline under
/// it, 13 points; group names small and faint; rows 13 points.
const SEARCH_BAR: &str = "h-8 min-w-0 flex-row items-center border-b border-border bg-transparent ps-2 focus-within:border-ring focus-within:ring-3 focus-within:ring-ring/50";
const SEARCH: &str = "flex-1 min-w-0 h-full text-(length:--text-2sm) leading-(--leading-2sm) text-popover-foreground placeholder:text-muted-foreground";
const LIST: &str = "max-h-80 py-1";
const ITEM: &str = "relative mx-1 min-h-8 flex-col justify-center rounded-(--radius-md) px-2 py-1 text-(length:--text-2sm) leading-(--leading-2sm) disabled:opacity-50 focus:bg-muted focus:text-foreground group";
const GROUP: &str =
    "mx-1 text-(length:--text-2xs) leading-(--leading-2xs) font-medium text-muted-foreground";
const SEPARATOR: &str = "my-1 h-px bg-border";

/// agentui's SelectContent's classes (the crate's Select's).
const SELECT_POPUP_CLASS: &str = "min-w-36 flex-col overflow-hidden rounded-(--radius-lg) bg-popover text-popover-foreground shadow-md";

/// agentui's SelectItem's classes (the crate's Select's).
const SELECT_ITEM_CLASS: &str = "items-center gap-2 min-h-8 rounded-(--radius-md) py-1 pr-8 pl-2 text-(length:--text-sm) leading-(--leading-sm) focus:bg-accent focus:text-accent-foreground disabled:pointer-events-none disabled:opacity-50";

/// agentui's `modelBadge`: a hairline tag, small and grey.
const BADGE: &str = "shrink-0 rounded-sm px-1 text-(length:--text-2xs) leading-4 text-subtle-foreground border border-border";
/// agentui's `Detail`: at the row's end, grey, cut first.
const DETAIL: &str = "min-w-0 flex-1 ps-2 text-right text-(length:--text-xs) leading-(--leading-xs) text-subtle-foreground group-focus:text-muted-foreground";
/// agentui's `Detail reveal`: shown on the highlighted row.
const DETAIL_REVEAL: &str = "min-w-0 flex-1 ps-2 text-right text-(length:--text-xs) leading-(--leading-xs) text-subtle-foreground opacity-0 group-focus:opacity-100 group-focus:text-muted-foreground";

/// An option's name: the model's words, its tag and its detail (agentui's
/// row says them all: its detail is "still in its name, for a screen
/// reader").
fn name_of(m: &ModelOption) -> SharedString {
    let mut name = m.label.to_string();
    if let Some(b) = &m.badge {
        name.push(' ');
        name.push_str(b);
    }
    if let Some(d) = m.disabled_reason.as_ref().or(m.detail.as_ref()) {
        name.push_str(" · ");
        name.push_str(d);
    }
    name.into()
}

/// The rail's entries and its shown one, as kept by the picker.
type RailKept = (Memo<Vec<Entry>>, Memo<Option<Entry>>);

/// What the picker's parts share.
#[derive(Clone, Copy)]
struct Mp {
    p: ModelPickerPropsCopy,
    /// The groups shown: with scopes or places, the shown one's.
    groups: Memo<Vec<ModelGroup>>,
    /// The main page's groups (agentui's `mainGroups`).
    main_groups: Memo<Vec<ModelGroup>>,
    /// The rail's entries and its shown one, kept (each read would copy
    /// every model): set once the picker is made.
    kept: Stored<Option<RailKept>>,
    /// Each searched model's words in lower case, in the search groups'
    /// order: made once per change of the groups, not per keystroke.
    words: Stored<Option<Memo<Rc<Vec<String>>>>>,
    cx: Scope<ModelPickerEvent>,
    query: Signal<SharedString>,
    browsed: Signal<Option<SharedString>>,
    api: ComponentRef<nsh_base::Command>,
    /// The rail's tab chosen since it opened, by key.
    rail_choice: Signal<Option<SharedString>>,
    /// The id typed into the custom field.
    typed: Signal<SharedString>,
    /// The highlight moved in the event being handled (agentui's
    /// `browsing` turned round): a pointer's move heard with it makes it
    /// the pointer's, which gives the chosen model's thinking back; else
    /// it is the keys', which shows its model's. nsh tells the picker of
    /// no key the list binds itself, so the pointer is what it watches.
    fresh: Stored<bool>,
    /// The list's highlights are the picker's own (its first rows, a tab
    /// shown): unheard, as cmdk's controlled value.
    placed: Stored<bool>,
    /// What the arrow keys did to the thinking, said.
    said: Signal<SharedString>,
    /// The page shown.
    page: Signal<Page>,
    /// What a touch-first screen's page holds till Done.
    draft: Signal<Option<Draft>>,
    /// Open, its own (with no `open` from the app).
    own_open: Signal<bool>,
    /// A touch-first screen: a page with Cancel and Done.
    touch: bool,
    /// The select around the body (set once the body is made).
    select: Stored<Option<ComposerSelectCx>>,
}

/// agentui's `Page`: the main list, the purposes, a purpose, a page of
/// further groups, and a touch-first screen's scopes and group pages.
#[derive(Debug, Clone, PartialEq)]
enum Page {
    Main,
    Purposes,
    Purpose(SharedString),
    Groups(SharedString),
    Scopes,
    /// A group's page, by its rail key, and the page it was opened from.
    Group(SharedString, Rc<Page>),
}

impl Page {
    /// The page of `pages` it is in (agentui's `pageOf`).
    fn of(&self) -> Option<SharedString> {
        match self {
            Page::Groups(id) => Some(id.clone()),
            Page::Group(_, from) => from.of(),
            _ => None,
        }
    }

    /// The main page, or a page of further groups: a search and lists.
    fn lists(&self) -> bool {
        matches!(self, Page::Main | Page::Groups(_))
    }
}

/// What a touch-first screen's page holds till Done (agentui's `Draft`).
#[derive(Debug, Clone, PartialEq)]
struct Draft {
    value: Option<SharedString>,
    effort: Option<SharedString>,
    scope: Option<SharedString>,
    place: Option<SharedString>,
}

/// A rail's entry (agentui's `entries`): the recent models, or a group.
#[derive(Debug, Clone, PartialEq)]
struct Entry {
    key: SharedString,
    id: SharedString,
    label: SharedString,
    section: Option<SharedString>,
    recent: bool,
    /// The recent models (Recent's entry); a group's are read where they
    /// are ([`Mp::with_models`]), not copied into its entry.
    models: Rc<[ModelOption]>,
    /// A group's index among the shown groups.
    group: Option<usize>,
}

/// A run of the rail's entries under a section's heading (agentui's
/// `runs`).
#[derive(Debug, Clone, PartialEq)]
struct Run {
    key: SharedString,
    first: bool,
    section: Option<SharedString>,
    entries: Vec<Entry>,
}

impl Entry {
    fn full_name(&self) -> SharedString {
        match &self.section {
            Some(s) => format!("{s} · {}", self.label).into(),
            None => self.label.clone(),
        }
    }
}

/// The props the parts read (every `Prop` is `Copy`).
#[derive(Clone, Copy)]
struct ModelPickerPropsCopy {
    groups: Prop<Vec<ModelGroup>>,
    value: Prop<Option<SharedString>>,
    value_label: Prop<Option<SharedString>>,
    effort: Prop<Option<SharedString>>,
    chooses_effort: Prop<bool>,
    unset: Prop<Option<ModelUnset>>,
    loading: Prop<bool>,
    error: Prop<Option<SharedString>>,
    retries: Prop<bool>,
    source: Prop<Option<SharedString>>,
    pinned: Prop<bool>,
    pins: Prop<bool>,
    pin_save: Prop<ModelPinSave>,
    search_from: Prop<f64>,
    manages: Prop<bool>,
    labels: Prop<ModelPickerLabels>,
    recent: Prop<Vec<SharedString>>,
    group_limit: Prop<Option<f64>>,
    custom_model: Prop<bool>,
    custom_input: Prop<bool>,
    scopes: Prop<Vec<ModelScope>>,
    scope: Prop<Option<SharedString>>,
    places: Prop<Vec<ModelPlace>>,
    place: Prop<Option<SharedString>>,
    folds: Prop<bool>,
    closed_sections: Prop<Vec<SharedString>>,
    scope_icon: Prop<Option<Renderer<SharedString>>>,
    group_header: Prop<Option<Renderer<SharedString>>>,
    group_label_end: Prop<Option<Renderer<SharedString>>>,
    group_icon: Prop<Option<Renderer<SharedString>>>,
    section_icon: Prop<Option<Renderer<SharedString>>>,
    header: Prop<Option<Renderer<SharedString>>>,
    pages: Prop<Vec<ModelPickerPage>>,
    page_icon: Prop<Option<Renderer<SharedString>>>,
    purposes: Prop<Vec<ModelPurpose>>,
    purpose_icon: Prop<Option<Renderer<SharedString>>>,
    purpose_empty: Prop<Option<Renderer<SharedString>>>,
    scopes_subtitle: Prop<Option<Renderer<SharedString>>>,
    group_subtitle: Prop<Option<Renderer<SharedString>>>,
    open: Prop<Option<bool>>,
    lazy_pages: Prop<bool>,
}

impl Mp {
    /// The model the list shows chosen: the draft's while there is one.
    fn value(self) -> Option<SharedString> {
        match self.draft.with(|d| d.as_ref().map(|d| d.value.clone())) {
            Some(v) => v,
            None => self.p.value.get(),
        }
    }

    /// The thinking the slider shows chosen: the draft's while there is one.
    fn effort(self) -> Option<SharedString> {
        match self.draft.with(|d| d.as_ref().map(|d| d.effort.clone())) {
            Some(e) => e,
            None => self.p.effort.get(),
        }
    }

    /// The page of further groups shown, if any.
    fn sub_page(self) -> Option<ModelPickerPage> {
        let id = self.page.with(Page::of)?;
        self.p
            .pages
            .with(|ps| ps.iter().find(|p| p.id == id).cloned())
    }

    fn is_open(self) -> bool {
        self.p.open.get().unwrap_or_else(|| self.own_open.get())
    }

    /// Opens or closes it (agentui's `setOpen`): closed, it is back on
    /// its main page with nothing held.
    fn set_open(self, next: bool, why: &str) {
        if self.p.open.get_untracked().is_none() {
            self.own_open.set(next);
        }
        if !next {
            let was = self.page.get_untracked();
            batch(|| {
                self.page.set(Page::Main);
                self.draft.set(None);
                self.query.set(SharedString::default());
                self.browsed.set(None);
                self.rail_choice.set(None);
                self.typed.set(SharedString::default());
                self.said.set(SharedString::default());
            });
            if was.of().is_some() {
                self.cx.emit(ModelPickerEvent::PageChange(None));
            }
        } else if self.touch && self.draft.with_untracked(Option::is_none) {
            self.draft.set(Some(Draft {
                value: self.p.value.get_untracked(),
                effort: self.p.effort.get_untracked(),
                scope: untracked(|| self.scope()),
                place: untracked(|| self.place()),
            }));
        }
        self.cx.emit(ModelPickerEvent::OpenChange(
            next,
            SharedString::from(why.to_owned()),
        ));
    }

    /// The popup asks to open or close: Escape goes back a page first.
    fn ask_open(self, next: bool, why: &str) {
        if !next && why == reason::ESCAPE_KEY && self.page.with_untracked(|p| *p != Page::Main) {
            self.back();
            return;
        }
        self.set_open(next, why);
    }

    /// agentui's `go`: a page turns at once, its own rail and search
    /// where it is another page of groups.
    fn go(self, next: Page) {
        let was = self.page.get_untracked().of();
        let now = next.of();
        if was != now {
            batch(|| {
                self.rail_choice.set(None);
                self.query.set(SharedString::default());
                self.browsed.set(None);
            });
        }
        let lists = next.lists();
        self.page.set(next);
        if was != now {
            self.cx.emit(ModelPickerEvent::PageChange(now));
        }
        // Focus into the page (its search; a purposes page its own rows),
        // not left on a row of the page that went; never a touch screen's
        // search.
        if lists && !self.touch && !untracked(|| self.empty_page()) {
            let api = self.api;
            after_answer(move || {
                if let Some(a) = api.api::<CommandApi>() {
                    a.focus();
                }
            });
        }
    }

    /// agentui's `back`.
    fn back(self) {
        let next = match self.page.get_untracked() {
            Page::Purpose(_) => Page::Purposes,
            Page::Group(_, from) => (*from).clone(),
            _ => Page::Main,
        };
        self.go(next);
    }

    /// Done (agentui's `commit`): what was changed on the touch page, said;
    /// then closed.
    fn commit(self, model: bool) {
        if let Some(d) = self.draft.get_untracked() {
            let scope = untracked(|| {
                self.p
                    .scope
                    .get()
                    .or_else(|| self.p.scopes.with(|s| s.first().map(|s| s.id.clone())))
            });
            let place = untracked(|| {
                self.p
                    .place
                    .get()
                    .or_else(|| self.p.places.with(|s| s.first().map(|s| s.id.clone())))
            });
            if d.scope.is_some() && d.scope != scope {
                self.cx
                    .emit(ModelPickerEvent::ScopeChange(d.scope.clone().unwrap()));
            }
            if d.place.is_some() && d.place != place {
                self.cx
                    .emit(ModelPickerEvent::PlaceChange(d.place.clone().unwrap()));
            }
            if model && d.value != self.p.value.get_untracked() {
                match &d.value {
                    None => self.cx.emit(ModelPickerEvent::UnsetSelect),
                    Some(v) => self.cx.emit(ModelPickerEvent::ValueChange(v.clone())),
                }
            }
            if d.effort.is_some() && d.effort != self.p.effort.get_untracked() {
                self.cx
                    .emit(ModelPickerEvent::EffortChange(d.effort.clone().unwrap()));
            }
        }
        self.set_open(false, reason::CLOSE_PRESS);
    }

    /// A thinking step chosen: held on a touch page, else said.
    fn choose_effort(self, value: SharedString) {
        if self.draft.with_untracked(Option::is_some) {
            self.draft.update(|d| {
                if let Some(d) = d {
                    d.effort = Some(value);
                }
            });
        } else {
            self.cx.emit(ModelPickerEvent::EffortChange(value));
        }
    }

    /// The unset row chosen: held on a touch page, else said and closed.
    fn choose_unset(self) {
        if self.draft.with_untracked(Option::is_some) {
            self.draft.update(|d| {
                if let Some(d) = d {
                    d.value = None;
                }
            });
            return;
        }
        self.cx.emit(ModelPickerEvent::UnsetSelect);
        self.close_on_choice();
    }

    /// Closed, saying why, through the select where there is one.
    fn close(self, why: &'static str) {
        match self.select.with(|s| *s) {
            Some(s) => s.set_open(false, why),
            None => self.set_open(false, why),
        }
    }

    /// Closed by a choice, the focus back on the trigger.
    fn close_on_choice(self) {
        match self.select.with(|s| *s) {
            Some(s) => {
                s.set_open(false, reason::ITEM_PRESS);
                if !s.touch {
                    s.popup.anchor.focus();
                }
            }
            None => self.set_open(false, reason::ITEM_PRESS),
        }
    }

    /// With scopes or places: the shown one's groups, all searched.
    fn scoped(self) -> bool {
        self.p.scopes.with(|s| !s.is_empty()) || self.p.places.with(|p| !p.is_empty())
    }

    /// The scope shown: the draft's, the app's, else the first.
    fn scope(self) -> Option<SharedString> {
        if let Some(d) = self.draft.with(|d| d.as_ref().map(|d| d.scope.clone())) {
            return d;
        }
        self.p
            .scope
            .get()
            .or_else(|| self.p.scopes.with(|s| s.first().map(|s| s.id.clone())))
    }

    /// The place shown: the draft's, the app's, else the first.
    fn place(self) -> Option<SharedString> {
        if let Some(d) = self.draft.with(|d| d.as_ref().map(|d| d.place.clone())) {
            return d;
        }
        self.p
            .place
            .get()
            .or_else(|| self.p.places.with(|p| p.first().map(|p| p.id.clone())))
    }

    /// Refreshing, or the shown page's or place's groups still coming.
    fn busy(self) -> bool {
        if let Some(sub) = self.sub_page() {
            return self.p.loading.get() || sub.loading;
        }
        self.p.loading.get()
            || self.place().is_some_and(|at| {
                self.p
                    .places
                    .with(|ps| ps.iter().any(|p| p.id == at && p.loading))
            })
    }

    /// The scope and place of a model's group, where they are not the
    /// shown ones (agentui's `movesFor`).
    fn moves_for(self, id: &str) -> (Option<SharedString>, Option<SharedString>) {
        let group = self.p.groups.with(|gs| {
            gs.iter()
                .find(|g| g.models.iter().any(|m| m.id == id))
                .map(|g| (g.scope.clone(), g.place.clone()))
        });
        let Some((scope, place)) = group else {
            return (None, None);
        };
        (
            scope.filter(|s| {
                self.p.scopes.with(|v| !v.is_empty()) && Some(s) != self.scope().as_ref()
            }),
            place.filter(|p| {
                self.p.places.with(|v| !v.is_empty()) && Some(p) != self.place().as_ref()
            }),
        )
    }

    /// A search's heading (agentui's `searchHeading`): where it is, then
    /// its group; its scope too where it is not the shown one.
    fn search_heading(self, g: &ModelGroup) -> SharedString {
        if !self.scoped() {
            return g.full_name();
        }
        let scope = g
            .scope
            .as_ref()
            .filter(|s| Some(*s) != self.scope().as_ref())
            .and_then(|s| {
                self.p
                    .scopes
                    .with(|v| v.iter().find(|x| &x.id == s).map(|x| x.label.clone()))
            });
        let place = g.place.as_ref().and_then(|p| {
            self.p
                .places
                .with(|v| v.iter().find(|x| &x.id == p).map(|x| x.label.clone()))
        });
        let mut words: Vec<String> = [scope, place]
            .into_iter()
            .flatten()
            .map(|s| s.to_string())
            .collect();
        words.push(g.full_name().to_string());
        words.join(" · ").into()
    }

    fn labels(self) -> ModelPickerLabels {
        self.p.labels.get()
    }

    /// A model of any page, scope or place, by id: the chosen one may be
    /// on another (agentui's `byId` over `everything`).
    fn model(self, id: &str) -> Option<ModelOption> {
        self.p
            .groups
            .with(|gs| {
                gs.iter()
                    .flat_map(|g| &g.models)
                    .find(|m| m.id == id)
                    .cloned()
            })
            .or_else(|| {
                self.p.pages.with(|ps| {
                    ps.iter()
                        .flat_map(|p| &p.groups)
                        .flat_map(|g| &g.models)
                        .find(|m| m.id == id)
                        .cloned()
                })
            })
    }

    /// A model as its group's list shows it ([`ModelOption::listed_in`]).
    fn listed(self, id: &str) -> Option<ModelOption> {
        self.p.groups.with(|gs| {
            gs.iter().find_map(|g| {
                g.models
                    .iter()
                    .find(|m| m.id == id)
                    .map(|m| m.listed_in(&g.label))
            })
        })
    }

    /// A search's groups: with scopes or places, every one's (not on a
    /// page of further groups).
    fn search_groups(self) -> Prop<Vec<ModelGroup>> {
        if self.scoped() && self.page.with(|p| p.of().is_none()) {
            self.p.groups
        } else {
            self.groups.into()
        }
    }

    /// The searched models' words (agentui's: its name, its tag, and with
    /// several groups its group's section and name), lower case.
    fn make_words(self) -> Rc<Vec<String>> {
        let groups = self.search_groups();
        let single = groups.with(|g| g.len() == 1);
        Rc::new(groups.with(|gs| {
            gs.iter()
                .flat_map(|g| {
                    g.models.iter().map(move |m| {
                        format!(
                            "{} {} {}",
                            m.label,
                            m.badge.as_deref().unwrap_or(""),
                            if single {
                                String::new()
                            } else {
                                format!("{} {}", g.section.as_deref().unwrap_or(""), g.label)
                            }
                        )
                        .to_lowercase()
                    })
                })
                .collect()
        }))
    }

    fn search_words(self) -> Rc<Vec<String>> {
        match self.words.with(|w| *w) {
            Some(m) => m.get(),
            None => self.make_words(),
        }
    }

    /// How many models a search looks through (agentui's `searched`).
    fn searched_total(self) -> usize {
        if self.scoped() {
            self.p
                .groups
                .with(|gs| gs.iter().map(|g| g.models.len()).sum())
        } else {
            self.total()
        }
    }

    fn total(self) -> usize {
        self.groups
            .with(|gs| gs.iter().map(|g| g.models.len()).sum())
    }

    /// No list or search to focus, including after Back from a lazy page.
    fn empty_page(self) -> bool {
        self.groups.with(Vec::is_empty)
            && !self.busy()
            && (!self.scoped() || self.sub_page().is_some())
    }

    fn flat(self) -> bool {
        self.empty_page()
            || (self.total() as f64 <= self.p.search_from.get()
                && !self.p.custom_model.get()
                && !self.scoped())
    }

    /// The main page has no groups and none are coming (agentui's
    /// `mainGroups.length === 0 && !loading && !scoped`): nothing to focus.
    fn main_empty(self) -> bool {
        self.main_groups.with(Vec::is_empty) && !self.p.loading.get() && !self.scoped()
    }

    /// The main page's one group (agentui's `mainSingle`).
    fn main_single(self) -> bool {
        self.main_groups.with(|g| g.len() == 1)
    }

    /// The main page's one list (agentui's `mainFlat`).
    fn main_flat(self) -> bool {
        let models = self
            .main_groups
            .with(|gs| gs.iter().map(|g| g.models.len()).sum::<usize>());
        self.main_empty()
            || ((models as f64) <= self.p.search_from.get()
                && !self.p.custom_model.get()
                && !self.scoped())
    }

    /// A page of `pages` has groups to show in a rail, or may load them
    /// (agentui's `widePages`): the popup stays wide.
    fn wide_pages(self) -> bool {
        let from = self.p.search_from.get();
        let custom = self.p.custom_model.get();
        let lazy = self.p.lazy_pages.get();
        let main_empty = self.main_groups.with(Vec::is_empty);
        self.p.pages.with(|ps| {
            (main_empty && !ps.is_empty())
                || ps.iter().any(|page| {
                    (page.groups.is_empty() && (page.loading || lazy))
                        || (page.groups.len() > 1
                            && (custom
                                || (page.groups.iter().map(|g| g.models.len()).sum::<usize>()
                                    as f64)
                                    > from))
                })
        })
    }

    fn single(self) -> bool {
        self.groups.with(|g| g.len() == 1)
    }

    /// A rail of the groups beside the shown group's pane.
    fn panes(self) -> bool {
        !self.touch && !self.single() && !self.flat() && self.page.with(Page::lists)
    }

    /// A touch-first screen's group cards in place of the rail and panes.
    fn cards(self) -> bool {
        self.touch
            && !self.single()
            && !self.flat()
            && self.query.with(|q| q.trim().is_empty())
            && self.page.with(Page::lists)
    }

    /// A touch-first screen's page of a group, by its rail key.
    fn group_page(self) -> Option<SharedString> {
        self.page.with(|p| match p {
            Page::Group(k, _) => Some(k.clone()),
            _ => None,
        })
    }

    fn limit(self) -> Option<usize> {
        self.p.group_limit.get().map(|l| l.max(0.0) as usize)
    }

    /// agentui's `shownOf`: a group's models its list shows.
    fn shown_of(self, models: &[ModelOption], recent: bool) -> Vec<ModelOption> {
        match self.limit() {
            Some(l) if !recent => models.iter().take(l).cloned().collect(),
            _ => models.to_vec(),
        }
    }

    /// The recent models: with one group, only while its list is cut short.
    fn recent_models(self) -> Vec<ModelOption> {
        if self.single() {
            let n = self.groups.with(|g| g[0].models.len());
            if self.limit().is_none_or(|l| l >= n) {
                return Vec::new();
            }
        }
        self.p
            .recent
            .get()
            .iter()
            // Its whole name, tag and all (agentui's recent rows).
            .filter_map(|id| self.model(id))
            .collect()
    }

    /// Whether a rail's section is open (agentui's `sectionIsOpen`).
    fn section_open(self, section: &SharedString) -> bool {
        !self.p.closed_sections.with(|c| c.contains(section))
    }

    /// The rail's tabs shown: not a folded section's.
    fn entries(self) -> Vec<Entry> {
        self.all_entries()
            .into_iter()
            .filter(|e| e.section.as_ref().is_none_or(|s| self.section_open(s)))
            .collect()
    }

    /// The rail's runs of groups, each under its section's heading (if any).
    fn runs(self) -> Vec<Run> {
        let mut runs: Vec<Run> = Vec::new();
        for e in self.all_entries() {
            match runs.last_mut() {
                Some(r) if r.section == e.section => r.entries.push(e),
                _ => runs.push(Run {
                    key: match &e.section {
                        Some(s) => format!("section:{s}").into(),
                        None => format!("run:{}", runs.len()).into(),
                    },
                    first: runs.is_empty(),
                    section: e.section.clone(),
                    entries: vec![e],
                }),
            }
        }
        runs
    }

    /// The rail's entries: Recent first, then each group.
    fn all_entries(self) -> Vec<Entry> {
        match self.kept.with(|k| k.map(|k| k.0)) {
            Some(m) => m.get(),
            None => self.make_entries(),
        }
    }

    fn make_entries(self) -> Vec<Entry> {
        let mut out = Vec::new();
        let recent = self.recent_models();
        if !recent.is_empty() {
            out.push(Entry {
                key: "recent".into(),
                id: "recent".into(),
                label: self.labels().recent,
                section: None,
                recent: true,
                models: recent.into(),
                group: None,
            });
        }
        self.groups.with(|gs| {
            for (at, g) in gs.iter().enumerate() {
                out.push(Entry {
                    key: format!("group:{}", g.id).into(),
                    id: g.id.clone(),
                    label: g.label.clone(),
                    section: g.section.clone(),
                    recent: false,
                    models: Rc::from([]),
                    group: Some(at),
                });
            }
        });
        out
    }

    /// An entry's models, read in place: Recent's, or its group's.
    fn with_models<R>(self, e: &Entry, f: impl FnOnce(&[ModelOption]) -> R) -> R {
        match e.group {
            Some(at) => self.groups.with(|gs| match gs.get(at) {
                Some(g) => f(&g.models),
                None => f(&[]),
            }),
            None => f(&e.models),
        }
    }

    /// The models an entry's list shows, as its group lists them
    /// ([`Self::shown_of`], [`ModelOption::listed_in`]).
    fn shown_listed(self, e: &Entry) -> Vec<ModelOption> {
        self.with_models(e, |ms| match (self.limit(), e.recent) {
            (Some(l), false) => ms.iter().take(l).map(|m| m.listed_in(&e.label)).collect(),
            (_, true) => ms.to_vec(),
            (None, false) => ms.iter().map(|m| m.listed_in(&e.label)).collect(),
        })
    }

    /// The rail's shown entry: the one chosen, else the chosen model's
    /// group, else the first.
    fn active(self) -> Option<Entry> {
        match self.kept.with(|k| k.map(|k| k.1)) {
            Some(m) => m.get(),
            None => self.make_active(),
        }
    }

    fn make_active(self) -> Option<Entry> {
        let entries = self.entries();
        let choice = self.rail_choice.get();
        let value = self.value();
        entries
            .iter()
            .find(|e| Some(&e.key) == choice.as_ref())
            .or_else(|| {
                entries.iter().find(|e| {
                    !e.recent
                        && self
                            .with_models(e, |ms| ms.iter().any(|m| Some(&m.id) == value.as_ref()))
                })
            })
            .or_else(|| entries.first())
            .cloned()
    }

    /// The chosen model gone from the list, or not usable now.
    fn gone(self) -> bool {
        let Some(v) = self.p.value.get() else {
            return false;
        };
        match self.model(&v) {
            None => !self.busy(),
            Some(m) => m.unusable(),
        }
    }

    fn gone_name(self) -> SharedString {
        let v = self.p.value.get();
        self.p
            .value_label
            .get()
            .or_else(|| v.as_deref().and_then(|v| self.model(v)).map(|m| m.label))
            .or(v)
            .unwrap_or_default()
    }

    /// A model's thinking: its steps, the step shown, and a step chosen
    /// that it does not have.
    fn thinking(self, model: Option<&ModelOption>) -> (Vec<ModelEffort>, Option<ModelEffort>) {
        self.thinking_at(model, self.effort())
    }

    /// agentui's `thinkingOf`: a model's steps and the one `effort` names,
    /// else its default, else its first.
    fn thinking_at(
        self,
        model: Option<&ModelOption>,
        effort: Option<SharedString>,
    ) -> (Vec<ModelEffort>, Option<ModelEffort>) {
        let steps = model.map(|m| m.efforts.clone()).unwrap_or_default();
        let current = steps
            .iter()
            .find(|s| Some(&s.value) == effort.as_ref())
            .or_else(|| {
                steps
                    .iter()
                    .find(|s| Some(&s.value) == model.and_then(|m| m.default_effort.as_ref()))
            })
            .or_else(|| steps.first())
            .cloned();
        (steps, current)
    }

    /// The rows, as the query, the groups and the rail have them.
    fn items(self) -> Vec<CommandItem> {
        if let Some(key) = self.group_page() {
            let value = self.value();
            let Some(e) = self.all_entries().into_iter().find(|e| e.key == key) else {
                return Vec::new();
            };
            let mut items = Vec::new();
            let models: Vec<ModelOption> = self.with_models(&e, |ms| {
                ms.iter()
                    .map(|m| {
                        if e.recent {
                            m.clone()
                        } else {
                            m.listed_in(&e.label)
                        }
                    })
                    .collect()
            });
            let mut runs: Vec<(Option<SharedString>, Vec<&ModelOption>)> = vec![(None, vec![])];
            for m in models.iter() {
                match runs.iter_mut().find(|r| r.0 == m.section || e.recent) {
                    Some(r) => r.1.push(m),
                    None => runs.push((m.section.clone(), vec![m])),
                }
            }
            let prefix = if e.recent { "recent" } else { "model" };
            for (section, ms) in runs {
                for m in ms {
                    let i = CommandItem::new(format!("{prefix}:{}", m.id), name_of(m))
                        .disabled(m.unusable())
                        .checked(value.as_ref() == Some(&m.id));
                    items.push(match &section {
                        Some(h) => i.group(h.clone()),
                        None => i,
                    });
                }
            }
            return items;
        }
        if self.cards() {
            return Vec::new();
        }
        // Only the empty message replaces the list. Loading and errors keep the unset row.
        let empty_flat = self.flat() && self.total() == 0;
        if empty_flat && !self.busy() && self.p.error.with(Option::is_none) {
            return Vec::new();
        }
        let needle = self.query.get().trim().to_lowercase();
        let value = self.value();
        let mut items = Vec::new();
        let item = |prefix: &str, m: &ModelOption, group: Option<SharedString>| {
            let i = CommandItem::new(format!("{prefix}:{}", m.id), name_of(m))
                .disabled(m.unusable())
                .checked(value.as_ref() == Some(&m.id));
            match group {
                Some(g) => i.group(g),
                None => i,
            }
        };
        // agentui's `GroupModels`: under the heading (if any) those with no
        // section, then each section's under its name.
        let group_models = |items: &mut Vec<CommandItem>,
                            models: &[ModelOption],
                            heading: Option<SharedString>| {
            let mut runs: Vec<(Option<SharedString>, Vec<&ModelOption>)> = vec![(None, vec![])];
            for m in models {
                match runs.iter_mut().find(|r| r.0 == m.section) {
                    Some(r) => r.1.push(m),
                    None => runs.push((m.section.clone(), vec![m])),
                }
            }
            for (section, ms) in runs {
                let h = section.or_else(|| heading.clone());
                for m in ms {
                    items.push(item("model", m, h.clone()));
                }
            }
        };
        if let Some(u) = self.p.unset.get()
            && (self.flat() || self.single())
            && (needle.is_empty() || u.label.to_lowercase().contains(&needle))
        {
            items.push(CommandItem::new("unset", u.label.clone()).checked(value.is_none()));
        }
        let single = self.single();
        if !needle.is_empty() {
            let mut found = 0;
            // A search's groups: with scopes or places, every one's.
            let search_groups = self.search_groups();
            let single = search_groups.with(|g| g.len() == 1);
            let words = self.search_words();
            let mut at = 0;
            search_groups.with(|gs| {
                for g in gs {
                    for m in &g.models {
                        let hit = words.get(at).is_some_and(|w| w.contains(&needle));
                        at += 1;
                        if hit {
                            found += 1;
                            // One group's search: plain rows (agentui's
                            // `searchSingle`).
                            let m = if single {
                                m.plain(false)
                            } else {
                                m.listed_in(&g.label)
                            };
                            items.push(item(
                                "model",
                                &m,
                                (!single).then(|| self.search_heading(g)),
                            ));
                        }
                    }
                }
            });
            if self.p.custom_model.get() && found == 0 {
                let q: SharedString = self.query.get().trim().to_owned().into();
                items.push(CommandItem::new(
                    format!("custom:{q}"),
                    (self.labels().custom)(q),
                ));
            }
        } else if self.flat() {
            self.groups.with(|gs| {
                for g in gs {
                    let models: Vec<_> = g.models.iter().map(|m| m.listed_in(&g.label)).collect();
                    group_models(&mut items, &models, (!single).then(|| g.full_name()));
                }
            });
        } else if single {
            let recent = self.recent_models();
            for m in &recent {
                items.push(item("recent", &m.plain(true), Some(self.labels().recent)));
            }
            let (models, label) = self.groups.with(|g| {
                (
                    g[0].models
                        .iter()
                        .map(|m| m.listed_in(&g[0].label))
                        .collect::<Vec<_>>(),
                    g[0].label.clone(),
                )
            });
            group_models(&mut items, &self.shown_of(&models, false), Some(label));
        } else if let Some(active) = self.active() {
            if active.recent {
                for m in active.models.iter() {
                    items.push(item("recent", &m.plain(true), None));
                }
            } else {
                group_models(&mut items, &self.shown_listed(&active), None);
            }
        }
        items
    }

    /// How many of the shown list's models it leaves out (agentui's
    /// `MoreModels`).
    fn more(self) -> usize {
        if !self.query.get().trim().is_empty() || self.flat() {
            return 0;
        }
        if self.single() {
            let n = self.groups.with(|g| g[0].models.len());
            return n - self.limit().map_or(n, |l| l.min(n));
        }
        match self.active() {
            Some(a) if !a.recent => {
                let n = self.with_models(&a, <[ModelOption]>::len);
                n - self.limit().map_or(n, |l| l.min(n))
            }
            _ => 0,
        }
    }

    /// Where an id was typed (agentui's `customPlace`): the pane's group.
    fn custom_group(self, searching: bool) -> Option<SharedString> {
        if self.single() {
            return self.groups.with(|g| Some(g[0].id.clone()));
        }
        match self.active() {
            Some(a) if !searching && !a.recent => Some(a.id),
            _ => None,
        }
    }

    /// Shows a rail's entry: its list, the chosen model's row (or its
    /// first) highlighted.
    fn activate(self, key: &SharedString) {
        let entry = self.all_entries().into_iter().find(|e| &e.key == key);
        self.rail_choice.set(Some(key.clone()));
        self.query.set(SharedString::default());
        let Some(entry) = entry else { return };
        let models = self.shown_listed(&entry);
        let value = untracked(|| self.value());
        let model = models
            .iter()
            .find(|m| Some(&m.id) == value.as_ref() && !m.unusable())
            .or_else(|| models.iter().find(|m| !m.unusable()))
            .cloned();
        self.browsed.set(model.as_ref().map(|m| m.id.clone()));
        if let Some(m) = model {
            let id: SharedString =
                format!("{}:{}", if entry.recent { "recent" } else { "model" }, m.id).into();
            // The list's own highlight of the new rows, and this one, are
            // the picker's: unheard (cmdk's controlled value).
            self.placed.replace(true);
            let (api, placed) = (self.api, self.placed);
            after_answer(move || {
                if let Some(a) = api.api::<CommandApi>() {
                    a.highlight(id.to_string());
                }
                placed.replace(false);
            });
        }
    }

    /// Another place shown (agentui's `choosePlace`): its groups, from its
    /// first.
    fn choose_place(self, id: &SharedString) {
        if untracked(|| self.place()).as_ref() == Some(id) {
            return;
        }
        if self.draft.with_untracked(Option::is_some) {
            self.draft.update(|d| {
                if let Some(d) = d {
                    d.place = Some(id.clone());
                }
            });
        } else {
            self.cx.emit(ModelPickerEvent::PlaceChange(id.clone()));
        }
        self.show_other();
    }

    /// Another scope shown (agentui's `chooseScope`).
    fn choose_scope(self, id: &SharedString) {
        if untracked(|| self.scope()).as_ref() == Some(id) {
            return;
        }
        if self.draft.with_untracked(Option::is_some) {
            self.draft.update(|d| {
                if let Some(d) = d {
                    d.scope = Some(id.clone());
                }
            });
        } else {
            self.cx.emit(ModelPickerEvent::ScopeChange(id.clone()));
        }
        self.show_other();
    }

    /// agentui's `showOther`: the rail from its first, no highlight kept.
    fn show_other(self) {
        self.rail_choice.set(None);
        self.browsed.set(None);
    }

    fn choose(self, id: &str) {
        if id == "unset" {
            self.choose_unset();
            return;
        } else if let Some(model) = id
            .strip_prefix("model:")
            .or_else(|| id.strip_prefix("recent:"))
        {
            // A model of another scope or place takes the picker there.
            let (scope, place) = untracked(|| self.moves_for(model));
            // On a touch page, held (its tick moves).
            if self.draft.with_untracked(Option::is_some) {
                let moved = scope.is_some() || place.is_some();
                self.draft.update(|d| {
                    if let Some(d) = d {
                        d.value = Some(model.to_owned().into());
                        if scope.is_some() {
                            d.scope = scope.clone();
                        }
                        if place.is_some() {
                            d.place = place.clone();
                        }
                    }
                });
                if moved {
                    self.show_other();
                }
                return;
            }
            if let Some(scope) = scope {
                self.cx.emit(ModelPickerEvent::ScopeChange(scope));
            }
            if let Some(place) = place {
                self.cx.emit(ModelPickerEvent::PlaceChange(place));
            }
            self.cx
                .emit(ModelPickerEvent::ValueChange(model.to_owned().into()));
        } else if let Some(typed) = id.strip_prefix("custom:") {
            self.cx.emit(ModelPickerEvent::CustomModel {
                id: typed.to_owned().into(),
                group: self.custom_group(true),
                scope: self.scope(),
                place: self.place(),
                page: self.page.with_untracked(Page::of),
            });
        } else {
            return;
        }
        self.close_on_choice();
    }
}

/// agentui's `ModelPicker`: the conversation's model and its thinking, in a
/// composer's toolbar (or a form's field). Its trigger says the model, its
/// group, its tag and its thinking step; its popup lists the models (one
/// list, or a search past `search_from`), the thinking under them, and
/// where the chosen model comes from.
#[component]
pub fn ModelPicker(props: ModelPickerProps, cx: Scope<ModelPickerEvent>) -> impl IntoElement {
    let p = ModelPickerPropsCopy {
        groups: props.groups,
        value: props.value,
        value_label: props.value_label,
        effort: props.effort,
        chooses_effort: props.chooses_effort,
        unset: props.unset,
        loading: props.loading,
        error: props.error,
        retries: props.retries,
        source: props.source,
        pinned: props.pinned,
        pins: props.pins,
        pin_save: props.pin_save,
        search_from: props.search_from,
        manages: props.manages,
        labels: props.labels,
        recent: props.recent,
        group_limit: props.group_limit,
        custom_model: props.custom_model,
        custom_input: props.custom_input,
        scopes: props.scopes,
        scope: props.scope,
        places: props.places,
        place: props.place,
        folds: props.folds,
        closed_sections: props.closed_sections,
        scope_icon: props.scope_icon,
        group_header: props.group_header,
        group_label_end: props.group_label_end,
        group_icon: props.group_icon,
        section_icon: props.section_icon,
        header: props.header,
        pages: props.pages,
        page_icon: props.page_icon,
        purposes: props.purposes,
        purpose_icon: props.purpose_icon,
        purpose_empty: props.purpose_empty,
        scopes_subtitle: props.scopes_subtitle,
        group_subtitle: props.group_subtitle,
        open: props.open,
        lazy_pages: props.lazy_pages,
    };
    let page = signal(Page::Main);
    let draft = signal(None::<Draft>);
    crate::popup::KeyboardInset::provide(move || {
        props.keyboard.get().unwrap_or_else(|| keyboard_height().0)
    });
    // agentui's `mainGroups`: the main page's (with scopes or places, the
    // shown one's).
    let main_groups = computed(move || {
        let scopes = !p.scopes.with(Vec::is_empty);
        let places = !p.places.with(Vec::is_empty);
        if !scopes && !places {
            return p.groups.get();
        }
        let held = draft.get();
        let scope = held.as_ref().map(|d| d.scope.clone()).unwrap_or_else(|| {
            p.scope
                .get()
                .or_else(|| p.scopes.with(|s| s.first().map(|s| s.id.clone())))
        });
        let place = held.as_ref().map(|d| d.place.clone()).unwrap_or_else(|| {
            p.place
                .get()
                .or_else(|| p.places.with(|s| s.first().map(|s| s.id.clone())))
        });
        p.groups.with(|gs| {
            gs.iter()
                .filter(|g| {
                    (!scopes || g.scope.is_none() || g.scope == scope)
                        && (!places || g.place.is_none() || g.place == place)
                })
                .cloned()
                .collect()
        })
    });
    // The groups shown: a further page's, else the main page's.
    let groups = computed(move || {
        if let Some(id) = page.with(Page::of) {
            return p
                .pages
                .with(|ps| ps.iter().find(|x| x.id == id).map(|x| x.groups.clone()))
                .unwrap_or_default();
        }
        main_groups.get()
    });
    let mp = Mp {
        p,
        groups,
        main_groups,
        kept: stored(None),
        words: stored(None),
        cx,
        query: signal(SharedString::default()),
        browsed: signal(None),
        api: component_ref::<nsh_base::Command>(),
        rail_choice: signal(None),
        typed: signal(SharedString::default()),
        fresh: stored(false),
        placed: stored(false),
        said: signal(SharedString::default()),
        page,
        draft,
        own_open: signal(untracked(|| props.default_open.get())),
        touch: !crate::platform::is_desktop(),
        select: stored(None),
    };
    // Opened by the app (`open`, `defaultOpen`): a touch page's draft too.
    effect(move || {
        if mp.is_open() && mp.touch && mp.draft.with_untracked(Option::is_none) {
            untracked(|| {
                mp.draft.set(Some(Draft {
                    value: mp.p.value.get(),
                    effort: mp.p.effort.get(),
                    scope: mp.scope(),
                    place: mp.place(),
                }))
            });
        }
    });
    let all = computed(move || mp.make_entries());
    let active = computed(move || mp.make_active());
    mp.kept.replace(Some((all, active)));
    // Made once the first search starts (not as it mounts or opens), then
    // kept while the groups stay, across openings.
    let wanted = signal(false);
    effect(move || {
        if !mp.query.with(|q| q.trim().is_empty()) && !wanted.get_untracked() {
            wanted.set(true);
        }
    });
    mp.words.replace(Some(computed(move || {
        if wanted.get() {
            mp.make_words()
        } else {
            Rc::default()
        }
    })));
    provide_context(mp);
    let show_effort = move || {
        props
            .show_effort
            .get()
            .unwrap_or_else(|| !(props.field.get() && !props.chooses_effort.get()))
    };
    let chosen = computed(move || props.value.get().and_then(|v| mp.model(&v)));
    let group_of = move || {
        let v = props.value.get()?;
        props.groups.with(|gs| {
            gs.iter()
                .find(|g| g.models.iter().any(|m| m.id == v))
                .map(|g| g.label.clone())
        })
    };
    let unset_chosen = move || props.value.get().is_none() && props.unset.get().is_some();
    let unavailable =
        move || (props.value.get().is_none() && props.unset.get().is_none()) || mp.gone();
    // The conversation's step, not a draft's.
    let current_effort = move || mp.thinking_at(chosen.get().as_ref(), props.effort.get()).1;
    let shown = move || -> SharedString {
        let labels = mp.labels();
        if let Some(u) = props.unset.get().filter(|_| unset_chosen()) {
            return u.label;
        }
        let Some(v) = props.value.get() else {
            return labels.unavailable;
        };
        if mp.gone() {
            return (labels.unavailable_value)(mp.gone_name());
        }
        let m = chosen.get();
        let name = [
            Some(
                m.as_ref()
                    .map(|m| m.label.clone())
                    .or_else(|| props.value_label.get())
                    .unwrap_or(v),
            ),
            m.as_ref().and_then(|m| m.badge.clone()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
        [
            props
                .show_group
                .get()
                .then(group_of)
                .flatten()
                .map(|s| s.to_string()),
            Some(name),
            show_effort()
                .then(current_effort)
                .flatten()
                .map(|e| e.label.to_string()),
        ]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" · ")
        .into()
    };
    // Its lead's words first, as the trigger shows them.
    let shown = move || -> SharedString {
        match props.lead.get() {
            Some(l) => format!("{l} · {}", shown()).into(),
            None => shown(),
        }
    };
    let muted_dot = |s: StyleRefinement| s.text_color(color::subtle_foreground());
    let tooltip = move || {
        props
            .shortcut
            .get()
            .map(|k| SharedString::from(format!("{} {k}", mp.labels().title)))
    };
    // agentui's `GroupBefore`: the group dropped whole where it does not
    // fit (its words wider than the room they have), back once the room
    // the trigger is in is as wide as it needed.
    let room = signal(0.0f32);
    let natural = signal(0.0f32);
    let laid = signal(0.0f32);
    let dropped = signal(None::<f32>);
    effect(move || {
        let (room, natural, laid) = (room.get(), natural.get(), laid.get());
        match untracked(|| dropped.get()) {
            None if laid > 0.0 && natural - laid > 1.0 => dropped.set(Some(room + natural - laid)),
            Some(needed) if room >= needed => dropped.set(None),
            _ => {}
        }
    });
    // agentui's trigger is `w-fit`: a pill hugs its words; a field, or a
    // trigger given classes (agentui's `className` on it), fills.
    let field = props.field;
    let class = props.class;
    view()
        .min_w_0()
        .on_layout(move |b: &Bounds<Points>| room.set(b.size.width.0))
        .style_with(move |s| {
            if field.get() || class.with(Option::is_some) {
                s
            } else {
                s.self_start()
            }
        })
        .child(
            composer_select()
                .page(true)
                .value(move || props.value.get().map(|v| format!("model:{v}").into()))
                // Its own: Escape on a page goes back, not out.
                .open(move || Some(mp.is_open()))
                .on_open_change(move |e: &ComposerSelectEvent| {
                    if let ComposerSelectEvent::OpenChange(open, why) = e {
                        mp.ask_open(*open, why);
                    }
                })
                .child(
                    composer_select_trigger()
                        .field(props.field)
                        .disabled(props.disabled)
                        .test_id(props.test_id)
                        .class(props.class)
                        .tooltip(tooltip)
                        .accessibility_label(move || Some((mp.labels().trigger)(shown())))
                        // agentui's `triggerLead`: never cut short, what is
                        // after it is; set apart by a dot in grey.
                        .child(when(
                            move || {
                                props.lead.with(Option::is_some)
                                    || props.lead_icon.with(Option::is_some)
                            },
                            move || {
                                view()
                                    .test_id("model-picker:trigger-lead")
                                    .flex_row()
                                    .items_center()
                                    .gap_1()
                                    .flex_shrink_0()
                                    .whitespace_nowrap()
                                    .child(dynamic(move || {
                                        props
                                            .lead_icon
                                            .get()
                                            .map(|r| r.render("lead", "lead".into()))
                                    }))
                                    .child(when(
                                        move || props.lead.with(Option::is_some),
                                        move || {
                                            text(move || props.lead.get().unwrap_or_default())
                                                .whitespace_nowrap()
                                        },
                                    ))
                            },
                        ))
                        .child(when(
                            move || props.lead.with(Option::is_some),
                            move || text("·").flex_shrink_0().style_with(muted_dot),
                        ))
                        .child(when(
                            move || unavailable() && !unset_chosen(),
                            || glyph_stroked(|| IconName::Alert02, None, "2").size_3p5(),
                        ))
                        // The chosen model's group's mark (agentui's
                        // `selectedIcon`): the first group with it.
                        .child(dynamic(move || {
                            if unavailable() || unset_chosen() || !props.show_group_icon.get() {
                                return None;
                            }
                            let v = props.value.get()?;
                            let id = props.groups.with(|gs| {
                                gs.iter()
                                    .find(|g| g.models.iter().any(|m| m.id == v))
                                    .map(|g| g.id.clone())
                            })?;
                            let r = props.group_icon.get()?;
                            Some(
                                view()
                                    .test_id("model-picker:group-icon")
                                    .flex_shrink_0()
                                    .child(r.render(format!("trigger-icon:{id}"), id)),
                            )
                        }))
                        .child(when(
                            move || {
                                !unavailable()
                                    && !unset_chosen()
                                    && props.show_group.get()
                                    && group_of().is_some()
                                    && dropped.get().is_none()
                            },
                            move || {
                                let words = move || format!("{} ·", group_of().unwrap_or_default());
                                view()
                                    .min_w_0()
                                    .flex_shrink(1000.0)
                                    .on_layout(move |b: &Bounds<Points>| laid.set(b.size.width.0))
                                    .child(
                                        text(words)
                                            .test_id("model-picker:trigger-group")
                                            .number_of_lines(1)
                                            .style_with(muted_dot),
                                    )
                                    // Its words' own width, out of the row.
                                    .child(
                                        text(words)
                                            .absolute()
                                            .opacity(0.0)
                                            .accessible(false)
                                            .whitespace_nowrap()
                                            .on_layout(move |b: &Bounds<Points>| {
                                                natural.set(b.size.width.0)
                                            }),
                                    )
                            },
                        ))
                        .child(
                            view()
                                .test_id("model-picker:trigger-value")
                                .min_w_0()
                                .flex_shrink(1.0)
                                .child(composer_select_value().text(move || {
                                    Some(
                                        if let Some(u) =
                                            props.unset.get().filter(|_| unset_chosen())
                                        {
                                            u.label
                                        } else if props.value.get().is_none() {
                                            mp.labels().unavailable
                                        } else if unavailable() {
                                            mp.gone_name()
                                        } else {
                                            chosen
                                                .get()
                                                .map(|m| m.label)
                                                .or_else(|| props.value_label.get())
                                                .or_else(|| props.value.get())
                                                .unwrap_or_default()
                                        },
                                    )
                                })),
                        )
                        .child(when(
                            move || {
                                !unavailable()
                                    && !unset_chosen()
                                    && chosen.get().and_then(|m| m.badge).is_some()
                            },
                            move || {
                                text(move || chosen.get().and_then(|m| m.badge).unwrap_or_default())
                                    .app_class(Some(SharedString::from(BADGE)))
                            },
                        ))
                        .child(when(
                            move || {
                                !unavailable()
                                    && !unset_chosen()
                                    && show_effort()
                                    && current_effort().is_some()
                            },
                            move || {
                                text(move || {
                                    format!(
                                        "· {}",
                                        current_effort().map(|e| e.label).unwrap_or_default()
                                    )
                                })
                                .flex_shrink_0()
                                .style_with(muted_dot)
                            },
                        ))
                        .child(dynamic(move || {
                            props.trigger_end.get().map(|r| {
                                view()
                                    .test_id("model-picker:trigger-end")
                                    .flex_row()
                                    .items_center()
                                    .flex_shrink_0()
                                    .child(r.render("trigger-end", "trigger-end".into()))
                            })
                        })),
                )
                .child(
                    composer_select_content()
                        .title(move || mp.labels().title)
                        .done_label(move || mp.labels().done)
                        .back_label(move || mp.labels().back)
                        .test_id(Some(SharedString::from("model-picker:popup:content")))
                        // One list as wide as one group's; a rail and a pane
                        // wider; with scopes, their rail's 48 points more.
                        // The main page's (agentui's), kept wide where a page
                        // of `pages` has groups to show in a rail.
                        .class(move || {
                            let scopes = !props.scopes.with(Vec::is_empty);
                            let narrow = (mp.main_single() || mp.main_flat()) && !mp.wide_pages();
                            Some(SharedString::from(
                                match (scopes, mp.main_single(), narrow) {
                                    (true, true, _) => "w-96 p-0",
                                    (true, false, _) => "w-132 p-0",
                                    (false, _, false) => "w-120 p-0",
                                    (false, _, true) => "w-84 p-0",
                                },
                            ))
                        })
                        // A touch-first screen's nav bar: Cancel or Back,
                        // the page's title, Done.
                        .page_header(touch_header(mp))
                        .child(model_picker_body())
                        // The app's rows and Manage, placed here, not in the
                        // body: a caller's children reach only the
                        // component's own views.
                        .child(when(
                            move || {
                                (props.manages.get() || !props.children.with(Children::is_empty))
                                    && mp.query.get().trim().is_empty()
                                    && mp.page.with(|p| *p == Page::Main)
                            },
                            move || {
                                view()
                                    .px_2()
                                    .pb_1()
                                    .child(view().child(props.children))
                                    .child(when(
                                        move || props.manages.get(),
                                        move || {
                                            let select = ComposerSelectCx::current();
                                            composer_select_row(view())
                                                .role(AccessibilityRole::Button)
                                                .focusable(true)
                                                .optional_label(move || Some(mp.labels().manage))
                                                .on_press(move || {
                                                    if let Some(s) = select {
                                                        s.set_open(false, reason::ITEM_PRESS);
                                                    }
                                                    mp.cx.emit(ModelPickerEvent::Manage);
                                                })
                                                .child(
                                                    glyph_stroked(
                                                        || IconName::Settings01,
                                                        None,
                                                        "2",
                                                    )
                                                    .size_4(),
                                                )
                                                .child(
                                                    text(move || mp.labels().manage)
                                                        .min_w_0()
                                                        .number_of_lines(1),
                                                )
                                        },
                                    ))
                            },
                        )),
                ),
        )
}

/// The popup's content, made under the select (it reads its context).
#[component]
fn ModelPickerBody() -> impl IntoElement {
    let mp = use_context::<Mp>().expect("ModelPickerBody is in a ModelPicker");
    let p = mp.p;
    let select = ComposerSelectCx::current();
    mp.select.replace(select);
    if let Some(s) = select {
        s.escape_stays(move || mp.page.with_untracked(|p| *p != Page::Main));
    }
    let items = computed(move || mp.items());
    let flat = computed(move || mp.flat());
    // As it opens: one list on the chosen model, the focus on it (or the
    // search, a search's).
    if let Some(s) = select {
        effect(move || {
            if !s.popup.is_open() {
                return;
            }
            let api = mp.api;
            let at = untracked(|| mp.value().map(|v| format!("model:{v}")))
                .or_else(|| untracked(|| p.unset.get()).map(|_| "unset".to_owned()));
            // The first rows' highlight is not the keys'.
            mp.placed.replace(true);
            after_answer(move || {
                if let Some(a) = api.api::<CommandApi>() {
                    if let Some(at) = at.filter(|_| untracked(|| flat.get())) {
                        a.highlight(at);
                    }
                    // Not on a phone, where the keyboard would cover the
                    // list; and not where the main page has no list or
                    // search to focus.
                    if !s.touch && !untracked(|| mp.main_empty()) {
                        a.focus();
                    }
                }
                mp.placed.replace(false);
            });
        });
    }
    let row = move |entry: &CommandEntry| {
        let id = entry.id.clone();
        if let Some(typed) = id.strip_prefix("custom:") {
            let words = untracked(|| (mp.labels().custom)(typed.to_owned().into()));
            return view()
                .flex_row()
                .items_center()
                .gap_2()
                .min_w_0()
                .child(glyph_stroked(|| IconName::PlusSign, None, "2").size_4())
                .child(text(words).min_w_0().flex_1().number_of_lines(1))
                .into_element();
        }
        let needle = untracked(|| mp.query.get()).trim().to_lowercase();
        let model_id = id
            .strip_prefix("model:")
            .or_else(|| id.strip_prefix("recent:"))
            .map(str::to_owned);
        // agentui's plain rows: a recent model's, a search's in one group.
        let plain = if id.starts_with("recent:") {
            Some(true)
        } else if !needle.is_empty() && untracked(|| mp.single()) {
            Some(false)
        } else {
            None
        };
        let model = model_id
            .as_deref()
            .and_then(|m| {
                untracked(|| match plain {
                    Some(true) => mp.model(m),
                    _ => mp.listed(m),
                })
            })
            .map(|m| match plain {
                Some(badge) => m.plain(badge),
                None => m,
            });
        let label = model
            .as_ref()
            .map(|m| m.label.to_string())
            .unwrap_or_else(|| entry.label.to_string());
        let at = (!needle.is_empty())
            .then(|| label.to_lowercase().find(&needle))
            .flatten();
        let name = match at {
            Some(at) => text("")
                .number_of_lines(1)
                .child(text(label[..at].to_owned()))
                .child(
                    text(label[at..at + needle.len()].to_owned()).font_weight(FontWeight::SEMIBOLD),
                )
                .child(text(label[at + needle.len()..].to_owned()))
                .into_element(),
            None => text(label.clone()).number_of_lines(1).into_element(),
        };
        let name = match &model_id {
            Some(m) => view()
                .test_id(&format!("model-name:{m}"))
                .min_w_0()
                .child(name)
                .into_element(),
            None => name,
        };
        let badge = model.as_ref().and_then(|m| m.badge.clone());
        let (detail, reveal) = match &model {
            Some(m) if m.disabled_reason.is_some() => (m.disabled_reason.clone(), false),
            Some(m) => (m.detail.clone(), true),
            None => (untracked(|| p.unset.get()).and_then(|u| u.detail), false),
        };
        view()
            .flex_row()
            .items_center()
            .min_w_0()
            .style_with(move |s| {
                if entry_checked(&id) {
                    s.font_weight(FontWeight::MEDIUM)
                } else {
                    s
                }
            })
            .child(
                view()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .min_w_0()
                    .flex_shrink(1.0)
                    .child(name)
                    .child(badge.map(|b| text(b).app_class(Some(SharedString::from(BADGE))))),
            )
            .child(detail.map(|d| {
                let t = text(d);
                let t = match &model_id {
                    Some(m) => t.test_id(&format!("model-detail:{m}")),
                    None => t,
                };
                t.number_of_lines(1)
                    .app_class(Some(SharedString::from(if reveal {
                        DETAIL_REVEAL
                    } else {
                        DETAIL
                    })))
            }))
            .into_element()
    };
    // The chosen row is a step bolder (`data-checked:font-medium`).
    fn entry_checked(id: &str) -> bool {
        use_context::<Mp>().is_some_and(|mp| {
            let v = mp.value();
            v.as_ref().is_some_and(|v| {
                id.strip_prefix("model:")
                    .or_else(|| id.strip_prefix("recent:"))
                    == Some(v.as_str())
            }) || (id == "unset" && v.is_none())
        })
    }
    // A group's heading (agentui's `headingOf`): its name, and the app's
    // after it (`labelEnd`).
    let heading = move |g: &CommandGroup| {
        let h = g.heading.clone();
        let id = untracked(|| {
            mp.groups.with(|gs| {
                gs.iter()
                    .find(|x| x.full_name() == h || x.label == h || mp.search_heading(x) == h)
                    .map(|x| x.id.clone())
            })
        });
        let end = id.clone().and_then(|id| {
            untracked(|| p.group_label_end.get()).map(|r| r.render(format!("heading-end:{id}"), id))
        });
        // agentui's `GroupModels`: a one-list group's own header under its
        // heading (not a search's).
        let header = id
            .filter(|_| untracked(|| mp.query.with(|q| q.trim().is_empty())))
            .and_then(|id| {
                untracked(|| p.group_header.get()).map(|r| {
                    view()
                        .px_0()
                        .pb_1()
                        .child(r.render(format!("list-header:{id}"), id))
                })
            });
        view()
            .flex_col()
            .min_w_0()
            .child(
                view()
                    .px_2()
                    .py_1()
                    .flex_row()
                    .items_center()
                    .gap_1()
                    .min_w_0()
                    .child(text(g.heading.clone()).min_w_0().number_of_lines(1))
                    .child(end),
            )
            .child(header)
    };
    // No empty panes while a place's groups are coming.
    let panes = computed(move || mp.panes() && !(mp.busy() && mp.total() == 0));
    let active = computed(move || mp.active());
    let searching_now = move || !mp.query.get().trim().is_empty();
    let foot_height = signal(0.0f32);
    let rail_ref = element_ref();
    let pane_ref = element_ref();
    let rail_focused = signal(false);
    rail_ref.on_focus_in(move || rail_focused.set(true));
    rail_ref.on_focus_out(move || rail_focused.set(false));
    let custom_focused = signal(false);
    let foot_ref = element_ref();
    let foot_focused = signal(false);
    foot_ref.on_focus_in(move || foot_focused.set(true));
    foot_ref.on_focus_out(move || foot_focused.set(false));
    let tab_refs: Stored<Vec<(SharedString, ElementRef)>> = stored(Vec::new());
    let focus_tab = move |key: SharedString| {
        after_answer(move || {
            if let Some(r) = tab_refs.with(|t| t.iter().find(|(k, _)| *k == key).map(|(_, r)| *r)) {
                r.focus();
            }
        });
    };
    // Over the rail and the list, under the search: the places (agentui's
    // `PlaceRow`) and several groups' unset row.
    let places_shown = computed(move || !p.places.with(Vec::is_empty));
    let unset_shown = computed(move || {
        !mp.flat()
            && !mp.single()
            && p.unset.with(|u| {
                u.as_ref().is_some_and(|u| {
                    let needle = mp.query.get().trim().to_lowercase();
                    needle.is_empty() || u.label.to_lowercase().contains(&needle)
                })
            })
    });
    let over_height = signal(0.0f32);
    let under_search = move || {
        33.0 + if places_shown.get() || unset_shown.get() {
            over_height.get()
        } else {
            0.0
        }
    };
    let place_row = when(
        move || places_shown.get(),
        move || {
            view()
                .role(AccessibilityRole::Group)
                .optional_label(move || Some(mp.labels().places))
                .flex_row()
                .gap_1()
                .px_1()
                .py_1()
                .border_b_1()
                .border_color(color::border())
                .overflow_hidden()
                .child(each(
                    move || p.places.get(),
                    |pl: &ModelPlace| pl.id.clone(),
                    move |pl: ReadSignal<ModelPlace>, _| {
                        let id = untracked(|| pl.with(|pl| pl.id.clone()));
                        let id2 = id.clone();
                        let chosen = computed(move || mp.place().as_ref() == Some(&id2));
                        let chosen = move || chosen.get();
                        view()
                            .role(AccessibilityRole::Button)
                            .focusable(true)
                            .optional_label(move || Some(pl.with(|pl| pl.label.clone())))
                            .accessibility_state(move || AccessibilityState {
                                pressed: Some(if chosen() {
                                    nsh_core::Checked::True
                                } else {
                                    nsh_core::Checked::False
                                }),
                                ..AccessibilityState::default()
                            })
                            .on_press(move || mp.choose_place(&id))
                            .focus_visible(crate::style::focus_ring_only)
                            .flex_row()
                            .flex_shrink_0()
                            .items_center()
                            .gap_2()
                            .h_7()
                            .px_2()
                            .rounded(px(number::radius_md()))
                            .whitespace_nowrap()
                            .app_class(Some(SharedString::from(
                                "hover:bg-muted hover:text-foreground",
                            )))
                            .style_with(move |s| {
                                let s = s
                                    .text_size(px(number::text_2sm()))
                                    .line_height(LineHeight::Points(px(number::leading_2sm())));
                                if chosen() {
                                    s.bg(color::muted())
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(color::foreground())
                                } else {
                                    s.text_color(color::muted_foreground())
                                }
                            })
                            .child(text(move || pl.with(|pl| pl.label.clone())))
                            .child(when(
                                move || pl.with(|pl| pl.dot),
                                move || {
                                    let id = untracked(|| pl.with(|pl| pl.id.clone()));
                                    view()
                                        .test_id(&format!("model-picker:dot:{id}"))
                                        .size_1p5()
                                        .flex_shrink_0()
                                        .rounded_full()
                                        .bg(color::muted_foreground())
                                },
                            ))
                            .child(when(
                                move || pl.with(|pl| pl.loading),
                                || spin().accessible(false).size_3p5(),
                            ))
                    },
                ))
        },
    );
    let unset_row = when(
        move || unset_shown.get(),
        move || {
            let select = ComposerSelectCx::current();
            let chosen = move || mp.value().is_none();
            view()
                .border_b_1()
                .border_color(color::border())
                .p_1()
                .child(
                    composer_select_row(view())
                        .test_id("model-picker:auto")
                        .role(AccessibilityRole::Button)
                        .focusable(true)
                        .optional_label(move || p.unset.get().map(|u| u.label))
                        .accessibility_state(move || AccessibilityState {
                            pressed: Some(if chosen() {
                                nsh_core::Checked::True
                            } else {
                                nsh_core::Checked::False
                            }),
                            ..AccessibilityState::default()
                        })
                        .on_press(move || mp.choose_unset())
                        .style_with(move |s| {
                            if chosen() {
                                s.font_weight(FontWeight::MEDIUM)
                            } else {
                                s
                            }
                        })
                        .child(
                            text(move || p.unset.get().map(|u| u.label).unwrap_or_default())
                                .min_w_0()
                                .number_of_lines(1),
                        )
                        .child(
                            text(move || p.unset.get().and_then(|u| u.detail).unwrap_or_default())
                                .number_of_lines(1)
                                .app_class(Some(SharedString::from(DETAIL))),
                        )
                        .child(when(chosen, || {
                            glyph_stroked(|| IconName::Tick02, None, "2").size_4()
                        })),
                )
        },
    );
    let over = view()
        .absolute()
        .left_0()
        .right_0()
        .top(px(33.0))
        .flex_col()
        .on_layout(move |b: &Bounds<Points>| over_height.set(b.size.height.0))
        .child(place_row)
        .child(unset_row);
    // The shown group's own header, over its list in the pane (agentui's
    // `GroupHeader` at the rows' words), measured.
    let header_id = computed(move || {
        if !panes.get() || searching_now() || p.group_header.with(Option::is_none) {
            return None;
        }
        active.get().filter(|a| !a.recent).map(|a| a.id)
    });
    let header_height = signal(0.0f32);
    let header_h = move || {
        if header_id.get().is_some() {
            header_height.get()
        } else {
            0.0
        }
    };
    let group_header = when(
        move || header_id.get().is_some(),
        move || {
            view()
                .absolute()
                .left_36()
                .right_0()
                .top(move || px(under_search()))
                .px_3()
                .pt_2()
                .pb_1()
                .on_layout(move |b: &Bounds<Points>| header_height.set(b.size.height.0))
                .child(dynamic(move || {
                    let id = header_id.get()?;
                    p.group_header.get().map(|r| r.render(id.clone(), id))
                }))
        },
    );
    // agentui's pane height: the taller of the rail and the shown group's
    // list (with its header and foot), up to 320 points. The rail: rows 32
    // in 4 of padding, 28 for each section's heading, 9 (a rule and room)
    // after the first run; a list: rows 32 in 4, 28 for how many more and
    // each section's heading.
    let pane_height = move || {
        let runs = mp.runs();
        let entries = mp.entries().len();
        let headings = runs.iter().filter(|r| r.section.is_some()).count();
        let separated = runs
            .iter()
            .filter(|r| !r.first && r.section.is_some())
            .count();
        let (models, sections, more) = match active.get() {
            Some(a) => {
                let shown = mp.shown_listed(&a);
                let sections = if a.recent {
                    0
                } else {
                    let mut seen: Vec<&SharedString> = Vec::new();
                    for m in shown.iter().filter_map(|m| m.section.as_ref()) {
                        if !seen.contains(&m) {
                            seen.push(m);
                        }
                    }
                    seen.len()
                };
                (
                    shown.len(),
                    sections,
                    mp.with_models(&a, <[ModelOption]>::len) > shown.len(),
                )
            }
            None => (0, 0, false),
        };
        let rail = (2 + 8 * entries + 7 * headings + 2 * separated) as f32 * 4.0 + separated as f32;
        let list = (2 + 8 * models.max(1) + 7 * sections + if more { 7 } else { 0 }) as f32 * 4.0
            + header_h()
            + foot_height.get();
        rail.max(list).min(320.0)
    };
    let tab = move |e: Entry| {
        let key = e.key.clone();
        let me = element_ref();
        tab_refs.with(|t| t.push((key.clone(), me)));
        let (k1, k2, k3) = (key.clone(), key.clone(), key.clone());
        let selected = computed(move || {
            !searching_now() && active.with(|a| a.as_ref().is_some_and(|a| a.key == k1))
        });
        let selected = move || selected.get();
        let is_active = move || active.with(|a| a.as_ref().is_some_and(|a| a.key == k2));
        let id = e.id.clone();
        let label_end = (!e.recent)
            .then(|| {
                p.group_label_end
                    .get()
                    .map(|r| r.render(format!("end:{id}"), id.clone()))
            })
            .flatten();
        composer_select_row(view())
            .element_ref(&me)
            .role(AccessibilityRole::Tab)
            .focusable(is_active)
            .accessibility_controls(Some(pane_ref))
            .focus_visible(crate::style::focus_ring_only)
            .optional_label(Some(e.full_name()))
            .accessibility_state(move || AccessibilityState {
                selected: selected(),
                ..AccessibilityState::default()
            })
            .on_press(move || mp.activate(&k3))
            .style_with(move |s| {
                if selected() {
                    s.bg(color::muted())
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color::foreground())
                } else {
                    s.text_color(color::muted_foreground())
                }
            })
            .child(
                e.recent
                    .then(|| glyph_stroked(|| IconName::Clock01, None, "2").size_4()),
            )
            .child(
                (!e.recent)
                    .then(|| {
                        p.group_icon
                            .get()
                            .map(|r| r.render(format!("tab-icon:{id}"), id.clone()))
                    })
                    .flatten()
                    .map(|i| view().flex_shrink_0().child(i)),
            )
            .child(text(e.label.clone()).min_w_0().flex_1().number_of_lines(1))
            .child(label_end.map(|l| {
                view()
                    .flex_shrink_0()
                    .style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                    })
                    .child(l)
            }))
    };
    let section_mark = move |section: SharedString| {
        untracked(|| p.section_icon.get()).map(|r| {
            view()
                .flex_shrink_0()
                .child(r.render(format!("section-icon:{section}"), section))
        })
    };
    // A section's heading over its groups: a button that folds it where
    // the app says (agentui's `onSectionOpenChange`), else its name, said
    // in each tab's name.
    let section_heading = move |section: SharedString, count: usize| {
        let s2 = section.clone();
        let open = move || mp.section_open(&s2);
        let row = |v: nsh_core::element::View| {
            v.flex_row()
                .items_center()
                .gap_2()
                .h_7()
                .px_2()
                .style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(color::foreground())
                })
        };
        if !untracked(|| p.folds.get()) {
            return row(view())
                .accessible(false)
                .child(section_mark(section.clone()))
                .child(text(section).min_w_0().number_of_lines(1))
                .into_element();
        }
        let (s3, s4) = (section.clone(), section.clone());
        let open2 = open.clone();
        let open3 = open.clone();
        let open4 = open.clone();
        row(view())
            .role(AccessibilityRole::Button)
            .focusable(true)
            .focus_visible(crate::style::focus_ring_only)
            .rounded(px(number::radius_md()))
            .app_class(Some(SharedString::from("hover:bg-muted")))
            .optional_label(move || {
                Some(if open() {
                    s3.clone()
                } else {
                    format!("{s3} {}", (mp.labels().section_groups)(count as f64)).into()
                })
            })
            .accessibility_state(move || AccessibilityState {
                expanded: Some(open2()),
                ..AccessibilityState::default()
            })
            .on_press(move || {
                let open = mp.section_open(&s4);
                mp.cx
                    .emit(ModelPickerEvent::SectionOpenChange(s4.clone(), !open));
            })
            .child(section_mark(section.clone()))
            .child(text(section).min_w_0().flex_1().number_of_lines(1))
            .child(when(
                move || !open3(),
                move || {
                    text(count.to_string())
                        .accessible(false)
                        .flex_shrink_0()
                        .font_weight(FontWeight::NORMAL)
                        .style_with(|s| s.text_color(color::subtle_foreground()))
                },
            ))
            // Folded, an arrow to open it (open, agentui's shows on hover
            // only: the name has the room).
            .child(when(
                move || !open4(),
                || glyph_stroked(|| IconName::ArrowRight01, None, "2").size_3p5(),
            ))
            .into_element()
    };
    let rail = when(
        move || panes.get(),
        move || {
            view()
                .absolute()
                .z_index(1)
                .left_0()
                .top(move || px(under_search()))
                .w_36()
                .h(move || px(pane_height()))
                .child(
                    view()
                        .element_ref(&rail_ref)
                        .role(AccessibilityRole::Tablist)
                        .optional_label(move || Some(mp.labels().groups))
                        .w_full()
                        .flex_col()
                        .p_1()
                        .border_r_1()
                        .border_color(color::border())
                        .overflow_hidden()
                        .style_with(move |s| s.h(px(pane_height())))
                        .child(each(
                            move || mp.runs(),
                            |r: &Run| r.key.clone(),
                            move |r: ReadSignal<Run>, _| {
                                let (section, first) =
                                    untracked(|| r.with(|r| (r.section.clone(), r.first)));
                                let s2 = section.clone();
                                view()
                                    .flex_col()
                                    // Set apart from the one before: a rule and room.
                                    .style_with(move |s| {
                                        if !first && section.is_some() {
                                            s.mt_1()
                                                .pt_1()
                                                .border_t_1()
                                                .border_color(color::border())
                                        } else {
                                            s
                                        }
                                    })
                                    .child(s2.clone().map(|sec| {
                                        dynamic(move || {
                                            let n = r.with(|r| r.entries.len());
                                            Some(section_heading(sec.clone(), n))
                                        })
                                    }))
                                    .child(each(
                                        move || {
                                            let open =
                                                s2.as_ref().is_none_or(|s| mp.section_open(s));
                                            if open {
                                                r.with(|r| r.entries.clone())
                                            } else {
                                                Vec::new()
                                            }
                                        },
                                        |e: &Entry| e.key.clone(),
                                        move |e: ReadSignal<Entry>, _| tab(untracked(|| e.get())),
                                    ))
                            },
                        )),
                )
        },
    );
    // Command owns the search, listbox and footer as siblings. Keep the
    // right column's layout probe separate from the accessible panel.
    let pane_bounds = when(
        move || panes.get(),
        move || {
            view()
                .test_id("model-picker:pane")
                .accessibility_elements_hidden(true)
                .absolute()
                .left_36()
                .right_0()
                .top(move || px(under_search()))
                .h(move || px(pane_height()))
                .pointer_events(nsh_core::PointerEvents::None)
        },
    );
    let row_text_ = |s: StyleRefinement| {
        s.text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs())))
            .text_color(color::subtle_foreground())
    };
    // Under the list: how many more, then (beside the rail) the pane's
    // foot, the field for an id and the thinking.
    let footer = view()
        .flex_col()
        .flex_shrink_0()
        .style_with(move |s| if panes.get() { s.ml(px(144.0)) } else { s })
        .child(when(
            move || mp.more() > 0,
            move || {
                text(move || (mp.labels().more)(mp.more() as f64))
                    .px_3()
                    .pt_1()
                    .pb_2()
                    .style_with(row_text_)
            },
        ))
        .child(
            view()
                .element_ref(&foot_ref)
                .test_id("model-picker:pane-foot")
                .on_layout(move |b: &Bounds<Points>| foot_height.set(b.size.height.0))
                .style_with(move |s| {
                    let shown = (p.custom_input.get() && p.custom_model.get())
                        || (panes.get() && pane_thinking_shown(mp));
                    if shown { s } else { s.hidden() }
                })
                .child(when(
                    move || p.custom_input.get() && p.custom_model.get(),
                    move || custom_field(mp, custom_focused),
                ))
                .child(when(
                    move || panes.get() && pane_thinking_shown(mp),
                    move || {
                        view()
                            .border_t_1()
                            .border_color(color::border())
                            .py_1()
                            .child(picker_effort_slider(
                                mp,
                                computed(move || slider_model_of(mp)),
                            ))
                    },
                )),
        );
    let command = nsh_base::command()
        .component_ref(&mp.api)
        .relative()
        .style_with(move |s| {
            if panes.get() {
                s.h(px(under_search() + pane_height())).flex_col()
            } else {
                s
            }
        })
        .header(view().child(over).child(pane_bounds).child(group_header))
        .footer(footer)
        .items(move || items.get())
        .query(move || Some(mp.query.get()))
        .filterable(false)
        .searchable(move || !flat.get() && mp.group_page().is_none())
        .placeholder(move || Some(mp.labels().search))
        .accessibility_label(move || Some(mp.labels().title))
        .search_accessibility_label(move || Some(mp.labels().search))
        .search_bar_class(Some(SharedString::from(SEARCH_BAR)))
        .search_class(Some(SharedString::from(SEARCH)))
        // Under the places, the unset row and the group's header.
        // Under the places, the unset row and the group's header: a class
        // (the list's style is not re-read as they are measured).
        .list_class(move || {
            let at = (under_search() - 33.0 + header_h()).round();
            let base = if panes.get() {
                "ml-36 flex-1 min-h-0 py-1"
            } else {
                LIST
            };
            Some(SharedString::from(if at > 0.0 {
                format!("{base} mt-[{at}px]")
            } else {
                base.to_owned()
            }))
        })
        .item_class(Some(SharedString::from(ITEM)))
        .group_class(Some(SharedString::from(GROUP)))
        .separator_class(Some(SharedString::from(SEPARATOR)))
        .render_item(row)
        .render_group(heading)
        .search_prefix(
            view().flex_row().items_center().pr_2().child(
                glyph_stroked(|| IconName::Search01, None, "2")
                    .size_4()
                    .opacity(0.5),
            ),
        )
        .search_suffix(view().flex_row().items_center().pr_3().child(when(
            move || !mp.query.get().trim().is_empty(),
            move || {
                text(move || {
                    let shown = items.with(|i| i.iter().filter(|i| i.id != "unset").count());
                    (mp.labels().count)(shown as f64, mp.searched_total() as f64)
                })
                .accessible(false)
                .style_with(|s| {
                    s.text_size(px(number::text_2xs()))
                        .line_height(LineHeight::Points(px(16.0)))
                        .text_color(color::subtle_foreground())
                })
            },
        )))
        .empty(
            text(move || {
                if mp.total() == 0 {
                    mp.labels().none
                } else {
                    mp.labels().empty
                }
            })
            .py_6()
            .text_center()
            // Not while the models are coming, an error says why, or the
            // unset row is there (agentui's `CommandEmpty`).
            .style_with(move |s| {
                let s = s
                    .text_size(px(number::text_sm()))
                    .line_height(LineHeight::Points(px(number::leading_sm())));
                if mp.busy() || p.error.with(Option::is_some) || mp.cards() {
                    s.hidden()
                } else {
                    s
                }
            }),
        )
        .on_select(move |id: &SharedString| mp.choose(id))
        .on_query_change(move |q: &SharedString| {
            mp.query.set(q.clone());
        })
        .on_highlight_change(move |h: &Option<SharedString>| {
            // The keys' highlight shows its model's thinking; the pointer's
            // gives the chosen one's back.
            if mp.placed.with(|p| *p) {
                return;
            }
            if !mp.fresh.replace(true) {
                after_answer(move || {
                    mp.fresh.replace(false);
                });
            }
            mp.browsed.set(
                h.as_ref()
                    .and_then(|h| {
                        h.strip_prefix("model:")
                            .or_else(|| h.strip_prefix("recent:"))
                    })
                    .map(|m| SharedString::from(m.to_owned())),
            );
        })
        .on_cancel(move || {
            if let Some(s) = select {
                s.set_open(false, reason::ESCAPE_KEY);
            }
        });
    let gone = when(
        move || mp.gone(),
        move || {
            view()
                .mx_2()
                .mt_1()
                .px_2()
                .py_1()
                .flex_row()
                .items_start()
                .gap_2()
                .child(
                    glyph_stroked(|| IconName::Alert02, None, "2")
                        .size_4()
                        .mt(px(2.0)),
                )
                .child(
                    text(move || (mp.labels().value_gone)(mp.gone_name()))
                        .flex_1()
                        .min_w_0()
                        .style_with(|s| {
                            s.text_size(px(number::text_2sm()))
                                .line_height(LineHeight::Points(px(number::leading_2sm())))
                                .text_color(color::muted_foreground())
                        }),
                )
        },
    );
    let row_text = |s: StyleRefinement| {
        s.text_size(px(number::text_2sm()))
            .line_height(LineHeight::Points(px(number::leading_2sm())))
            .text_color(color::muted_foreground())
    };
    // The model the thinking is of: the one the keys are on, else the chosen.
    let slider_model = computed(move || slider_model_of(mp));
    // Under the list, but beside a rail (in the pane's foot).
    // On a touch-first screen with groups, on a group's own page.
    let thinking = move || !panes.get() && !mp.cards() && pane_thinking_shown(mp);
    let main_rows =
        move || mp.page.with(|p| *p == Page::Main) && !mp.query.with(|q| !q.trim().is_empty());
    let page_rows_shown =
        move || main_rows() && (!p.purposes.with(Vec::is_empty) || !p.pages.with(Vec::is_empty));
    let searching = move || !mp.query.get().trim().is_empty();
    let source_row = move || {
        !searching()
            && mp.page.with(|p| *p == Page::Main)
            && mp.value().is_some()
            && (p.source.get().is_some() || p.pins.get())
    };
    let more = move || {
        thinking()
            || mp.busy()
            || p.error.get().is_some()
            || source_row()
            || page_rows_shown()
            || (main_rows() && p.manages.get())
    };
    let foot = view()
        .border_t_1()
        .border_color(color::border())
        .py_1()
        .style_with(move |s| if more() { s } else { s.hidden() })
        .child(when(thinking, move || {
            picker_effort_slider(mp, slider_model)
        }))
        .child(when(
            move || mp.busy(),
            move || {
                view()
                    .test_id("model-picker:refreshing")
                    .accessibility_live_region(|| LiveRegion::Polite)
                    .mx_2()
                    .min_h_8()
                    .px_2()
                    .py_1()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(spin())
                    .child(text(move || mp.labels().loading).style_with(row_text))
            },
        ))
        .child(when(
            move || !mp.busy() && p.error.get().is_some(),
            move || {
                view()
                    .role(AccessibilityRole::Alert)
                    .mx_2()
                    .min_h_8()
                    .px_2()
                    .py_1()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(glyph_stroked(|| IconName::Alert02, None, "2").size_4())
                    .child(
                        text(move || p.error.get().unwrap_or_default())
                            .min_w_0()
                            .flex_1()
                            .style_with(row_text),
                    )
                    .child(when(
                        move || p.retries.get(),
                        move || {
                            button()
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Xs)
                                .on_press(move || mp.cx.emit(ModelPickerEvent::Retry))
                                .child(text(move || mp.labels().retry))
                        },
                    ))
            },
        ))
        .child(when(source_row, move || {
            view()
                .mx_2()
                .min_h_8()
                .px_2()
                .py_1()
                .flex_row()
                .items_center()
                .gap_2()
                .child(
                    text(move || p.source.get().unwrap_or_default())
                        .min_w_0()
                        .flex_1()
                        .style_with(row_text),
                )
                .child(when(
                    move || p.pin_save.get() == ModelPinSave::Saving,
                    move || {
                        view()
                            .accessibility_live_region(|| LiveRegion::Polite)
                            .flex_row()
                            .items_center()
                            .gap_1()
                            .child(spin().size_3p5())
                            .child(text(move || mp.labels().saving).style_with(|s| {
                                s.text_size(px(number::text_xs()))
                                    .line_height(LineHeight::Points(px(number::leading_xs())))
                            }))
                    },
                ))
                .child(when(
                    move || p.pin_save.get() == ModelPinSave::Failed,
                    move || {
                        text(move || mp.labels().save_failed)
                            .role(AccessibilityRole::Alert)
                            .style_with(|s| {
                                s.text_size(px(number::text_xs()))
                                    .line_height(LineHeight::Points(px(number::leading_xs())))
                            })
                    },
                ))
                .child(when(
                    move || p.pins.get(),
                    move || {
                        button()
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .disabled(move || p.pin_save.get() == ModelPinSave::Saving || mp.gone())
                            .on_press(move || {
                                mp.cx
                                    .emit(ModelPickerEvent::PinnedChange(!p.pinned.get_untracked()))
                            })
                            .child(
                                glyph_stroked(
                                    move || {
                                        if p.pinned.get() {
                                            IconName::PinOff
                                        } else {
                                            IconName::Pin
                                        }
                                    },
                                    None,
                                    "2",
                                )
                                .size_3p5(),
                            )
                            .child(text(move || {
                                let l = mp.labels();
                                if p.pinned.get() { l.unpin } else { l.pin }
                            }))
                    },
                ))
        }))
        // The purposes' and further pages' rows, then (from ModelPicker)
        // the app's rows and Manage.
        .child(when(page_rows_shown, move || page_rows(mp)));
    // The keys: from the search, ← to the rail's tab (beside a rail), or
    // ←→ a step less or more thinking (one list); on a tab, ↑↓ Home End
    // move and show, → Return Space go to the search.
    let within = element_ref();
    let cmd_focused = signal(false);
    within.on_focus_in(move || cmd_focused.set(true));
    within.on_focus_out(move || cmd_focused.set(false));
    let keys = KeyOptions {
        when: nsh_core::keymap::When::Always,
        over_focused: nsh_core::keymap::OverFocused::Always,
        ..Default::default()
    };
    effect(move || {
        if !rail_focused.get() {
            return;
        }
        let entries = mp.entries();
        let at = active
            .get()
            .and_then(|a| entries.iter().position(|e| e.key == a.key))
            .unwrap_or(0);
        let last = entries.len().saturating_sub(1);
        for (key, to) in [
            ("up", at.saturating_sub(1)),
            ("down", (at + 1).min(last)),
            ("home", 0),
            ("end", last),
        ] {
            let k = entries.get(to).map(|e| e.key.clone());
            on_key_with(
                key,
                KeyOptions {
                    repeat: true,
                    ..keys
                },
                move |_| {
                    if let Some(k) = k.clone() {
                        mp.activate(&k);
                        focus_tab(k);
                    }
                },
            );
        }
        for key in ["right", "enter", "space"] {
            on_key_with(key, keys, move |_| {
                if let Some(a) = mp.api.api::<CommandApi>() {
                    a.focus();
                }
            });
        }
        // A letter typed on a tab starts a search with it (agentui's rail
        // hands a printable key to the search).
        for c in "abcdefghijklmnopqrstuvwxyz0123456789-.".chars() {
            for shift in [false, true] {
                if shift && !c.is_ascii_alphabetic() {
                    continue;
                }
                let stroke = if shift {
                    format!("shift+{c}")
                } else {
                    c.to_string()
                };
                let typed = if shift { c.to_ascii_uppercase() } else { c };
                on_key_with(&stroke, keys, move |_| {
                    mp.query.update(|q| *q = format!("{q}{typed}").into());
                    if let Some(a) = mp.api.api::<CommandApi>() {
                        a.focus();
                    }
                });
            }
        }
    });
    effect(move || {
        if !cmd_focused.get()
            || rail_focused.get()
            || custom_focused.get()
            || foot_focused.get()
            || searching_now()
        {
            return;
        }
        if panes.get() {
            on_key_with("left", keys, move |_| {
                if let Some(k) = untracked(|| active.get()).map(|a| a.key) {
                    focus_tab(k);
                }
            });
        } else if pane_thinking_shown(mp) {
            for (key, by) in [("left", -1i32), ("right", 1)] {
                on_key_with(key, keys, move |_| step_effort(mp, by));
            }
        }
    });
    // cmdk's Home and End in the search: the first and the last row.
    effect(move || {
        if !cmd_focused.get()
            || rail_focused.get()
            || custom_focused.get()
            || foot_focused.get()
            || flat.get()
        {
            return;
        }
        for (key, last) in [("home", false), ("end", true)] {
            on_key_with(key, keys, move |_| {
                let rows = items.get_untracked();
                let mut usable = rows.iter().filter(|i| !i.disabled);
                let row = if last {
                    usable.next_back()
                } else {
                    usable.next()
                };
                if let (Some(row), Some(a)) = (row, mp.api.api::<CommandApi>()) {
                    a.highlight(row.id.to_string());
                }
            });
        }
    });
    let said = text(move || mp.said.get())
        .accessibility_live_region(|| LiveRegion::Polite)
        .absolute()
        .w(px(1.0))
        .h(px(1.0))
        .overflow_hidden()
        .opacity(0.0);
    let on_main = move || mp.page.with(|p| *p == Page::Main);
    let lists = move || mp.page.with(|p| p.lists() || matches!(p, Page::Group(..)));
    let main = view()
        .flex_col()
        .min_w_0()
        .min_h_0()
        .flex_1()
        // Turned away from (a purposes or scopes page), kept: its list's
        // place and highlight come back with it.
        .style_with(move |s| if lists() { s } else { s.hidden() })
        // A desktop page of further groups: Back and its title.
        .child(when(
            move || !mp.touch && mp.page.with(|p| matches!(p, Page::Groups(_))),
            move || {
                page_header(mp, move || {
                    mp.sub_page().map(|s| s.label).unwrap_or_default()
                })
            },
        ))
        // The app's, over the search and the list (agentui's `header`).
        .child(dynamic(move || {
            if !on_main() {
                return None;
            }
            p.header.get().map(|r| {
                view()
                    .test_id("model-picker:header")
                    .border_b_1()
                    .border_color(color::border())
                    .child(r.render("header", "header".into()))
            })
        }))
        .child(
            view()
                .style_with(move |s| if on_main() { s } else { s.hidden() })
                .child(gone),
        )
        .child(when(
            move || mp.touch && on_main() && !p.scopes.with(Vec::is_empty),
            move || touch_scope_row(mp),
        ))
        .child(when(
            move || mp.group_page().is_some(),
            move || touch_group_top(mp),
        ))
        .child(
            view()
                .element_ref(&within)
                .relative()
                .flex_col()
                // The list's rows hear a pointer's move first: a highlight
                // it moved is the pointer's (agentui's
                // `onPointerMoveCapture`).
                .on_mouse_move(move |_: &MouseEvent| {
                    if mp.fresh.with(|f| *f) {
                        mp.browsed.set(None);
                    }
                })
                .child(rail)
                // Keep Command mounted across page changes so its search
                // keeps focus. Only the grouped layout exposes a tab panel.
                .child(
                    view()
                        .test_id("model-picker:command")
                        .element_ref(&pane_ref)
                        .role(move || {
                            if panes.get() {
                                AccessibilityRole::TabPanel
                            } else {
                                AccessibilityRole::None
                            }
                        })
                        .optional_label(move || {
                            if !panes.get() {
                                None
                            } else if searching_now() {
                                Some(mp.labels().search)
                            } else {
                                active.get().map(|a| a.full_name())
                            }
                        })
                        .flex_col()
                        .min_h_0()
                        .child(command),
                ),
        )
        // A touch-first screen's group cards, in place of the rail: they
        // scroll under the search, which stays (agentui's sticky search),
        // under the places and Auto (the empty list's margin).
        .child(when(
            move || mp.cards(),
            move || {
                Interactive::test_id(scroll(), "model-picker:popup:body")
                    .flex_1()
                    .min_h_0()
                    .child(touch_groups(mp))
            },
        ))
        .child(foot)
        .child(said);
    view()
        .flex_row()
        // As tall as the page lets it: a touch page's cards scroll in it.
        .flex_1()
        .min_h_0()
        .child(when(
            move || !mp.touch && on_main() && !p.scopes.with(Vec::is_empty),
            move || scope_rail(mp),
        ))
        .child(main)
        .child(dynamic(move || {
            let page = mp.page.get();
            let title = move || -> SharedString {
                match mp.page.get() {
                    Page::Purpose(id) => {
                        mp.p.purposes
                            .with(|ps| ps.iter().find(|x| x.id == id).map(|x| x.label.clone()))
                            .unwrap_or_default()
                    }
                    Page::Scopes => mp.labels().scope,
                    _ => mp.labels().purposes,
                }
            };
            let body = match page {
                Page::Purposes => purposes_page(mp).into_element(),
                Page::Purpose(id) => purpose_page(mp, id).into_element(),
                Page::Scopes => scopes_page(mp).into_element(),
                _ => return None,
            };
            Some(
                view()
                    .test_id(if matches!(mp.page.get_untracked(), Page::Scopes) {
                        "model-picker:scopes"
                    } else {
                        "model-picker:purposes"
                    })
                    .flex_col()
                    .min_w_0()
                    .flex_1()
                    .child((!mp.touch).then(|| page_header(mp, title)))
                    .child(body),
            )
        }))
}

/// agentui's `ScopeRail`: the scopes' tabs at the popup's start, each its
/// icon (the app's), its name a tooltip's; ↑↓ Home End choose.
fn scope_rail(mp: Mp) -> impl IntoElement {
    let p = mp.p;
    let me = element_ref();
    let focused = signal(false);
    me.on_focus_in(move || focused.set(true));
    me.on_focus_out(move || focused.set(false));
    let refs: Stored<Vec<(SharedString, ElementRef)>> = stored(Vec::new());
    effect(move || {
        if !focused.get() {
            return;
        }
        let scopes = p.scopes.get();
        let at = mp
            .scope()
            .and_then(|s| scopes.iter().position(|x| x.id == s))
            .unwrap_or(0);
        let last = scopes.len().saturating_sub(1);
        for (key, to) in [
            ("up", at.saturating_sub(1)),
            ("down", (at + 1).min(last)),
            ("home", 0),
            ("end", last),
        ] {
            let Some(id) = scopes.get(to).map(|s| s.id.clone()) else {
                continue;
            };
            on_key_with(
                key,
                KeyOptions {
                    repeat: true,
                    over_focused: nsh_core::keymap::OverFocused::Always,
                    ..Default::default()
                },
                move |_| {
                    mp.choose_scope(&id);
                    if let Some(r) =
                        refs.with(|r| r.iter().find(|(k, _)| *k == id).map(|(_, r)| *r))
                    {
                        r.focus();
                    }
                },
            );
        }
    });
    view()
        .element_ref(&me)
        .role(AccessibilityRole::Tablist)
        .optional_label(move || Some(mp.labels().scope))
        .w_12()
        .flex_shrink_0()
        .flex_col()
        .items_center()
        .gap_1()
        .py_1()
        .border_r_1()
        .border_color(color::border())
        .overflow_hidden()
        .child(each(
            move || p.scopes.get(),
            |s: &ModelScope| s.id.clone(),
            move |s: ReadSignal<ModelScope>, _| {
                let id = untracked(|| s.with(|s| s.id.clone()));
                let r = element_ref();
                refs.with(|v| v.push((id.clone(), r)));
                let (i1, i2, i3) = (id.clone(), id.clone(), id.clone());
                let chosen = computed(move || mp.scope().as_ref() == Some(&i1));
                view()
                    .element_ref(&r)
                    .role(AccessibilityRole::Tab)
                    .optional_label(move || Some(s.with(|s| s.label.clone())))
                    .accessibility_state(move || AccessibilityState {
                        selected: chosen.get(),
                        ..AccessibilityState::default()
                    })
                    .focusable(move || chosen.get())
                    .focus_visible(crate::style::focus_ring_only)
                    // A pressed tab takes the focus (a button's click in a
                    // browser), its keys then the rail's. Defer until after
                    // `chosen` flips `focusable(true)` so native macOS accepts
                    // first responder.
                    .on_press(move || {
                        mp.choose_scope(&i2);
                        after_answer(move || r.focus());
                    })
                    .size_10()
                    .flex_shrink_0()
                    .items_center()
                    .justify_center()
                    .rounded(px(number::radius_lg()))
                    .app_class(Some(SharedString::from(
                        "hover:bg-muted hover:text-foreground",
                    )))
                    .style_with(move |st| {
                        if chosen.get() {
                            st.bg(color::muted()).text_color(color::foreground())
                        } else {
                            st.text_color(color::muted_foreground())
                        }
                    })
                    .child(dynamic(move || {
                        p.scope_icon
                            .get()
                            .map(|r| r.render(format!("scope:{i3}"), i3.clone()))
                    }))
            },
        ))
}

/// agentui's `EffortSlider` as the picker has it: its name, the slider with
/// a dot at each step, the step chosen, and a button back to the default;
/// a switch for a model that only turns thinking on or off.
fn picker_effort_slider(mp: Mp, model: Memo<Option<ModelOption>>) -> AnyElement {
    if mp.touch && !untracked(|| model.get()).is_some_and(|m| m.effort_toggle) {
        return effort_steps(mp, model).into_element();
    }
    effort_slider_row(mp, model).into_element()
}

fn effort_slider_row(mp: Mp, model: Memo<Option<ModelOption>>) -> impl IntoElement {
    let steps = computed(move || mp.thinking(model.get().as_ref()));
    let index = move || {
        steps.with(|(s, c)| {
            c.as_ref()
                .and_then(|c| s.iter().position(|x| x.value == c.value))
                .unwrap_or(0)
        })
    };
    let last = move || steps.with(|(s, _)| s.len().saturating_sub(1));
    let default = move || model.get().and_then(|m| m.default_effort);
    let fallback = move || {
        let d = default()?;
        steps.with(|(s, _)| s.iter().find(|x| x.value == d).cloned())
    };
    let choose = move |at: usize| {
        let next = steps.with(|(s, _)| s.get(at).cloned());
        if let Some(e) = next
            && Some(&e.value)
                != steps
                    .with(|(_, c)| c.as_ref().map(|c| c.value.clone()))
                    .as_ref()
        {
            mp.choose_effort(e.value);
        }
    };
    let toggle = move || model.get().is_some_and(|m| m.effort_toggle);
    let label = text(move || mp.labels().effort)
        .flex_shrink_0()
        .font_weight(FontWeight::MEDIUM)
        .style_with(|s| {
            s.text_size(px(number::text_2sm()))
                .line_height(LineHeight::Points(px(number::leading_2sm())))
                .text_color(color::foreground())
        });
    view()
        .test_id("model-effort:row")
        .px_4()
        .flex_row()
        .h_8()
        .items_center()
        .gap_3()
        .child(label)
        .child(
            when(toggle, move || {
                view().flex_1().flex_row().justify_end().child(
                    crate::ui::switch::switch()
                        .checked(move || Some(index() == 1))
                        .accessibility_label(move || Some(mp.labels().effort))
                        .on_checked_change(move |on: &bool| choose(if *on { 1 } else { 0 })),
                )
            })
            .otherwise(move || {
                view().relative().min_w_0().flex_1().child(
                    crate::ui::slider::slider()
                        .test_id("model-effort:track")
                        .min(0.0)
                        .max(move || last().max(1) as f64)
                        .step(1.0)
                        .value(move || Some(vec![index() as f64]))
                        .accessibility_label(move || {
                            let (s, c) = steps.get();
                            let name = c.map(|c| {
                                if Some(&c.value) == default().as_ref() {
                                    (mp.labels().effort_default)(c.label)
                                } else {
                                    c.label
                                }
                            });
                            let _ = s;
                            Some(
                                format!("{}: {}", mp.labels().effort, name.unwrap_or_default())
                                    .into(),
                            )
                        })
                        .on_value_change(move |v: &Vec<f64>| {
                            choose(v.first().copied().unwrap_or(0.0).round() as usize)
                        }),
                )
            }),
        )
        .child(when(
            move || !toggle(),
            move || {
                text(move || steps.get().1.map(|c| c.label).unwrap_or_default())
                    .min_w_12()
                    .flex_shrink_0()
                    .text_right()
                    .style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::subtle_foreground())
                    })
            },
        ))
        .child(
            view()
                .size_6()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .style_with(move |s| if toggle() { s.hidden() } else { s })
                .child(when(
                    move || {
                        fallback().is_some_and(|f| {
                            Some(f.value)
                                != steps.with(|(_, c)| c.as_ref().map(|c| c.value.clone()))
                        })
                    },
                    move || {
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconXs)
                            .accessibility_label(move || {
                                Some((mp.labels().effort_reset)(
                                    fallback().map(|f| f.label).unwrap_or_default(),
                                ))
                            })
                            .on_press(move || {
                                if let Some(f) = fallback() {
                                    mp.choose_effort(f.value);
                                }
                            })
                            .child(
                                glyph_stroked(|| IconName::ArrowTurnBackward, None, "2").size_4(),
                            )
                    },
                )),
        )
}

/// agentui's `Spinner` hidden from screen readers (`aria-hidden`).
fn spin() -> nsh_core::element::View {
    view()
        .size_4()
        .flex_shrink_0()
        .animate_spin()
        .accessible(false)
        .child(
            glyph_stroked(|| IconName::Loading03, None, "2")
                .w_full()
                .h_full(),
        )
}

/// The model the thinking is of: the one the keys are on, else the chosen.
fn slider_model_of(mp: Mp) -> Option<ModelOption> {
    mp.browsed
        .get()
        .and_then(|b| mp.model(&b))
        .or_else(|| mp.value().and_then(|v| mp.model(&v)))
}

/// The thinking shows: it can be chosen and the model has steps.
fn pane_thinking_shown(mp: Mp) -> bool {
    mp.p.chooses_effort.get() && {
        let (steps, current) = mp.thinking(slider_model_of(mp).as_ref());
        !steps.is_empty() && current.is_some()
    }
}

/// agentui's `customInput` field: another model's id, Return or its button
/// giving it (`CustomModel`); its keys its own (`focused` says so).
fn custom_field(mp: Mp, focused: Signal<bool>) -> impl IntoElement {
    // agentui's `submitTyped`: where it was typed, then Done (on a touch
    // page, with this id for the model), then the id.
    let submit = move || {
        let id: SharedString = mp.typed.get_untracked().trim().to_owned().into();
        if id.is_empty() {
            return;
        }
        let group = untracked(|| mp.custom_group(false));
        let (scope, place) = untracked(|| (mp.scope(), mp.place()));
        let page = mp.page.with_untracked(Page::of);
        mp.commit(false);
        mp.cx.emit(ModelPickerEvent::CustomModel {
            id,
            group,
            scope,
            place,
            page,
        });
    };
    view()
        .test_id("model-picker:custom")
        .border_t_1()
        .border_color(color::border())
        .p_1()
        .child(
            view()
                .h_8()
                .flex_row()
                .items_center()
                .rounded(px(number::radius_lg()))
                .border_1()
                .border_color(color::field())
                .focus_within(crate::style::focus_ring)
                .child(
                    nsh_core::element::input()
                        .value(move || mp.typed.get().to_string())
                        .placeholder(move || mp.labels().custom_input.to_string())
                        .optional_label(move || Some(mp.labels().custom_input))
                        .auto_correct(false)
                        .auto_capitalize(nsh_core::AutoCapitalize::None)
                        .on_change(move |v: &str| mp.typed.set(v.to_owned().into()))
                        .on_submit(move |_: &str| submit())
                        .on_focus(move || focused.set(true))
                        .on_blur(move || focused.set(false))
                        .flex_1()
                        .min_w_0()
                        .h_full()
                        .px_2()
                        .outline_none()
                        .style_with(|s| {
                            s.text_size(px(number::text_2sm()))
                                .line_height(LineHeight::Points(px(number::leading_2sm())))
                        }),
                )
                .child(
                    view().pr_1().child(
                        button()
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::IconXs)
                            .disabled(move || mp.typed.get().trim().is_empty())
                            .accessibility_label(move || {
                                Some((mp.labels().custom)(
                                    mp.typed.get().trim().to_owned().into(),
                                ))
                            })
                            .on_press(submit)
                            .child(glyph_stroked(|| IconName::PlusSign, None, "2").size_4()),
                    ),
                ),
        )
}

/// agentui's `stepEffort`: a step less or more thinking (off and on for a
/// switch), said.
fn step_effort(mp: Mp, by: i32) {
    let model = untracked(|| slider_model_of(mp));
    let (steps, current) = untracked(|| mp.thinking(model.as_ref()));
    let Some(current) = current else { return };
    let at = steps
        .iter()
        .position(|s| s.value == current.value)
        .unwrap_or(0) as i32;
    let next = if model.as_ref().is_some_and(|m| m.effort_toggle) {
        steps.get(if by > 0 { 1 } else { 0 })
    } else {
        steps.get((at + by).clamp(0, steps.len() as i32 - 1) as usize)
    };
    let Some(next) = next.cloned() else { return };
    if next.value == current.value {
        return;
    }
    mp.said
        .set(format!("{}: {}", untracked(|| mp.labels().effort), next.label).into());
    mp.choose_effort(next.value);
}

/// A row's chevron to a page (agentui's `ArrowRight01Icon`, muted).
fn chevron() -> impl IntoElement {
    glyph_stroked(
        || IconName::ArrowRight01,
        Some(crate::ui::icon::IconTone::Muted),
        "2",
    )
    .size_4()
}

/// agentui's `Detail` at a row's end: small, faint, cut first.
fn detail_text(words: impl Fn() -> SharedString + 'static) -> impl IntoElement {
    text(words)
        .number_of_lines(1)
        .app_class(Some(SharedString::from(DETAIL)))
}

/// agentui's `PageHeader` (a desktop page's): a back arrow and its title,
/// a hairline under them.
fn page_header(mp: Mp, title: impl Fn() -> SharedString + 'static) -> impl IntoElement {
    view()
        .test_id("model-picker:page-header")
        .flex_row()
        .h_8()
        .flex_shrink_0()
        .items_center()
        .gap_1()
        .px_1()
        .border_b_1()
        .border_color(color::border())
        .child(
            button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::IconXs)
                .accessibility_label(move || Some(mp.labels().back))
                .on_press(move || mp.back())
                .child(
                    glyph_stroked(
                        || IconName::ArrowLeft01,
                        Some(crate::ui::icon::IconTone::Muted),
                        "2",
                    )
                    .size_4(),
                ),
        )
        .child(
            text(title)
                .min_w_0()
                .number_of_lines(1)
                .font_weight(FontWeight::MEDIUM)
                .style_with(|s| {
                    s.text_size(px(number::text_2sm()))
                        .line_height(LineHeight::Points(px(number::leading_2sm())))
                }),
        )
}

/// A touch-first screen's nav bar (agentui's `touchHeader`): Cancel (Back
/// past the main page), the page's title, and Done.
fn touch_header(mp: Mp) -> impl IntoElement {
    use super::cover_page::{cover_page_action, cover_page_header, cover_page_title};
    let title = move || -> SharedString {
        let labels = mp.labels();
        match mp.page.get() {
            Page::Group(key, _) => mp
                .all_entries()
                .into_iter()
                .find(|e| e.key == key)
                .map(|e| e.label)
                .unwrap_or(labels.title),
            Page::Scopes => labels.scope,
            Page::Purposes => labels.purposes,
            Page::Purpose(id) => {
                mp.p.purposes
                    .with(|ps| ps.iter().find(|x| x.id == id).map(|x| x.label.clone()))
                    .unwrap_or(labels.title)
            }
            _ => mp.sub_page().map(|s| s.label).unwrap_or(labels.title),
        }
    };
    let main = move || mp.page.with(|p| *p == Page::Main);
    cover_page_header()
        .test_id(Some("model-picker:nav".into()))
        .child(
            cover_page_action().start(true).child(
                button()
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .on_press(move || {
                        if main() {
                            mp.close(reason::CLOSE_PRESS);
                        } else {
                            mp.back();
                        }
                    })
                    .child(when(
                        move || !main(),
                        || glyph_stroked(|| IconName::ArrowLeft01, None, "2").size_4(),
                    ))
                    .child(text(move || {
                        let l = mp.labels();
                        if main() { l.cancel } else { l.back }
                    })),
            ),
        )
        .child(cover_page_title().text(title))
        .child(
            cover_page_action().child(
                button()
                    .size(ButtonSize::Sm)
                    .on_press(move || mp.commit(true))
                    .child(text(move || mp.labels().done)),
            ),
        )
}

/// A touch-first screen's scope row (agentui's `scopeRow`): its name, the
/// shown scope, a chevron to their page.
fn touch_scope_row(mp: Mp) -> impl IntoElement {
    let shown = move || {
        let at = mp.scope();
        mp.p.scopes
            .with(|s| s.iter().find(|x| Some(&x.id) == at.as_ref()).cloned())
    };
    view()
        .border_b_1()
        .border_color(color::border())
        .p_1()
        .child(
            composer_select_row(view())
                .test_id("model-picker:scope")
                .role(AccessibilityRole::Button)
                .focusable(true)
                .min_h_11()
                .optional_label(move || {
                    Some(
                        format!(
                            "{} {}",
                            mp.labels().scope,
                            shown().map(|s| s.label).unwrap_or_default()
                        )
                        .into(),
                    )
                })
                .on_press(move || mp.go(Page::Scopes))
                .child(
                    text(move || mp.labels().scope)
                        .flex_shrink_0()
                        .style_with(|s| s.text_color(color::muted_foreground())),
                )
                .child(
                    view()
                        .flex_1()
                        .justify_end()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .min_w_0()
                        .child(dynamic(move || {
                            let id = shown()?.id;
                            mp.p.scope_icon
                                .get()
                                .map(|r| r.render(format!("scope-row:{id}"), id))
                        }))
                        .child(
                            text(move || shown().map(|s| s.label).unwrap_or_default())
                                .min_w_0()
                                .number_of_lines(1),
                        ),
                )
                .child(chevron()),
        )
}

/// A touch-first screen's groups (agentui's `touchGroups`): each section's
/// in a card, a row a group opening its own page.
fn touch_groups(mp: Mp) -> impl IntoElement {
    let p = mp.p;
    view()
        .test_id("model-picker:groups")
        .flex_col()
        .gap_4()
        .py_3()
        .child(each(
            move || mp.runs(),
            |r: &Run| r.key.clone(),
            move |r: ReadSignal<Run>, _| {
                let section = untracked(|| r.with(|r| r.section.clone()));
                let s2 = section.clone();
                let open = move || s2.as_ref().is_none_or(|s| mp.section_open(s));
                view()
                    .role(AccessibilityRole::Group)
                    .optional_label(move || {
                        Some(
                            r.with(|r| r.section.clone())
                                .unwrap_or_else(|| mp.labels().groups),
                        )
                    })
                    .flex_col()
                    .gap_1()
                    .child(section.clone().map(|sec| {
                        let s3 = sec.clone();
                        let folds = untracked(|| p.folds.get());
                        view()
                            .mx_4()
                            .h_8()
                            .px_1()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .accessible(folds)
                            .role(if folds {
                                AccessibilityRole::Button
                            } else {
                                AccessibilityRole::None
                            })
                            .focusable(folds)
                            .optional_label(move || {
                                let n = r.with(|r| r.entries.len()) as f64;
                                Some(if mp.section_open(&s3) {
                                    s3.clone()
                                } else {
                                    format!("{s3} {}", (mp.labels().section_groups)(n)).into()
                                })
                            })
                            .on_press({
                                let s4 = sec.clone();
                                move || {
                                    if untracked(|| p.folds.get()) {
                                        let open = mp.section_open(&s4);
                                        mp.cx.emit(ModelPickerEvent::SectionOpenChange(
                                            s4.clone(),
                                            !open,
                                        ));
                                    }
                                }
                            })
                            .style_with(|s| {
                                s.text_size(px(number::text_2sm()))
                                    .line_height(LineHeight::Points(px(number::leading_2sm())))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(color::foreground())
                            })
                            .child(untracked(|| p.section_icon.get()).map(|rd| {
                                view()
                                    .flex_shrink_0()
                                    .child(rd.render(format!("touch-section:{sec}"), sec.clone()))
                            }))
                            .child(text(sec.clone()).min_w_0().flex_1().number_of_lines(1))
                    }))
                    .child(when(open, move || {
                        view()
                            .mx_4()
                            .flex_col()
                            .overflow_hidden()
                            .border_1()
                            .border_color(color::border())
                            .rounded(px(number::radius_xl()))
                            .child(each(
                                move || r.with(|r| r.entries.clone()),
                                |e: &Entry| e.key.clone(),
                                move |e: ReadSignal<Entry>, i| {
                                    let e = untracked(|| e.get());
                                    let key = e.key.clone();
                                    let id = e.id.clone();
                                    let recent = e.recent;
                                    let entry = e.clone();
                                    let holds = move || {
                                        if recent {
                                            return None;
                                        }
                                        let v = mp.value()?;
                                        mp.with_models(&entry, |ms| {
                                            ms.iter().find(|m| m.id == v).map(|m| m.label.clone())
                                        })
                                    };
                                    let end = (!recent)
                                        .then(|| {
                                            p.group_label_end.get().map(|rd| {
                                                rd.render(format!("card-end:{id}"), id.clone())
                                            })
                                        })
                                        .flatten();
                                    let has_end = end.is_some();
                                    view()
                                        .role(AccessibilityRole::Button)
                                        .focusable(true)
                                        .optional_label(Some(e.label.clone()))
                                        .on_press(move || {
                                            let from = Rc::new(mp.page.get_untracked());
                                            mp.rail_choice.set(Some(key.clone()));
                                            mp.go(Page::Group(key.clone(), from));
                                        })
                                        .style_with(move |s| {
                                            if i.get() > 0 {
                                                s.border_t_1().border_color(color::border())
                                            } else {
                                                s
                                            }
                                        })
                                        .flex_row()
                                        .min_h_11()
                                        .w_full()
                                        .items_center()
                                        .gap_3()
                                        .px_3()
                                        .app_class(Some(SharedString::from(
                                            "active:bg-muted focus-visible:bg-muted",
                                        )))
                                        .child(
                                            (!recent)
                                                .then(|| {
                                                    p.group_icon.get().map(|rd| {
                                                        rd.render(
                                                            format!("card-icon:{id}"),
                                                            id.clone(),
                                                        )
                                                    })
                                                })
                                                .flatten()
                                                .map(|i| view().flex_shrink_0().child(i)),
                                        )
                                        .child(recent.then(|| {
                                            glyph_stroked(|| IconName::Clock01, None, "2").size_4()
                                        }))
                                        .child(
                                            text(e.label.clone())
                                                .flex_shrink_0()
                                                .number_of_lines(1),
                                        )
                                        .child(
                                            view()
                                                .flex_1()
                                                .justify_end()
                                                .flex_row()
                                                .items_center()
                                                .gap_1()
                                                .min_w_0()
                                                .style_with(|s| {
                                                    s.text_size(px(number::text_2sm()))
                                                        .line_height(LineHeight::Points(px(
                                                            number::leading_2sm(),
                                                        )))
                                                        .text_color(color::muted_foreground())
                                                })
                                                .child(end)
                                                .child(dynamic(move || {
                                                    let h = holds.clone()()?;
                                                    Some(
                                                        view()
                                                            .flex_row()
                                                            .gap_1()
                                                            .min_w_0()
                                                            .child(has_end.then(|| {
                                                                text("·").accessible(false)
                                                            }))
                                                            .child(
                                                                text(h)
                                                                    .min_w_0()
                                                                    .number_of_lines(1),
                                                            ),
                                                    )
                                                })),
                                        )
                                        .child(chevron())
                                },
                            ))
                    }))
            },
        ))
}

/// A touch-first screen's group page top (agentui's `groupPage`): the
/// app's line under its title and its header as a card.
fn touch_group_top(mp: Mp) -> impl IntoElement {
    let p = mp.p;
    let id = move || match mp.page.get() {
        Page::Group(key, _) => mp
            .all_entries()
            .into_iter()
            .find(|e| e.key == key && !e.recent)
            .map(|e| e.id),
        _ => None,
    };
    view()
        .flex_col()
        .gap_3()
        .pt_3()
        .child(dynamic(move || {
            let id = id()?;
            let r = p.group_subtitle.get()?;
            Some(
                view()
                    .px_4()
                    .style_with(|s| {
                        s.text_size(px(number::text_2sm()))
                            .line_height(LineHeight::Points(px(number::leading_2sm())))
                            .text_color(color::muted_foreground())
                    })
                    .child(r.render(format!("subtitle:{id}"), id)),
            )
        }))
        .child(dynamic(move || {
            let id = id()?;
            let r = p.group_header.get()?;
            Some(
                view()
                    .mx_4()
                    .p_3()
                    .border_1()
                    .border_color(color::border())
                    .rounded(px(number::radius_xl()))
                    .child(r.render(format!("card-header:{id}"), id)),
            )
        }))
}

/// A touch-first screen's page of scopes (agentui's `scopes` page): the
/// app's line, then the scopes, one chosen; a choice goes back.
fn scopes_page(mp: Mp) -> impl IntoElement {
    use super::composer_select::{composer_select_item, composer_select_list};
    let p = mp.p;
    view()
        .flex_col()
        .child(dynamic(move || {
            p.scopes_subtitle.get().map(|r| {
                view()
                    .px_3()
                    .pt_3()
                    .style_with(|s| {
                        s.text_size(px(number::text_2sm()))
                            .line_height(LineHeight::Points(px(number::leading_2sm())))
                            .text_color(color::muted_foreground())
                    })
                    .child(r.render("scopes-subtitle", "scopes-subtitle".into()))
            })
        }))
        .child(
            composer_select_list()
                .own_value(true)
                .value(move || mp.scope())
                .accessibility_label(move || Some(mp.labels().scope))
                .on_value_change(move |v: &SharedString| {
                    mp.choose_scope(v);
                    mp.back();
                })
                .child(each(
                    move || p.scopes.get(),
                    |s: &ModelScope| s.id.clone(),
                    move |s: ReadSignal<ModelScope>, _| {
                        composer_select_item()
                            .value(move || s.get().id)
                            .text(move || Some(s.get().label))
                            .icon(dynamic(move || {
                                let id = s.get().id;
                                p.scope_icon
                                    .get()
                                    .map(|r| r.render(format!("scope-item:{id}"), id))
                            }))
                    },
                )),
        )
}

/// agentui's purposes page: a row each (its mark, name, model, a chevron),
/// ↑↓ among them, → into one, ← back; a line about them.
fn purposes_page(mp: Mp) -> impl IntoElement {
    let p = mp.p;
    let refs: Stored<Vec<ElementRef>> = stored(Vec::new());
    let list = element_ref();
    let focused = signal(false);
    list.on_focus_in(move || focused.set(true));
    list.on_focus_out(move || focused.set(false));
    // Focus on the first row on entering.
    after_answer(move || {
        if let Some(r) = refs.with(|r| r.first().copied()) {
            r.focus();
        }
    });
    let at = signal(0usize);
    effect(move || {
        if !focused.get() {
            return;
        }
        let n = refs.with(|r| r.len());
        let i = at.get();
        let keys = KeyOptions {
            repeat: true,
            over_focused: nsh_core::keymap::OverFocused::Always,
            ..Default::default()
        };
        for (key, to) in [
            ("up", i.saturating_sub(1)),
            ("down", (i + 1).min(n.saturating_sub(1))),
            ("home", 0),
            ("end", n.saturating_sub(1)),
        ] {
            on_key_with(key, keys, move |_| {
                if let Some(r) = refs.with(|r| r.get(to).copied()) {
                    r.focus();
                }
            });
        }
        on_key_with("right", keys, move |_| {
            if let Some(id) = p.purposes.with(|ps| ps.get(i).map(|x| x.id.clone())) {
                mp.go(Page::Purpose(id));
            }
        });
        on_key_with("left", keys, move |_| mp.back());
    });
    view()
        .flex_col()
        .child(
            view()
                .element_ref(&list)
                .optional_label(move || Some(mp.labels().purposes))
                .flex_col()
                .px_2()
                .py_1()
                .child(each(
                    move || p.purposes.get(),
                    |x: &ModelPurpose| x.id.clone(),
                    move |x: ReadSignal<ModelPurpose>, i| {
                        let me = element_ref();
                        refs.with(|r| r.push(me));
                        let model = move || {
                            x.with(|x| {
                                x.models
                                    .iter()
                                    .find(|m| Some(&m.id) == x.value.as_ref())
                                    .map(|m| m.label.clone())
                            })
                            .unwrap_or_else(|| mp.labels().purpose_not_set)
                        };
                        composer_select_row(view())
                            .element_ref(&me)
                            .role(AccessibilityRole::Button)
                            .focusable(true)
                            .on_focus(move || at.set(i.get_untracked()))
                            .optional_label(move || {
                                Some(format!("{} {}", x.with(|x| x.label.clone()), model()).into())
                            })
                            .on_press(move || mp.go(Page::Purpose(x.with(|x| x.id.clone()))))
                            .app_class(Some(SharedString::from("focus:bg-muted")))
                            .child(dynamic(move || {
                                let id = x.with(|x| x.id.clone());
                                p.purpose_icon
                                    .get()
                                    .map(|r| r.render(format!("purpose-icon:{id}"), id))
                            }))
                            .child(
                                text(move || x.with(|x| x.label.clone()))
                                    .min_w_0()
                                    .number_of_lines(1),
                            )
                            .child(detail_text(model))
                            .child(chevron())
                    },
                )),
        )
        .child(dynamic(move || {
            mp.labels().purposes_note.map(|n| {
                text(n).px_4().pt_1().pb_3().style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::subtle_foreground())
                })
            })
        }))
}

/// agentui's purpose page: its models (a list of its own: choosing stays
/// on the page), else the app's next step; its settings for the
/// conversation; its note.
fn purpose_page(mp: Mp, id: SharedString) -> impl IntoElement {
    use super::composer_select::{composer_select_item, composer_select_list};
    let p = mp.p;
    let id2 = id.clone();
    let purpose = computed(move || {
        p.purposes
            .with(|ps| ps.iter().find(|x| x.id == id2).cloned())
    });
    if let Some(s) = mp.select.with(|s| *s) {
        s.focus_list();
    }
    let has_models = move || purpose.with(|x| x.as_ref().is_some_and(|x| !x.models.is_empty()));
    let small = |s: StyleRefinement| {
        s.text_size(px(number::text_xs()))
            .line_height(LineHeight::Points(px(number::leading_xs())))
            .text_color(color::subtle_foreground())
    };
    view()
        .flex_col()
        .child(when(
            move || !has_models(),
            move || {
                let id = untracked(|| purpose.get())
                    .map(|x| x.id)
                    .unwrap_or_default();
                view()
                    .test_id("model-picker:purpose-empty")
                    .flex_col()
                    .items_center()
                    .gap_3()
                    .p_4()
                    .child(
                        text(move || mp.labels().purpose_empty)
                            .text_center()
                            .style_with(|s| {
                                s.text_size(px(number::text_sm()))
                                    .line_height(LineHeight::Points(px(number::leading_sm())))
                                    .text_color(color::muted_foreground())
                            }),
                    )
                    .child(
                        untracked(|| p.purpose_empty.get())
                            .map(|r| r.render(format!("purpose-empty:{id}"), id.clone())),
                    )
            },
        ))
        .child(when(has_models, move || {
            composer_select_list()
                .own_value(true)
                .value(move || purpose.with(|x| x.as_ref().and_then(|x| x.value.clone())))
                .accessibility_label(move || purpose.with(|x| x.as_ref().map(|x| x.label.clone())))
                .on_value_change(move |v: &SharedString| {
                    if let Some(x) = purpose.get_untracked() {
                        mp.cx.emit(ModelPickerEvent::PurposeChange(x.id, v.clone()));
                    }
                })
                .child(each(
                    move || {
                        purpose.with(|x| x.as_ref().map(|x| x.models.clone()).unwrap_or_default())
                    },
                    |m: &ModelOption| m.id.clone(),
                    move |m: ReadSignal<ModelOption>, _| {
                        composer_select_item()
                            .value(move || m.get().id)
                            .text(move || Some(m.get().label))
                            .detail(move || m.get().detail)
                            .disabled(move || m.get().disabled)
                    },
                ))
        }))
        .child(when(
            move || purpose.with(|x| x.as_ref().is_some_and(|x| !x.settings.is_empty())),
            move || {
                view()
                    .role(AccessibilityRole::Group)
                    .optional_label(move || Some(mp.labels().conversation))
                    .border_t_1()
                    .border_color(color::border())
                    .p_1()
                    .child(
                        text(move || mp.labels().conversation)
                            .accessible(false)
                            .h_6()
                            .px_2()
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(|s| {
                                s.text_size(px(number::text_2xs()))
                                    .line_height(LineHeight::Points(px(24.0)))
                                    .text_color(color::subtle_foreground())
                            }),
                    )
                    .child(each(
                        move || {
                            purpose.with(|x| {
                                x.as_ref().map(|x| x.settings.clone()).unwrap_or_default()
                            })
                        },
                        |s: &ModelSetting| s.id.clone(),
                        move |s: ReadSignal<ModelSetting>, _| purpose_setting(mp, purpose, s),
                    ))
            },
        ))
        .child(dynamic(move || {
            purpose
                .get()
                .and_then(|x| x.note)
                .map(|n| text(n).px_4().pt_1().pb_3().style_with(small))
        }))
}

/// agentui's `PurposeSetting`: a row naming the setting and its choice,
/// opening a select of its options (each with its hint).
fn purpose_setting(
    mp: Mp,
    purpose: Memo<Option<ModelPurpose>>,
    s: ReadSignal<ModelSetting>,
) -> impl IntoElement {
    let items = move || {
        s.with(|s| {
            s.options
                .iter()
                .map(|o| nsh_base::SelectItem::new(o.value.clone(), o.label.clone()))
                .collect::<Vec<_>>()
        })
    };
    let hint_of = move |value: &SharedString| {
        s.with_untracked(|s| {
            s.options
                .iter()
                .find(|o| &o.value == value)
                .and_then(|o| o.hint.clone())
        })
    };
    let chosen = move || {
        s.with(|s| {
            s.options
                .iter()
                .find(|o| o.value == s.value)
                .map(|o| o.label.clone())
                .unwrap_or_else(|| s.value.clone())
        })
    };
    nsh_base::select()
        .items(items)
        .value(move || nsh_base::SelectValue::Controlled(Some(s.with(|s| s.value.clone()))))
        .accessibility_label(move || Some(s.with(|s| s.label.clone())))
        .cover(Some(false))
        .offset(px(4.0))
        .popup_class(Some(SharedString::from(SELECT_POPUP_CLASS)))
        .list_class(Some(SharedString::from("p-1")))
        .item_class(Some(SharedString::from(SELECT_ITEM_CLASS)))
        .render_item(move |e: &nsh_base::SelectEntry| {
            view()
                .flex_row()
                .gap_2()
                .child(text(e.title.clone()))
                .child(
                    hint_of(&e.value)
                        .map(|h| text(h).style_with(|s| s.text_color(color::muted_foreground()))),
                )
        })
        .trigger(
            composer_select_row(view())
                .test_id("model-picker:setting")
                .child(
                    text(move || s.with(|s| s.label.clone()))
                        .min_w_0()
                        .flex_1()
                        .number_of_lines(1),
                )
                .child(text(chosen).flex_shrink_0().style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::foreground())
                }))
                .child(
                    glyph_stroked(
                        || IconName::ArrowDown01,
                        Some(crate::ui::icon::IconTone::Muted),
                        "2",
                    )
                    .size_3(),
                ),
        )
        .on_change(move |v: &Option<SharedString>| {
            if let (Some(v), Some(x)) = (v, purpose.get_untracked()) {
                let setting = s.with_untracked(|s| s.id.clone());
                mp.cx.emit(ModelPickerEvent::PurposeSettingChange(
                    x.id,
                    setting,
                    v.clone(),
                ));
            }
        })
}

/// The foot's rows to further pages (agentui's purposes row and `pages`
/// rows): a chevron each.
fn page_rows(mp: Mp) -> impl IntoElement {
    let p = mp.p;
    let set = move || {
        p.purposes
            .with(|ps| ps.iter().filter(|x| x.value.is_some()).count()) as f64
    };
    view()
        .px_2()
        .flex_col()
        .child(when(
            move || !p.purposes.with(Vec::is_empty),
            move || {
                composer_select_row(view())
                    .test_id("model-picker:purposes-row")
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .optional_label(move || Some(mp.labels().purposes))
                    .on_press(move || mp.go(Page::Purposes))
                    .child(glyph_stroked(|| IconName::Image01, None, "2").size_4())
                    .child(
                        text(move || mp.labels().purposes)
                            .min_w_0()
                            .number_of_lines(1),
                    )
                    .child(detail_text(move || (mp.labels().purposes_set)(set())))
                    .child(chevron())
            },
        ))
        .child(each(
            move || p.pages.get(),
            |x: &ModelPickerPage| x.id.clone(),
            move |x: ReadSignal<ModelPickerPage>, _| {
                composer_select_row(view())
                    .role(AccessibilityRole::Button)
                    .focusable(true)
                    .optional_label(move || Some(x.with(|x| x.label.clone())))
                    .on_press(move || mp.go(Page::Groups(x.with(|x| x.id.clone()))))
                    .child(dynamic(move || {
                        let id = x.with(|x| x.id.clone());
                        p.page_icon
                            .get()
                            .map(|r| r.render(format!("page-icon:{id}"), id))
                    }))
                    .child(
                        text(move || x.with(|x| x.label.clone()))
                            .min_w_0()
                            .number_of_lines(1),
                    )
                    .child(detail_text(move || {
                        x.with(|x| x.detail.clone()).unwrap_or_default()
                    }))
                    .child(chevron())
            },
        ))
}

/// agentui's `EffortSlider` with `steps` (a touch-first screen's): its name
/// over a row of its steps, each as wide, the chosen one raised; radios.
fn effort_steps(mp: Mp, model: Memo<Option<ModelOption>>) -> impl IntoElement {
    let steps = computed(move || mp.thinking(model.get().as_ref()));
    let default = move || model.get().and_then(|m| m.default_effort);
    view()
        .px_4()
        .py_1()
        .flex_col()
        .gap_2()
        .child(
            view().h_7().flex_row().items_center().child(
                text(move || mp.labels().effort)
                    .font_weight(FontWeight::MEDIUM)
                    .style_with(|s| {
                        s.text_size(px(number::text_2sm()))
                            .line_height(LineHeight::Points(px(number::leading_2sm())))
                            .text_color(color::foreground())
                    }),
            ),
        )
        .child(
            view()
                .role(AccessibilityRole::Radiogroup)
                .optional_label(move || Some(mp.labels().effort))
                .flex_row()
                .gap_1()
                .p_1()
                .rounded(px(number::radius_lg()))
                .bg(color::muted())
                .child(each(
                    move || steps.with(|(s, _)| s.clone()),
                    |e: &ModelEffort| e.value.clone(),
                    move |e: ReadSignal<ModelEffort>, _| {
                        let checked = computed(move || {
                            steps.with(|(_, c)| c.as_ref().map(|c| c.value.clone()))
                                == Some(e.with(|e| e.value.clone()))
                        });
                        view()
                            .role(AccessibilityRole::Radio)
                            .focusable(move || checked.get())
                            .optional_label(move || {
                                let (v, l) = e.with(|e| (e.value.clone(), e.label.clone()));
                                Some(if default() == Some(v) {
                                    (mp.labels().effort_default)(l)
                                } else {
                                    l
                                })
                            })
                            .accessibility_state(move || AccessibilityState {
                                checked: Some(if checked.get() {
                                    nsh_core::Checked::True
                                } else {
                                    nsh_core::Checked::False
                                }),
                                ..AccessibilityState::default()
                            })
                            .on_press(move || {
                                if !checked.get_untracked() {
                                    mp.choose_effort(e.with_untracked(|e| e.value.clone()));
                                }
                            })
                            .flex_1()
                            .min_w_0()
                            .h_9()
                            .items_center()
                            .justify_center()
                            .px_2()
                            .rounded(px(number::radius_md()))
                            .style_with(move |s| {
                                let s = s
                                    .text_size(px(number::text_2sm()))
                                    .line_height(LineHeight::Points(px(number::leading_2sm())));
                                if checked.get() {
                                    s.bg(color::background())
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(color::foreground())
                                        .shadow_sm()
                                } else {
                                    s.text_color(color::muted_foreground())
                                }
                            })
                            .child(text(move || e.with(|e| e.label.clone())).number_of_lines(1))
                    },
                )),
        )
}

/// The props of standalone [`EffortSlider`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct EffortSliderProps {
    /// Available effort levels in order.
    #[prop(default)]
    pub efforts: Prop<Vec<ModelEffort>>,
    /// Currently selected effort value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Model default effort value; shows a reset action when `value` differs.
    pub default_value: Prop<Option<SharedString>>,
    /// Control label (default `"Thinking"`).
    #[prop(default = "Thinking".into())]
    pub label: Prop<SharedString>,
    /// Render a two-state switch instead of a slider.
    #[prop(default)]
    pub toggle: Prop<bool>,
    /// Render touch-sized horizontal radio steps instead of a slider.
    #[prop(default)]
    pub steps: Prop<bool>,
    /// Optional helper note under the control.
    pub note: Prop<Option<SharedString>>,
    /// Optional warning text under the control.
    pub warning: Prop<Option<SharedString>>,
    /// Pre-formatted accessible default phrase (TSX `formatDefault(current)`).
    pub default_label: Prop<Option<SharedString>>,
    /// Pre-formatted reset button label (TSX `formatReset(defaultName)`).
    pub reset_label: Prop<Option<SharedString>>,
}

/// The events of standalone [`EffortSlider`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EffortSliderEvent {
    /// Effort level changed (`onValueChange`).
    #[args(value)]
    ValueChange(SharedString),
}

/// Standalone named effort control (agentui's `EffortSlider`), supporting a
/// continuous stepped slider, a two-step switch (`toggle`), touch-sized radio
/// choices (`steps`), a reset-to-default action, and optional note/warning text.
#[component]
pub fn EffortSlider(props: EffortSliderProps, cx: Scope<EffortSliderEvent>) -> impl IntoElement {
    let index = computed(move || {
        let value = props.value.get();
        props
            .efforts
            .with(|es| es.iter().position(|item| item.value == value).unwrap_or(0))
    });
    let current = computed(move || {
        let idx = index.get();
        props.efforts.with(|es| {
            es.get(idx)
                .map(|item| item.label.clone())
                .unwrap_or_default()
        })
    });
    let default_name = computed(move || {
        let def = props.default_value.get()?;
        props.efforts.with(|es| {
            es.iter()
                .find(|item| item.value == def)
                .map(|item| item.label.clone())
        })
    });
    let spoken = move || {
        let cur = current.get();
        let is_default = props
            .default_value
            .with(|d| d.as_ref().is_some_and(|d| d == &props.value.get()));
        if is_default {
            props
                .default_label
                .get()
                .unwrap_or_else(|| SharedString::from(format!("{cur}, the default")))
        } else {
            cur
        }
    };
    let choose = move |at: usize| {
        if let Some(val) = props
            .efforts
            .with_untracked(|es| es.get(at).map(|item| item.value.clone()))
        {
            cx.emit(EffortSliderEvent::ValueChange(val));
        }
    };
    let can_reset = move || {
        props
            .default_value
            .with(|d| d.as_ref().is_some_and(|d| d != &props.value.get()))
    };
    view()
        .gap_2()
        .child(
            when(props.steps, move || {
                crate::ui::radio_group::radio_group()
                    .accessibility_label(move || Some(props.label.get()))
                    .flex_row()
                    .value(move || Some(props.value.get()))
                    .on_value_change(move |v: &SharedString| {
                        cx.emit(EffortSliderEvent::ValueChange(v.clone()))
                    })
                    .child(each(
                        move || props.efforts.get(),
                        |item: &ModelEffort| item.value.clone(),
                        move |item: ReadSignal<ModelEffort>, _| {
                            crate::ui::radio_group::radio_group_item()
                                .value(move || item.with(|i| i.value.clone()))
                                .accessibility_label(move || Some(item.with(|i| i.label.clone())))
                                .min_h_11()
                                .px_2()
                                .child(text(move || item.with(|i| i.label.clone())).style_with(
                                    |s| {
                                        s.text_size(px(number::text_2sm())).line_height(
                                            LineHeight::Points(px(number::leading_2sm())),
                                        )
                                    },
                                ))
                        },
                    ))
            })
            .otherwise(move || {
                view()
                    .test_id("model-effort:row")
                    .h_8()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        text(move || props.label.get())
                            .font_weight(FontWeight::MEDIUM)
                            .style_with(|s| {
                                s.text_size(px(number::text_2sm()))
                                    .line_height(LineHeight::Points(px(number::leading_2sm())))
                                    .text_color(color::foreground())
                            }),
                    )
                    .child(
                        when(props.toggle, move || {
                            crate::ui::switch::switch()
                                .checked(move || Some(index.get() > 0))
                                .disabled(move || props.efforts.with(|es| es.len() < 2))
                                .accessibility_label(move || Some(props.label.get()))
                                .on_checked_change(move |on: &bool| choose(usize::from(*on)))
                        })
                        .otherwise(move || {
                            crate::ui::slider::slider()
                                .test_id("model-effort:track")
                                .w(px(112.0))
                                .min(0.0)
                                .max(move || {
                                    props.efforts.with(|es| es.len().saturating_sub(1).max(1))
                                        as f64
                                })
                                .step(1.0)
                                .value(move || Some(vec![index.get() as f64]))
                                .disabled(move || props.efforts.with(|es| es.len() < 2))
                                .accessibility_label(move || {
                                    Some(SharedString::from(format!(
                                        "{}: {}",
                                        props.label.get(),
                                        spoken()
                                    )))
                                })
                                .on_value_change(move |vals: &Vec<f64>| {
                                    if let Some(&v) = vals.first() {
                                        choose(v.round().max(0.0) as usize);
                                    }
                                })
                        }),
                    )
                    .child(text(move || current.get()).style_with(|s| {
                        s.text_size(px(number::text_xs()))
                            .line_height(LineHeight::Points(px(number::leading_xs())))
                            .text_color(color::muted_foreground())
                    }))
            }),
        )
        .child(when(can_reset, move || {
            button()
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .on_press(move || {
                    if let Some(def) = props.default_value.get_untracked() {
                        cx.emit(EffortSliderEvent::ValueChange(def));
                    }
                })
                .child(text(move || {
                    props.reset_label.get().unwrap_or_else(|| {
                        let name = default_name.get().unwrap_or_default();
                        SharedString::from(format!("Back to the default, {name}"))
                    })
                }))
        }))
        .child(when(
            move || {
                props
                    .note
                    .with(|n| n.as_ref().is_some_and(|s| !s.is_empty()))
            },
            move || {
                text(move || props.note.get().unwrap_or_default()).style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::muted_foreground())
                })
            },
        ))
        .child(when(
            move || {
                props
                    .warning
                    .with(|w| w.as_ref().is_some_and(|s| !s.is_empty()))
            },
            move || {
                text(move || props.warning.get().unwrap_or_default()).style_with(|s| {
                    s.text_size(px(number::text_xs()))
                        .line_height(LineHeight::Points(px(number::leading_xs())))
                        .text_color(color::warning())
                })
            },
        ))
}
