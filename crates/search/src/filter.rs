//! Translate [`SearchParams`] facets into a Meilisearch filter expression.

use crate::model::SearchParams;

/// Build the Meilisearch filter expression (no language facet; search is
/// language-agnostic). Empty string = no filter.
pub(crate) fn build_filter(params: &SearchParams) -> String {
    let mut groups: Vec<String> = Vec::new();
    // Color is multi-valued per card, so selecting several colors means "has all
    // of them" (AND) — e.g. a red/blue dual-color card. Every other facet holds a
    // single value per card, so multi-select there is OR ("any of these").
    push_str_and(&mut groups, "colors", &params.colors);
    push_str_group(&mut groups, "card_type", &params.card_types);
    push_str_group(&mut groups, "attribute", &params.attributes);
    push_str_group(&mut groups, "rarity", &params.rarities);
    push_num_group(&mut groups, "level", &params.levels);
    push_num_group(&mut groups, "play_cost", &params.play_costs);
    groups.join(" AND ")
}

/// Each value as its own AND clause (`field = "a"` AND `field = "b"`), so an
/// array field must contain every selected value.
fn push_str_and(groups: &mut Vec<String>, field: &str, values: &[String]) {
    for v in values {
        groups.push(format!("{field} = \"{v}\""));
    }
}

/// One facet → `(field = "a" OR field = "b")`. Parenthesised only when >1 value;
/// empty values are skipped entirely.
fn push_str_group(groups: &mut Vec<String>, field: &str, values: &[String]) {
    let parts: Vec<String> = values
        .iter()
        .map(|v| format!("{field} = \"{v}\""))
        .collect();
    push_group(groups, parts);
}

fn push_num_group(groups: &mut Vec<String>, field: &str, values: &[i32]) {
    let parts: Vec<String> = values.iter().map(|v| format!("{field} = {v}")).collect();
    push_group(groups, parts);
}

fn push_group(groups: &mut Vec<String>, parts: Vec<String>) {
    match parts.len() {
        0 => {}
        1 => groups.push(parts.into_iter().next().unwrap()),
        _ => groups.push(format!("({})", parts.join(" OR "))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_value_facets_have_no_parens() {
        let p = SearchParams {
            colors: vec!["red".into()],
            card_types: vec!["digimon".into()],
            levels: vec![4],
            ..Default::default()
        };
        assert_eq!(
            build_filter(&p),
            "colors = \"red\" AND card_type = \"digimon\" AND level = 4"
        );
    }

    #[test]
    fn colors_are_anded_other_facets_or() {
        let p = SearchParams {
            // colors: must contain ALL selected (AND).
            colors: vec!["red".into(), "blue".into()],
            // other facets: any of the selected (OR).
            rarities: vec!["SR".into(), "SEC".into()],
            levels: vec![3, 4],
            ..Default::default()
        };
        assert_eq!(
            build_filter(&p),
            "colors = \"red\" AND colors = \"blue\" AND (rarity = \"SR\" OR rarity = \"SEC\") AND (level = 3 OR level = 4)"
        );
    }

    #[test]
    fn filter_empty_by_default() {
        assert_eq!(build_filter(&SearchParams::default()), "");
    }
}
