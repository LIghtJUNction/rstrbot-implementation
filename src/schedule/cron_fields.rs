use std::collections::BTreeSet;

const LIMITS: [(u16, u16); 7] = [
    (0, 59),
    (0, 59),
    (0, 23),
    (1, 31),
    (1, 12),
    (1, 7),
    (1970, 2100),
];

// Expand the documented field grammar into bounded sets before the calendar
// backend parses it. This preserves names, steps and limits without enabling
// new operators or changing the meaning of a stored expression.
pub(super) fn normalize(fields: &[&str]) -> Option<String> {
    if !(6..=7).contains(&fields.len()) {
        return None;
    }
    (0..7)
        .map(|index| field(fields.get(index).copied().unwrap_or("*"), index))
        .collect::<Option<Vec<_>>>()
        .map(|fields| fields.join(" "))
}

fn number(value: &str) -> Option<u16> {
    if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    value.parse().ok()
}

fn ordinal(value: &str, index: usize) -> Option<u16> {
    if let Some(number) = number(value) {
        return Some(number);
    }
    match (index, value.to_ascii_lowercase().as_str()) {
        (4, "jan" | "january") => Some(1),
        (4, "feb" | "february") => Some(2),
        (4, "mar" | "march") => Some(3),
        (4, "apr" | "april") => Some(4),
        (4, "may") => Some(5),
        (4, "jun" | "june") => Some(6),
        (4, "jul" | "july") => Some(7),
        (4, "aug" | "august") => Some(8),
        (4, "sep" | "september") => Some(9),
        (4, "oct" | "october") => Some(10),
        (4, "nov" | "november") => Some(11),
        (4, "dec" | "december") => Some(12),
        (5, "sun" | "sunday") => Some(1),
        (5, "mon" | "monday") => Some(2),
        (5, "tue" | "tues" | "tuesday") => Some(3),
        (5, "wed" | "wednesday") => Some(4),
        (5, "thu" | "thurs" | "thursday") => Some(5),
        (5, "fri" | "friday") => Some(6),
        (5, "sat" | "saturday") => Some(7),
        _ => None,
    }
}

fn field(expression: &str, index: usize) -> Option<String> {
    let (min, max) = LIMITS[index];
    let mut values = BTreeSet::new();
    for specifier in expression.split(',') {
        let (base, step) = if let Some((base, step)) = specifier.split_once('/') {
            let step = number(step)?;
            if !(1..=max).contains(&step) {
                return None;
            }
            (base, Some(step))
        } else {
            (specifier, None)
        };
        let (start, end) = if base == "*" || (base == "?" && matches!(index, 3 | 5)) {
            (min, max)
        } else if let Some((start, end)) = base.split_once('-') {
            if number(start).is_some() != number(end).is_some() {
                return None;
            }
            (ordinal(start, index)?, ordinal(end, index)?)
        } else {
            let start = ordinal(base, index)?;
            if step.is_some() && number(base).is_none() {
                return None;
            }
            (start, if step.is_some() { max } else { start })
        };
        if start < min || end > max || start > end {
            return None;
        }
        values.extend((start..=end).step_by(usize::from(step.unwrap_or(1))));
    }
    Some(
        values
            .into_iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(","),
    )
}
