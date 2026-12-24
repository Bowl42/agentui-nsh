//! Month and weekday names in the user's language, for the calendar's
//! labels (react-day-picker's formatters, which agentui's Calendar keeps):
//! the names come from nsh-i18n's language data (the user's locale's
//! language, else English, the runtime's own), read once per language.
//!
//! The generated components call it; apps need not.

use std::{cell::RefCell, collections::HashMap, rc::Rc};

use chrono::{Datelike, NaiveDate};
use nsh_core::{JsonValue, prelude::*};

/// The names a language gives the months and the days of the week.
#[derive(Debug, Clone, PartialEq)]
pub struct DateNames {
    /// January to December.
    pub months: [SharedString; 12],
    /// Jan to Dec.
    pub months_short: [SharedString; 12],
    /// Sunday to Saturday.
    pub weekdays: [SharedString; 7],
    /// Sun to Sat.
    pub weekdays_short: [SharedString; 7],
}

impl DateNames {
    /// The names of `language` (`"de"`), else English's.
    fn of(language: &str) -> Self {
        let data = nsh_i18n::language_data(language).unwrap_or(nsh_i18n::ENGLISH);
        let parsed: Option<JsonValue> = data.parse().ok();
        let english: JsonValue = nsh_i18n::ENGLISH.parse().unwrap_or_default();
        let list = |key: &str| -> Vec<SharedString> {
            let pick = |v: &JsonValue| -> Option<Vec<SharedString>> {
                let names = v.get("dates")?.get("names")?.get(key)?.as_array()?;
                Some(
                    names
                        .iter()
                        .map(|n| SharedString::from(n.as_str().unwrap_or_default().to_owned()))
                        .collect(),
                )
            };
            parsed
                .as_ref()
                .and_then(pick)
                .or_else(|| pick(&english))
                .unwrap_or_default()
        };
        fn fixed<const N: usize>(v: Vec<SharedString>) -> [SharedString; N] {
            std::array::from_fn(|i| v.get(i).cloned().unwrap_or_default())
        }
        Self {
            months: fixed(list("months")),
            months_short: fixed(list("monthsShort")),
            weekdays: fixed(list("weekdays")),
            weekdays_short: fixed(list("weekdaysShort")),
        }
    }
}

/// The names in the user's language (its locale's), made once per
/// language.
pub fn names() -> Rc<DateNames> {
    thread_local! {
        static NAMES: RefCell<HashMap<String, Rc<DateNames>>> = RefCell::new(HashMap::new());
    }
    let language = nsh_i18n::language_of(locale().as_str());
    NAMES.with_borrow_mut(|all| {
        all.entry(language.clone())
            .or_insert_with(|| Rc::new(DateNames::of(&language)))
            .clone()
    })
}

/// A weekday's header, `0` Sunday (react-day-picker's `formatWeekdayName`,
/// date-fns' `cccccc`): the shortest name, two letters where the short
/// name is a word of letters ("Su"), the short name otherwise.
pub fn weekday_name(day: i32) -> SharedString {
    let n = names();
    let short = &n.weekdays_short[day.rem_euclid(7) as usize];
    if short.chars().count() > 2 && short.chars().all(char::is_alphabetic) {
        short.chars().take(2).collect::<String>().into()
    } else {
        short.clone()
    }
}

/// A month's caption (react-day-picker's `formatCaption`, `LLLL y`):
/// "June 2026"; `month` 1 to 12.
pub fn caption(month: u32, year: i32) -> SharedString {
    format!("{} {year}", month_name(month)).into()
}

/// Number of visible rows in nsh-base's month grid (calendar.rs:692-695).
pub(crate) fn month_rows(year: i32, month: u32, first: u32) -> u32 {
    let Some(start) = NaiveDate::from_ymd_opt(year, month, 1) else {
        return 0;
    };
    let offset = (start.weekday().num_days_from_sunday() + 7 - first % 7) % 7;
    (u32::from(start.num_days_in_month()) + offset).div_ceil(7)
}

/// A month's name, `month` 1 to 12 ("June").
pub fn month_name(month: u32) -> SharedString {
    names().months[(month.clamp(1, 12) - 1) as usize].clone()
}

/// A month's short name, `month` 1 to 12 (agentui's
/// `formatMonthDropdown`, `{ month: "short" }`: "Jun").
pub fn month_short(month: u32) -> SharedString {
    names().months_short[(month.clamp(1, 12) - 1) as usize].clone()
}

/// Use the cell's date, including for days outside the displayed month.
pub fn day_details(entry: &nsh_base::CalendarEntry, first: u32) -> (SharedString, Option<u32>) {
    let Some(day) = entry
        .date
        .as_ref()
        .and_then(|s| s.parse::<NaiveDate>().ok())
    else {
        return (entry.value.to_string().into(), None);
    };
    let weekday = day.weekday().num_days_from_sunday();
    let spoken = format!(
        "{}{}, {} {} {}",
        if entry.today { "Today, " } else { "" },
        names().weekdays[weekday as usize],
        day.day(),
        month_name(day.month()),
        day.year()
    );
    let week = (weekday == first % 7).then(|| week_number(day));
    (spoken.into(), week)
}

// DayPicker defaults to local weeks. Week one contains January 1.
fn week_number(start: NaiveDate) -> u32 {
    let end = start + chrono::Days::new(6);
    end.ordinal0() / 7 + 1
}

/// A week label travels with its first visible cell. If adjacent months
/// are hidden, the first day carries it across the empty leading columns.
pub(crate) fn week_cell(
    entry: &nsh_base::CalendarEntry,
    first: u32,
    outside: bool,
    week: Option<u32>,
) -> Option<(u32, u32)> {
    if outside || !entry.outside {
        if let Some(number) = week {
            return Some((number, 1));
        }
        if !outside && entry.value == 1 {
            let day: NaiveDate = entry.date.as_deref()?.parse().ok()?;
            let offset = (day.weekday().num_days_from_sunday() + 7 - first % 7) % 7;
            return Some((
                week_number(day - chrono::Days::new(offset.into())),
                offset + 1,
            ));
        }
    }
    None
}

/// Content hooks run inside native Calendar items. MonthToggle is a complete
/// caption for multiple grids and the month half of a single grid's caption.
/// YearToggle is the other half. For outside days use entry.date (ISO), since
/// entry.month and entry.year identify the grid.
#[derive(Debug, Clone)]
pub struct CalendarPart {
    /// Native item that supplies the calendar part's kind and date context.
    pub entry: nsh_base::CalendarEntry,
    /// Present on the week gutter only, with the first visible day as entry.
    pub week_number: Option<u32>,
    /// Whether this caption part shows a dropdown indicator.
    pub dropdown: bool,
    /// Whether this day is selected or lies within the selected range.
    pub selected: bool,
    /// Default display text, or the formatted text for label and content hooks.
    pub text: SharedString,
}

/// Return None to keep the default for this part.
pub type CalendarText = crate::func::Func<dyn Fn(&CalendarPart) -> Option<SharedString>>;
/// Supply the inner element while keeping native navigation and selection.
pub type CalendarContent = crate::func::Func<dyn Fn(&CalendarPart) -> Option<AnyElement>>;

impl CalendarPart {
    pub(crate) fn new(entry: &nsh_base::CalendarEntry, text: SharedString) -> Self {
        Self {
            entry: entry.clone(),
            text,
            week_number: None,
            dropdown: false,
            selected: false,
        }
    }

    pub(crate) fn formatted(mut self, format: Prop<Option<CalendarText>>) -> Self {
        if let Some(value) = format.get().and_then(|f| f(&self)) {
            self.text = value;
        }
        self
    }

    pub(crate) fn content(
        self,
        label: Prop<Option<CalendarText>>,
        render: Prop<Option<CalendarContent>>,
        fallback: impl FnOnce(SharedString) -> AnyElement,
    ) -> AnyElement {
        let name = label.get().and_then(|f| f(&self));
        let child = render
            .get()
            .and_then(|f| f(&self))
            .unwrap_or_else(|| fallback(self.text));
        match name {
            Some(name) => view().label(name).child(child).into_element(),
            None => child,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn english_names() {
        let n = DateNames::of("en");
        assert_eq!(n.months[5], "June");
        assert_eq!(n.weekdays_short[0], "Sun");
        let de = DateNames::of("de");
        assert_ne!(de.months[2], n.months[2]);
    }
}
