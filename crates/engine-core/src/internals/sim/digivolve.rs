use super::*;
pub(in crate::internals) use crate::DigivolveOrigin;
use crate::card_def::identity::CardIdentity;
use crate::display_name::display_name_for;
use crate::label_wording as wording;

enum DigisorptionPayment {
    Suspend(Vec<Iid>),
    Trash(Vec<(usize, CardId)>),
}

struct PreparedAppFusion {
    card: CardInstance,
    zone: ZoneId,
    index: usize,
    link_index: usize,
    price: DigivolvePrice,
}

/// M2 (BT7-112 Susanoomon): the prompt for the spirit place-cards cost (a shared
/// engine mechanism like the digivolve line-choice `ask_mode`, so it carries its own prompt here).
use crate::decision::prompt::catalog::engine_sim_digivolve::SPIRIT_PLACE_PROMPT;

use crate::decision::prompt::catalog::engine_sim_digivolve::DNA_ORDER;

use crate::decision::prompt::catalog::engine_sim_digivolve::DNA_SWITCH_TARGET;

/// One satisfied §8-1-2-1 digivolution requirement line: its memory cost, plus the card that
/// AUTHORIZED it when that is not the printed requirement.
///
/// `granted_by` is `None` for a printed line ON PURPOSE, even though the printed lines belong to
/// the hand card as much as its `conditional_digivolve_from` line does: crediting them to the hand
/// card would let an ordinary printed digivolve stand in for that card's declarative alternate
/// line, which is exactly the substitution the field-coverage anchor exists to prevent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DigivolveLine {
    pub cost: i32,
    pub base: i32,
    pub requirement: DigivolveRequirement,
    /// Written on every build, read only by the attribution — which is `#[cfg(test)]`,
    /// like the rest of the tracer.
    #[cfg_attr(not(test), allow(dead_code))]
    pub granted_by: Option<&'static str>,
}

impl DigivolveLine {
    /// A printed-requirement line (`granted_by == None`).
    fn printed(index: usize, cost: i32) -> Self {
        Self {
            cost,
            base: cost,
            requirement: DigivolveRequirement::Printed(index),
            granted_by: None,
        }
    }
}

/// The printed requirement or existing alternate line chosen for this declaration.
/// This is local rule provenance, not the identity of any moving card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DigivolveRequirement {
    Printed(usize),
    Spirit(usize, Option<usize>),
    Granted { source: &'static str, index: usize },
    Conditional(usize),
}

struct PreparedDigivolve {
    target: Iid,
    card: CardInstance,
    price: Option<DigivolvePrice>,
    /// Whether the line the player CHOSE reads the source as a Digimon (§8-1-2-1). Four shipped
    /// ＜Hybrid＞ cards print both rows, so the destination alone cannot answer it.
    source_read_as_digimon: bool,
    #[cfg(test)]
    granted_by: Option<&'static str>,
    #[cfg(test)]
    priced_by: Vec<&'static str>,
    #[cfg(test)]
    reduction_denied: bool,
}

/// Whether THIS digivolution read its source as a Digimon.
///
/// Settled by official rulings: a printed from-a-Tamer requirement row met with no 「として扱い」
/// effect in play does NOT — **Q2913** (BT18-011) and **Q6583** (BT18-018) both say "digivolve
/// from the Tamer as such… 'when a Digimon digivolves' effects don't trigger", and add that such a
/// row works even under a "Digimon can't digivolve" effect. An EFFECT box's 「として扱い」 sentence
/// does — **Q2260** bars exactly that digivolution under BT13-007's lock. The sentence comes in two
/// shapes and both are that effect: the ＜Hybrid＞ hand card's own spirit row (`Spirit(_)` on a row
/// that treats the Tamer as a Digimon), and a sentence that hands the matcher the card type
/// (`SourceMatch::TreatedAs`) — BT7-085
/// 「このテイマーを赤のLv.5のデジモンとして扱い手札の「カイゼルグレイモン」に進化コストを支払って進化できる」,
/// BT17-014 「そのテイマーを赤のLv.4のデジモンとして扱いこのカードに進化コスト3で進化する」.
///
/// **An inference, not a ruling — evidence grade B (user adjudication 2026-09-21).** When a
/// `TreatedAs` effect digivolves into a card that ALSO prints its own from-a-Tamer row
/// (BT18-018's shape), the player may pick that row — and the mode still governs, because choosing
/// a line chooses which requirement and cost apply and nothing in the text cancels the
/// "treat it as a Digimon" the effect spells out. Q6583 answers the row met WITHOUT such an effect
/// and does not reach this board, so this arm reasons from the neighbouring rulings rather than
/// quoting one. The source classification question remains open in `docs/rules-questions.md`.
fn line_reads_source_as_digimon(
    into: &CardDef,
    requirement: DigivolveRequirement,
    source: SourceMatch<'_>,
) -> bool {
    match source {
        SourceMatch::TreatedAs(as_) => as_.card_type == CardType::Digimon,
        _ => match requirement {
            DigivolveRequirement::Spirit(route, _) => into
                .digivolve_onto_tamer
                .get(route)
                .is_some_and(|se| se.method.treats_as_digimon()),
            _ => false,
        },
    }
}

fn source_match_treatment(iid: Iid, source: SourceMatch<'_>) -> Option<DigivolveSourceTreatment> {
    match source {
        SourceMatch::TreatedAs(source) => Some(DigivolveSourceTreatment {
            iid,
            card_type: source.card_type,
            level: source.level,
            colors: Some(source.colors.to_vec()),
        }),
        _ => None,
    }
}

fn line_source_treatment(
    iid: Iid,
    into: &CardDef,
    requirement: DigivolveRequirement,
    source: SourceMatch<'_>,
) -> Option<DigivolveSourceTreatment> {
    source_match_treatment(iid, source).or_else(|| {
        let DigivolveRequirement::Spirit(route, _) = requirement else {
            return None;
        };
        let TamerEvolutionMethod::TreatAsDigimon { level } =
            into.digivolve_onto_tamer.get(route)?.method
        else {
            return None;
        };
        Some(DigivolveSourceTreatment {
            iid,
            card_type: CardType::Digimon,
            level,
            colors: None,
        })
    })
}

// Printed colour alternatives are normalized as separate entries in CardDef. Keep
// that OR together without treating a different trait/name requirement as the same line.
fn same_digivolve_requirement(
    into: &CardDef,
    chosen: DigivolveRequirement,
    current: DigivolveRequirement,
) -> bool {
    if chosen == current {
        return true;
    }
    if let (DigivolveRequirement::Spirit(a, None), DigivolveRequirement::Spirit(b, None)) =
        (chosen, current)
    {
        let (Some(left), Some(right)) = (
            into.digivolve_onto_tamer.get(a),
            into.digivolve_onto_tamer.get(b),
        ) else {
            return false;
        };
        // A printed Tamer requirement can list colours as alternatives too. Keep named,
        // material-gated and treated-as-Digimon permissions as distinct choices.
        return left.color.is_some()
            && right.color.is_some()
            && left.names.is_empty()
            && right.names.is_empty()
            && left.min_under_cards == 0
            && right.min_under_cards == 0
            && left.under_pred.is_none()
            && right.under_pred.is_none()
            && matches!(
                (left.method, right.method, left.cost, right.cost),
                (
                    TamerEvolutionMethod::Requirement { printed_cost_level: left_level },
                    TamerEvolutionMethod::Requirement { printed_cost_level: right_level },
                    SpiritCost::Memory(left_cost),
                    SpiritCost::Memory(right_cost),
                ) if left_level == right_level && left_cost == right_cost
            );
    }
    let (left, right) = match (chosen, current) {
        (DigivolveRequirement::Printed(left), DigivolveRequirement::Printed(right))
            if into.dynamic_line_cost.is_none() =>
        {
            (left, right)
        }
        (
            DigivolveRequirement::Spirit(a, Some(left)),
            DigivolveRequirement::Spirit(b, Some(right)),
        ) if a == b && into.dynamic_line_cost.is_none() => (left, right),
        _ => return false,
    };
    let (Some(left), Some(right)) = (into.digivolve.get(left), into.digivolve.get(right)) else {
        return false;
    };
    left.colors.len() == 1
        && right.colors.len() == 1
        && *left
            == DigivolveReq {
                colors: left.colors,
                ..*right
            }
}

use crate::decision::prompt::catalog::engine_sim_digivolve::SPIRIT_PERMISSION_PROMPT;
use crate::decision::prompt::catalog::engine_sim_digivolve::SPIRIT_SOURCE_PROMPT;

use crate::decision::prompt::catalog::engine_sim_digivolve::DIGIVOLVE_REQUIREMENT_PROMPT;

/// One line of the §8-1-2-1 choice, as the player reads it. The tail is what THIS payment hands
/// over for THIS line, not the line's printed price: a waived payment names the waiver the way the
/// four official faces print it, a face-named price is that price whichever line is picked, and a
/// printed-cost payment is the line's `cost` minus the face's reduction, floored at 0 (§1-3-9: a
/// cost reduced below 0 is 0) and left alone while `reduction_locked` says the opponent has barred
/// reductions. `cost` rather than `base` because the hand producer has already folded the §2-3-5
/// declarative reductions and the opponent surcharge into it (Q1568), and that is what the player
/// hands over; the effect producer leaves the two equal. The §15-8-5 window's own reduction lands
/// after the choice, so it is not in the number.
fn digivolve_requirement_label(
    into: &CardDef,
    line: DigivolveLine,
    registry: &Registry,
    payment: Payment,
    reduction_locked: bool,
) -> PromptText {
    let author = match line.requirement {
        DigivolveRequirement::Granted { source, .. } => registry.get(source),
        _ => Some(into),
    };
    // The card whose line prints the names below: a split spelling follows its own face.
    let referrer: &str = match line.requirement {
        DigivolveRequirement::Granted { source, .. } => source,
        _ => into.number,
    };
    let description = author.and_then(|author| {
        author.digivolve_labels.iter().find_map(|(key, text)| {
            let valid = match *key {
                DigivolveLabel::Printed(index) => author.digivolve.get(index).is_some(),
                DigivolveLabel::Spirit(route, index) => {
                    author.digivolve_onto_tamer.get(route).is_some()
                        && index.is_none_or(|index| author.digivolve.get(index).is_some())
                }
                DigivolveLabel::Granted(index) => author.digivolve_grants.get(index).is_some(),
                DigivolveLabel::Conditional(index) => {
                    author.conditional_digivolve_from.get(index).is_some()
                }
            };
            if !valid {
                return None;
            }
            let matches = match (*key, line.requirement) {
                (DigivolveLabel::Printed(index), DigivolveRequirement::Printed(_)) => {
                    same_digivolve_requirement(
                        into,
                        line.requirement,
                        DigivolveRequirement::Printed(index),
                    )
                }
                (DigivolveLabel::Spirit(route, index), DigivolveRequirement::Spirit(..)) => {
                    same_digivolve_requirement(
                        into,
                        line.requirement,
                        DigivolveRequirement::Spirit(route, index),
                    )
                }
                (
                    DigivolveLabel::Granted(index),
                    DigivolveRequirement::Granted { index: chosen, .. },
                ) => index == chosen,
                (DigivolveLabel::Conditional(index), DigivolveRequirement::Conditional(chosen)) => {
                    index == chosen
                }
                _ => false,
            };
            matches.then_some(text)
        })
    });
    let (kind, index) = match line.requirement {
        DigivolveRequirement::Printed(index) => (0, Some(index)),
        DigivolveRequirement::Spirit(_, index) => (1, index),
        DigivolveRequirement::Granted { .. } => (2, None),
        DigivolveRequirement::Conditional(_) => (3, None),
    };
    // 「コストを支払わずに」 as the four official card faces write it (docs/official-terms.md;
    // zh-Hant prints 不需耗費消耗值, never 不支付費用).
    let waiver = [
        "without paying the cost",
        "コストを支払わずに",
        "不需耗費消耗值",
        "不支付费用",
    ];
    let render = |language: usize| {
        let tail = match payment {
            Payment::WithoutPaying => waiver[language].to_string(),
            Payment::Specified(amount) => wording::cost(amount, language),
            Payment::PrintedCost { discount } => wording::cost(
                line.cost
                    .saturating_sub(if reduction_locked { 0 } else { discount })
                    .max(0),
                language,
            ),
        };
        let headings = [
            ["Requirement", "進化条件", "進化條件", "进化条件"],
            [
                "Digivolve from Tamer",
                "テイマーからの進化",
                "從馴獸師進化",
                "从驯兽师进化",
            ],
            [
                "Granted condition",
                "効果による条件",
                "效果授予條件",
                "效果授予条件",
            ],
            [
                "Alternate condition",
                "別の進化条件",
                "替代進化條件",
                "替代进化条件",
            ],
        ];
        if let Some(description) = description {
            let text = [
                &description.en,
                &description.ja,
                &description.zh_hant,
                &description.zh_hans,
            ][language];
            return format!("{}: {} → {}", headings[kind][language], text, tail);
        }
        let mut details = Vec::new();
        if let Some(index) = index {
            let req = &into.digivolve[index];
            let mut colors = Vec::new();
            for (other, candidate) in into.digivolve.iter().enumerate() {
                let identity = if kind == 0 {
                    DigivolveRequirement::Printed(other)
                } else {
                    match line.requirement {
                        DigivolveRequirement::Spirit(route, _) => {
                            DigivolveRequirement::Spirit(route, Some(other))
                        }
                        _ => continue,
                    }
                };
                if same_digivolve_requirement(into, line.requirement, identity) {
                    let mut conjunction = Vec::new();
                    for color in candidate.colors {
                        let symbol = format!(
                            "{} {}",
                            crate::card_def::color_swatch(*color),
                            crate::card_def::color_word(*color, language)
                        );
                        if !conjunction.contains(&symbol) {
                            conjunction.push(symbol);
                        }
                    }
                    if !conjunction.is_empty() {
                        let text = conjunction.join(" + ");
                        if !colors.contains(&text) {
                            colors.push(text);
                        }
                    }
                }
            }
            if !colors.is_empty() {
                details.push(colors.join(" / "));
            }
            if let Some(level) = req.level {
                details.push(wording::level(level));
            }
            if let Some(name) = req.name {
                details.push(wording::name_contains(referrer, name, language));
            }
            if let Some(token) = req.in_text {
                // Q5846: the whole printed card, not its name.
                details.push(wording::in_text(referrer, token.as_str(), language));
            }
            if let Some(name) = req.name_exact {
                details.push(wording::name_exact(referrer, name, language));
            }
            for name in req.traits {
                details.push(wording::trait_word(referrer, name, language));
            }
            for fragment in req.trait_fragments {
                details.push(wording::trait_fragment(referrer, fragment, language));
            }
            if let Some(name) = req.under_name {
                details.push(wording::under_name(referrer, name, language));
            }
            if req.prints_save {
                details.push(crate::card_def::save_keyword(language).into());
            }
            if let Some(bound) = req.source_play_cost {
                details.push(wording::play_cost_bound(bound, language));
            }
        }
        let card_text = [
            "See card text",
            "カードのテキストを参照",
            "參閱卡文",
            "参阅卡文",
        ][language];
        // The line's author, named the way that language names AND quotes the card, then its
        // number: 「ミネルヴァモン」（BT10-085）— カードのテキストを参照.
        let authored_by = |name: Option<&'static str>, number: &str| {
            let separator = if language >= 2 { "：" } else { " — " };
            let (open, close) = if language == 0 {
                (" (", ")")
            } else {
                ("（", "）")
            };
            match name {
                Some(name) => format!(
                    "{}{open}{number}{close}{separator}{card_text}",
                    wording::quote(display_name_for(number, name, language), language)
                ),
                None => format!("{number}{separator}{card_text}"),
            }
        };
        match line.requirement {
            DigivolveRequirement::Spirit(route, None) => {
                if let Some(se) = into.digivolve_onto_tamer.get(route) {
                    if let Some(color) = se.color {
                        details.push(format!(
                            "{} {}",
                            crate::card_def::color_swatch(color),
                            crate::card_def::color_word(color, language)
                        ));
                    }
                    if !se.names.is_empty() {
                        details.push(
                            se.names
                                .iter()
                                .map(|name| wording::name_exact(referrer, name, language))
                                .collect::<Vec<_>>()
                                .join(" / "),
                        );
                    }
                }
            }
            DigivolveRequirement::Granted { source, .. } => {
                details.push(authored_by(registry.get(source).map(|d| d.name), source))
            }
            DigivolveRequirement::Conditional(index) => {
                let condition = &into.conditional_digivolve_from[index];
                if let Some(name) = condition.from_name.or(condition.from_name_contains) {
                    details.push(wording::quote(
                        display_name_for(referrer, name, language),
                        language,
                    ));
                }
                details.push(authored_by(Some(into.name), into.number));
            }
            _ => {}
        }
        if details.is_empty() {
            // A spirit row with nothing to spell out (`Spirit(None)`): heading and price only.
            return format!("{} → {}", headings[kind][language], tail);
        }
        format!(
            "{}: {} → {}",
            headings[kind][language],
            details.join(" · "),
            tail
        )
    };
    PromptText {
        en: render(0).into(),
        ja: render(1).into(),
        zh_hant: render(2).into(),
        zh_hans: render(3).into(),
    }
}

/// Test-only: every §8-1-2-1 line label this card can put in front of a player — one per printed
/// requirement, per spirit row, per line it grants, and per alternate line it prints.
///
/// The guard that holds every bracketed token to the display table wants the LABELS; whether a
/// line is legal on some board is a different question and would only narrow what it audits.
#[cfg(test)]
pub(crate) fn every_requirement_label(
    into: &'static CardDef,
    registry: &Registry,
) -> Vec<PromptText> {
    let mut requirements: Vec<DigivolveRequirement> = (0..into.digivolve.len())
        .map(DigivolveRequirement::Printed)
        .collect();
    for route in 0..into.digivolve_onto_tamer.len() {
        requirements.push(DigivolveRequirement::Spirit(route, None));
        requirements.extend(
            (0..into.digivolve.len()).map(|i| DigivolveRequirement::Spirit(route, Some(i))),
        );
    }
    requirements.extend((0..into.digivolve_grants.len()).map(|index| {
        DigivolveRequirement::Granted {
            source: into.number,
            index,
        }
    }));
    requirements
        .extend((0..into.conditional_digivolve_from.len()).map(DigivolveRequirement::Conditional));
    requirements
        .into_iter()
        .map(|requirement| {
            let line = DigivolveLine {
                cost: 0,
                base: 0,
                requirement,
                granted_by: None,
            };
            digivolve_requirement_label(into, line, registry, Payment::FULL, false)
        })
        .collect()
}

/// The costs alone, for the callers that only price a digivolve (the preview, the AI, tests).
pub(super) fn line_costs(lines: &[DigivolveLine]) -> Vec<i32> {
    lines.iter().map(|l| l.cost).collect()
}

/// The priced result of one digivolution — see [`Reader::digivolve_price`].
///
/// The `burns_*` flags exist so that pricing (read-only, also asked by the preview and by
/// `legal_actions`) and SPENDING the one-shots it consumed stay one decision made in one place.
/// Only [`Sim::consume_digivolve_one_shots`] acts on them; an executor never sees them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct DigivolvePrice {
    /// Memory to pay, already floored at 0 (§1-3-9).
    pub cost: i32,
    /// The flat ＜Delay＞ one-shot must be cleared. True even when the M5 lock denied the discount
    /// (the trigger still fired) and even when there was no one-shot to clear (clearing 0 is a
    /// no-op) — the legacy executor cleared it unconditionally off the battle area.
    pub burns_flat_one_shot: bool,
    /// The G conditional one-shot matched this digivolution and must be cleared. Unlike
    /// the flat one, a live M5 lock leaves it standing.
    pub burns_cond_one_shot: bool,
    /// M9 (BT5-109): the conditional one-shot being burned was a `return_at_eot` one, so
    /// the digivolving instance owes an end-of-turn return.
    pub cond_returns_at_eot: bool,
}

impl<'a> Sim<'a> {
    pub(super) fn dna_digivolve(
        &mut self,
        player: Pid,
        hand_idx: usize,
        sources: [Iid; 2],
    ) -> Result<(), NeedDecision> {
        // §6-5/§8-2: legality + DNA cost (no-op if illegal). `left` stacks on top (§8-2-2-2).
        if self.probe_reads_active() {
            if player != self.game.turn
                || self.game.phase != Phase::Main
                || sources[0] == sources[1]
                || self.read_query(|r| r.digivolve_locked_by_breeding(player))?
                || self.read_op_query(|reader| {
                    sources.iter().any(|&iid| {
                        reader.find_instance(iid).is_none_or(|(p, _)| p != player)
                            || !reader.is_field_digimon(iid)
                            || reader.restricted(iid, Restriction::Digivolve)
                    })
                })?
            {
                return Ok(());
            }
            self.probe_read_card(ZoneId::Hand(player), hand_idx)?;
        }
        let Some(cost) = self.read_query(|r| r.dna_cost(player, hand_idx, sources))? else {
            return Ok(());
        };
        // A4: the player's own `Action::DnaDigivolve` — not an effect digivolve.
        self.do_dna_digivolve(
            player,
            hand_idx,
            sources,
            cost,
            false,
            None,
            DecisionScope::default(),
            0,
        )?;
        Ok(())
    }

    /// The [`Op::DnaDigivolve`] arm of [`Sim::apply_op`]: a GRANTED DNA digivolve (ST9-08
    /// `[End of Your Turn]`, EX5-065 `[Start of Opponent's Turn]`). Re-validates the matching
    /// `DnaReq` cost via the gate-free `dna_cost_core`, then runs the shared executor. NOT
    /// `dna_cost`: a grant is not the player's §8-2 action, so the turn-player / Main-phase gate
    /// must not apply (EX5-065 fires on the OPPONENT's turn). A4: an effect digivolve.
    pub(super) fn op_dna_digivolve(
        &mut self,
        controller: Pid,
        hand_idx: usize,
        sources: [Iid; 2],
        then: Option<DnaThen>,
        decision_scope: DecisionScope,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        if self.probe_reads_active() {
            if sources[0] == sources[1]
                || self.read_op_query(|reader| {
                    sources.iter().any(|&iid| {
                        reader
                            .find_instance(iid)
                            .is_none_or(|(p, _)| p != controller)
                            || !reader.is_field_digimon(iid)
                            || reader.restricted(iid, Restriction::Digivolve)
                    })
                })?
            {
                self.refuse(Some(sources[0]), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            }
            if self.read_query(|r| r.digivolve_locked_by_breeding(controller))? {
                self.refuse(Some(sources[0]), FailReason::Prohibited);
                return Ok(OpReport::Failed);
            }
            self.probe_read_card(ZoneId::Hand(controller), hand_idx)?;
        }
        let Some(cost) = self.read_query(|r| r.dna_cost_core(controller, hand_idx, sources))?
        else {
            let reason = if self.read_query(|r| r.digivolve_locked_by_breeding(controller))? {
                FailReason::Prohibited
            } else {
                FailReason::NotEligible
            };
            self.refuse(Some(sources[0]), reason);
            return Ok(OpReport::Failed);
        };
        Ok(OpReport::entered(self.do_dna_digivolve(
            controller,
            hand_idx,
            sources,
            cost,
            true,
            then,
            decision_scope,
            generation,
        )?))
    }

    /// The [`Op::DnaDigivolveFromTrash`] arm of [`Sim::apply_op`] (BT17-101): the trash-zone
    /// mirror of [`Self::op_dna_digivolve`] — re-validates the matching `DnaReq` cost from the
    /// trash card, then runs the trash-source executor.
    pub(super) fn op_dna_digivolve_from_trash(
        &mut self,
        controller: Pid,
        trash_idx: usize,
        sources: [Iid; 2],
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let Some(cost) =
            self.read_query(|r| r.dna_cost_from_trash(controller, trash_idx, sources))?
        else {
            let reason = if self.read_query(|r| r.digivolve_locked_by_breeding(controller))? {
                FailReason::Prohibited
            } else {
                FailReason::NotEligible
            };
            self.refuse(Some(sources[0]), reason);
            return Ok(OpReport::Failed);
        };
        Ok(OpReport::entered(self.do_dna_digivolve_from_trash(
            controller, trash_idx, sources, cost, generation,
        )?))
    }

    /// §8-2-2-2/-3: match the live sources to the declared line, then order whole stacks.
    fn order_dna_sources(
        &mut self,
        player: Pid,
        into: &CardDef,
        requirement: usize,
        origin: DigivolveOrigin,
        sources: [DnaSource; 2],
    ) -> Result<Option<[DnaSource; 2]>, NeedDecision> {
        let constraints = self.read_query(|reader| {
            let left = reader.mixed_dna_source(player, sources[0])?;
            let right = reader.mixed_dna_source(player, sources[1])?;
            dna_material_constraints(into, origin, requirement, &left, &right)
        })?;
        let Some(constraints) = constraints else {
            return Ok(None);
        };
        let cands: Option<Vec<_>> = sources
            .iter()
            .map(|source| {
                let (material, zone, display) = match *source {
                    DnaSource::Field(iid) => (
                        XrosMaterial::Battle(iid),
                        CardZone::Battle,
                        self.top_face(iid)?,
                    ),
                    DnaSource::Hand(index) => (
                        XrosMaterial::Hand(index),
                        CardZone::Hand,
                        self.game
                            .players
                            .get(player)?
                            .hand
                            .get(index)?
                            .number()
                            .clone(),
                    ),
                    DnaSource::Trash(index) => (
                        XrosMaterial::Trash(index),
                        CardZone::Trash,
                        self.game
                            .players
                            .get(player)?
                            .trash
                            .get(index)?
                            .number()
                            .clone(),
                    ),
                };
                Some(super::xros_link::MaterialCandidate {
                    material,
                    zone,
                    display,
                    groups: vec![],
                    wildcard: false,
                })
            })
            .collect();
        let Some(cands) = cands else {
            return Ok(None);
        };
        let order = self.order_material_indices(
            player,
            &into.number.into(),
            &cands,
            constraints,
            vec![0, 1],
            &DNA_ORDER,
        )?;
        Ok(order.and_then(|order| match order.as_slice() {
            [left, right] => Some([*sources.get(*left)?, *sources.get(*right)?]),
            _ => None,
        }))
    }

    /// Prepare one declared DNA while both original field sources still exist.
    /// Keep the declared requirement line; recheck its live source facts and price after Would.
    fn prepare_dna_card(
        &mut self,
        player: Pid,
        zone: ZoneId,
        index: usize,
        sources: [Iid; 2],
        quoted_cost: i32,
        generation: u32,
    ) -> Result<Option<(CardInstance, DigivolvePrice, [Iid; 2])>, NeedDecision> {
        self.with_payment_preparation(
            player,
            |sim| sim.prepare_dna_card_inner(player, zone, index, sources, quoted_cost, generation),
            |(_, price, _)| Some(price.cost),
        )
    }

    fn prepare_dna_card_inner(
        &mut self,
        player: Pid,
        zone: ZoneId,
        index: usize,
        sources: [Iid; 2],
        quoted_cost: i32,
        generation: u32,
    ) -> Result<Option<(CardInstance, DigivolvePrice, [Iid; 2])>, NeedDecision> {
        let reserved_in_preview = self.probe_reads_active();
        self.disclose_cards(zone, &[index], Recipients::Public)?;
        let Some(card) = self.take_declared_card(zone, index) else {
            self.refuse(None, FailReason::NothingToPlace);
            return Ok(None);
        };
        let result = (|| {
            let into_def = self.registry.get(&card);
            let origin = if matches!(zone, ZoneId::Trash(_)) {
                DigivolveOrigin::Trash
            } else {
                DigivolveOrigin::Hand
            };
            let chosen = self.read_query(|r| {
                into_def.and_then(|into| r.dna_requirement(player, into, origin, sources, None))
            })?;
            let Some((requirement, _)) = chosen.filter(|(_, cost)| *cost == quoted_cost) else {
                return Ok(None);
            };
            let reduction = self.poll_would_digivolve_sources(
                player,
                &sources,
                &card,
                origin,
                true,
                &[],
                generation,
            )?;
            if self.game.result.is_some() {
                return Ok(None);
            }
            let priced = self.read_query(|r| {
                let into = into_def?;
                // Revalidate the declared line, not another line made available by Would processing.
                let (_, cost) =
                    r.dna_requirement(player, into, origin, sources, Some(requirement))?;
                let reduction = if r.digivolve_cost_reduction_suppressed(player) {
                    0
                } else {
                    reduction
                };
                Some(r.digivolve_price(
                    player,
                    origin,
                    &sources,
                    &[],
                    into,
                    cost.saturating_sub(reduction),
                ))
            })?;
            let Some(price) = priced.filter(|price| self.preparation_can_pay(player, price.cost))
            else {
                // Actual Would processing stands; only this declaration's incoming card returns.
                return Ok(None);
            };
            let Some(into) = into_def else {
                return Ok(None);
            };
            let Some([DnaSource::Field(left), DnaSource::Field(right)]) = self.order_dna_sources(
                player,
                into,
                requirement,
                origin,
                sources.map(DnaSource::Field),
            )?
            else {
                return Ok(None);
            };
            Ok(Some((price, [left, right])))
        })();
        match result {
            Ok(Some((price, ordered))) => Ok(Some((card, price, ordered))),
            Ok(None) => {
                self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
                Ok(None)
            }
            Err(question) => {
                if reserved_in_preview && self.probe.as_ref().is_some_and(|p| p.hidden_exit) {
                    self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
                }
                Err(question)
            }
        }
    }

    /// C §8-2-2: the pure DNA-digivolve executor, shared by `Action::DnaDigivolve` and the
    /// granted `Op::DnaDigivolve` (ST9-08). Merges the two sources' stacks (left §8-2-2-2 on
    /// top) under the hand card at `hand_idx`, pays `cost`, runs the §8-2-3 draw-1 bonus, and
    /// emits `Event::Digivolved { dna: true }`. The caller is responsible for validating `cost`
    /// (`dna_cost`); preparation rechecks the declared line and actual price after Would. Returns the merged
    /// instance's iid — the only place it is known — so an op can report "that Digimon".
    /// NEW-6: `then` — the [`DnaThen`] follow-up bound to the DNA RESULT (the fresh
    /// `iid` only this executor knows). Applied after the §8-2-3 draw + `Digivolved` emit, while
    /// the `[When Digivolving]` pendings are still queued (Q6722 simultaneity). `None` for the
    /// player's own `Action::DnaDigivolve` and every legacy caller.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn do_dna_digivolve(
        &mut self,
        player: Pid,
        hand_idx: usize,
        sources: [Iid; 2],
        cost: i32,
        by_effect: bool,
        then: Option<DnaThen>,
        decision_scope: DecisionScope,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        let reserved_in_preview = self.probe_reads_active();
        let Some((card, priced, sources)) = self.prepare_dna_card(
            player,
            ZoneId::Hand(player),
            hand_idx,
            sources,
            cost,
            generation,
        )?
        else {
            return Ok(None);
        };
        let (li, ri) = (sources[0], sources[1]);
        #[cfg(test)]
        let priced_by = if crate::trace::enabled() {
            self.digivolve_pricing_sources(
                player,
                DigivolveOrigin::Hand,
                &sources,
                &[],
                self.registry.get(&card),
                true,
            )?
        } else {
            Vec::new()
        };
        let result = self.atomic_step(|sim| {
            sim.pay_cost(player, priced.cost)?;
            sim.consume_digivolve_one_shots(None, &priced);
            let before = sources
                .iter()
                .map(|&iid| {
                    crate::FieldCard::in_battle(sim.game, sim.registry, iid)
                        .and_then(|card| card.effective_level().raw())
                })
                .collect();
            let left_stack = sim.take_instance_stack(li)?;
            let right_stack = sim.take_instance_stack(ri)?;
            let dna_card = card.clone();
            let mut merged = right_stack;
            merged.extend(left_stack);
            merged.push(StackCard::up(card.clone()));
            let Some(iid) = sim.allocate_instance_id(&dna_card) else {
                return Ok(None);
            };
            sim.game
                .land_field(crate::state::FieldArrival::Evolution(EvolutionArrival(
                    player,
                    FieldZone::Battle,
                    Instance {
                        iid,
                        stack: merged,
                        links: Vec::new(),
                        suspended: false,      // §8-2-2-1-1 unsuspended
                        installed: Vec::new(), // §8-2-2-1-5 gained effects end
                        buffs: Vec::new(),
                        played_this_turn: false, // §8-2-2-1-7 may attack
                        entered_turn: sim.game.turn_count,
                        entered_by_effect: false,
                        digivolved_by_effect: false,
                    },
                )));
            sim.events.push(ClientEvent::Digivolved {
                card: CardRef {
                    iid: Some(iid),
                    card: Some(dna_card.number().clone()),
                },
                from: None, // DNA merges two sources → no single "from"
            });
            let levels = sim.completed_digivolution_levels(before, iid);
            Ok(Some((iid, levels)))
        });
        let prepared = match result {
            Ok(prepared) => prepared,
            Err(question) => {
                if reserved_in_preview && self.probe.as_ref().is_some_and(|p| p.hidden_exit) {
                    self.insert_known_card(
                        ZoneId::Hand(player),
                        hand_idx,
                        card,
                        KnownIdentity::PUBLIC,
                    );
                }
                return Err(question);
            }
        };
        let Some((iid, levels)) = prepared else {
            return Ok(None);
        };
        self.apply_sequence(vec![Op::Draw { player, n: 1 }], None, player, generation)?;
        self.emit_digivolved(iid, true, false, by_effect, Some(levels), false, generation)?;
        // (362-04, integration): the DNA digivolution completed — only now have
        // the cost fields that priced it been proven to work (mirrors the standard §8-1 emit).
        #[cfg(test)]
        for card in priced_by {
            crate::trace::record_field("digivolve_cost", card);
        }
        // NEW-6: the result-bound follow-up — the fresh `iid` is only known here.
        match then {
            None => {}
            Some(DnaThen::MayAttack) => {
                // EX12-001 "Then, that DNA digivolved Digimon may attack." An optional
                // unrestricted attack (player or a legal opponent Digimon); the sole consumer
                // is an `[End of Your Turn]` trigger, so the §16-16 turn-end gate is waived
                // (`end_of_turn: true` — sickness doesn't bind a digivolved stack anyway).
                self.optional_granted_attack(
                    iid,
                    OptionalAttackScope::Any,
                    true,
                    decision_scope,
                    generation,
                )?;
            }
            Some(DnaThen::MaySwitchAttackTargetToYours) if self.game.current_attack.is_some() => {
                // EX12-017 [Counter] "Then, you may change the attack target to 1 of your
                // Digimon." An in-flight retarget pick over the controller's field Digimon
                // INCLUDING the DNA result.
                let candidates: Vec<Iid> = self.read_query(|reader| {
                    reader.game.players[player]
                        .battle
                        .iter()
                        .map(|i| i.iid)
                        .filter(|&d| reader.is_field_digimon(d))
                        .collect()
                })?;
                let src = self.top_face(iid).unwrap_or_default();
                if let Some(pick) = self.choose_optional_labeled_scoped(
                    player,
                    candidates,
                    PickIntent::Choose,
                    None,
                    &src,
                    &DNA_SWITCH_TARGET,
                    decision_scope,
                )? && self.set_current_target(AttackTarget::Digimon(pick), generation)?
                {
                    self.announce_target_switch();
                }
            }
            // Outside an attack the retarget is a no-op (Q6744: a vanished target already
            // ended the targeting). Explicit arm rather than a wildcard so the match stays
            // exhaustive over future `DnaThen` variants.
            Some(DnaThen::MaySwitchAttackTargetToYours) => {}
        }
        Ok(Some(iid))
    }

    /// N1-family ext (BT17-101 Fenriloogamon: Takemikazuchi): the executor behind
    /// [`Op::DnaDigivolveFromTrash`] — DNA digivolve sourcing the DNA card from `player`'s TRASH at
    /// `trash_idx` (instead of hand). The trash-zone mirror of [`Self::do_dna_digivolve`]: removes the
    /// trash card, merges the two `sources`' stacks under it (left on top, §8-2-2-2), pays `cost`,
    /// runs the §8-2-3 draw-1 bonus, and emits `Event::Digivolved { dna: true, from_trash: true }`.
    /// `from_trash` lets BT17-101's own `[When Digivolving]` branch on "if this digivolved by DNA"
    /// (it reads `dna`). No-op if `trash_idx` is out of range (the caller `dna_cost_from_trash`
    /// already validated the req/sources).
    pub(super) fn do_dna_digivolve_from_trash(
        &mut self,
        player: Pid,
        trash_idx: usize,
        sources: [Iid; 2],
        cost: i32,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        let reserved_in_preview = self.probe_reads_active();
        let Some((card, priced, sources)) = self.prepare_dna_card(
            player,
            ZoneId::Trash(player),
            trash_idx,
            sources,
            cost,
            generation,
        )?
        else {
            return Ok(None);
        };
        let (li, ri) = (sources[0], sources[1]);
        #[cfg(test)]
        let priced_by = if crate::trace::enabled() {
            self.digivolve_pricing_sources(
                player,
                DigivolveOrigin::Trash,
                &sources,
                &[],
                self.registry.get(&card),
                true,
            )?
        } else {
            Vec::new()
        };
        let result = self.atomic_step(|sim| {
            sim.pay_cost(player, priced.cost)?;
            sim.consume_digivolve_one_shots(None, &priced);
            let before = sources
                .iter()
                .map(|&iid| {
                    crate::FieldCard::in_battle(sim.game, sim.registry, iid)
                        .and_then(|card| card.effective_level().raw())
                })
                .collect();
            let left_stack = sim.take_instance_stack(li)?;
            let right_stack = sim.take_instance_stack(ri)?;
            let dna_card = card.clone();
            let mut merged = right_stack;
            merged.extend(left_stack);
            merged.push(StackCard::up(card.clone()));
            let Some(iid) = sim.allocate_instance_id(&dna_card) else {
                return Ok(None);
            };
            sim.game
                .land_field(crate::state::FieldArrival::Evolution(EvolutionArrival(
                    player,
                    FieldZone::Battle,
                    Instance {
                        iid,
                        stack: merged,
                        links: Vec::new(),
                        suspended: false,
                        installed: Vec::new(),
                        buffs: Vec::new(),
                        played_this_turn: false,
                        entered_turn: sim.game.turn_count,
                        entered_by_effect: false,
                        digivolved_by_effect: false,
                    },
                )));
            sim.events.push(ClientEvent::Digivolved {
                card: CardRef {
                    iid: Some(iid),
                    card: Some(dna_card.number().clone()),
                },
                from: None, // DNA merges two sources → no single "from"
            });
            let levels = sim.completed_digivolution_levels(before, iid);
            Ok(Some((iid, levels)))
        });
        let prepared = match result {
            Ok(prepared) => prepared,
            Err(question) => {
                if reserved_in_preview && self.probe.as_ref().is_some_and(|p| p.hidden_exit) {
                    self.insert_known_card(
                        ZoneId::Trash(player),
                        trash_idx,
                        card,
                        KnownIdentity::PUBLIC,
                    );
                }
                return Err(question);
            }
        };
        let Some((iid, levels)) = prepared else {
            return Ok(None);
        };
        self.apply_sequence(vec![Op::Draw { player, n: 1 }], None, player, generation)?;
        // `from_trash: true` (M8): the DNA card was placed from the trash.
        // A4: op-only executor (`Op::DnaDigivolveFromTrash`) — an effect digivolve.
        self.emit_digivolved(iid, true, true, true, Some(levels), false, generation)?;
        // (362-04): the DNA digivolution completed — see `do_dna_digivolve`.
        #[cfg(test)]
        for card in priced_by {
            crate::trace::record_field("digivolve_cost", card);
        }
        Ok(Some(iid))
    }

    /// Normal DNA with field or public loose materials, paying the selected printed line.
    /// Each original source completes Would before its stack is consumed.
    pub(super) fn dna_digivolve_mixed_zone(
        &mut self,
        player: Pid,
        hand_index: usize,
        sources: [DnaSource; 2],
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        self.mixed_dna_with_payment(
            player,
            hand_index,
            sources,
            Payment::PrintedCost { discount: 0 },
            DnaMethod::Ordinary,
            generation,
        )
    }

    fn mixed_dna_with_payment(
        &mut self,
        player: Pid,
        hand_index: usize,
        sources: [DnaSource; 2],
        payment: Payment,
        method: DnaMethod,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        let reserved_in_preview = self.probe_reads_active();
        let Some((into_card, sources, price, before)) = self.with_payment_preparation(
            player,
            |sim| sim.prepare_mixed_dna(player, hand_index, sources, payment, method, generation),
            |(_, _, price, _)| price.as_ref().map(|price| price.cost),
        )?
        else {
            return Ok(None);
        };
        let result = self.atomic_step(|sim| {
            if let Some(price) = price {
                sim.pay_cost(player, price.cost)?;
                sim.consume_digivolve_one_shots(None, &price);
            }
            let mut slot_stack: [Vec<StackCard>; 2] = [Vec::new(), Vec::new()];
            let mut loose: Vec<(usize, ZoneId, usize)> = sources
                .iter()
                .enumerate()
                .filter_map(|(slot, source)| match *source {
                    DnaSource::Field(_) => None,
                    DnaSource::Trash(index) => Some((slot, ZoneId::Trash(player), index)),
                    DnaSource::Hand(index) => Some((slot, ZoneId::Hand(player), index)),
                })
                .collect();
            loose.sort_by_key(|(_, _, index)| std::cmp::Reverse(*index));
            for (slot, zone, index) in loose {
                let Some(card) = sim.remove_card(zone, index) else {
                    sim.refuse(None, FailReason::NothingToPlace);
                    return Ok(None);
                };
                slot_stack[slot].push(StackCard::up(card.clone()));
            }
            for (slot, source) in sources.iter().enumerate() {
                if let DnaSource::Field(iid) = source {
                    slot_stack[slot] = sim.take_instance_stack(*iid)?;
                }
            }
            // §8-2-2-2/-3: right source's whole stack at the bottom, left source's above it, `into` on top.
            let mut merged: Vec<StackCard> = Vec::new();
            merged.extend(std::mem::take(&mut slot_stack[1]));
            merged.extend(std::mem::take(&mut slot_stack[0]));
            merged.push(StackCard::up(into_card.clone()));
            let Some(iid) = sim.allocate_instance_id(&into_card) else {
                return Ok(None);
            };
            sim.game
                .land_field(crate::state::FieldArrival::Evolution(EvolutionArrival(
                    player,
                    FieldZone::Battle,
                    Instance {
                        iid,
                        stack: merged,
                        links: Vec::new(),
                        suspended: false,
                        installed: Vec::new(),
                        buffs: Vec::new(),
                        played_this_turn: false,
                        entered_turn: sim.game.turn_count,
                        entered_by_effect: false,
                        digivolved_by_effect: false,
                    },
                )));
            sim.events.push(ClientEvent::Digivolved {
                card: CardRef {
                    iid: Some(iid),
                    card: Some(into_card.number().clone()),
                },
                from: None, // DNA merges two sources → no single "from"
            });
            let levels = sim.completed_digivolution_levels(before, iid);
            Ok(Some((iid, levels)))
        });
        let prepared = match result {
            Ok(prepared) => prepared,
            Err(question) => {
                if reserved_in_preview && self.probe.as_ref().is_some_and(|p| p.hidden_exit) {
                    self.insert_known_card(
                        ZoneId::Hand(player),
                        hand_index,
                        into_card,
                        KnownIdentity::PUBLIC,
                    );
                }
                return Err(question);
            }
        };
        let Some((iid, levels)) = prepared else {
            return Ok(None);
        };
        self.apply_sequence(vec![Op::Draw { player, n: 1 }], None, player, generation)?;
        // This mixed-source operation is an effect-driven digivolution.
        self.emit_digivolved(iid, true, false, true, Some(levels), false, generation)?;
        Ok(Some(iid))
    }

    // Keep the prepared card, sources, price and original levels together until submission.
    #[allow(clippy::type_complexity)]
    fn prepare_mixed_dna(
        &mut self,
        player: Pid,
        hand_index: usize,
        sources: [DnaSource; 2],
        payment: Payment,
        method: DnaMethod,
        generation: u32,
    ) -> Result<
        Option<(
            CardInstance,
            [DnaSource; 2],
            Option<DigivolvePrice>,
            Vec<Option<u8>>,
        )>,
        NeedDecision,
    > {
        if sources[0] == sources[1] {
            self.refuse(None, FailReason::NotEligible);
            return Ok(None);
        }
        let refusal = self.read_query(|reader| {
            if reader.digivolve_locked_by_breeding(player) {
                return Some((None, FailReason::Prohibited));
            }
            sources.iter().find_map(|source| {
                if reader.mixed_dna_source(player, *source).is_some() {
                    return None;
                }
                Some(match *source {
                    DnaSource::Field(iid) => (
                        Some(iid),
                        if reader.restricted(iid, Restriction::Digivolve) {
                            FailReason::Prohibited
                        } else {
                            FailReason::NotEligible
                        },
                    ),
                    DnaSource::Hand(_) | DnaSource::Trash(_) => (None, FailReason::NothingToPlace),
                })
            })
        })?;
        if let Some((iid, reason)) = refusal {
            self.refuse(iid, reason);
            return Ok(None);
        }
        self.probe_read_zone(ZoneId::Hand(player))?;
        let Some(into_def) = self
            .game
            .players
            .get(player)
            .and_then(|p| p.hand.get(hand_index))
            .and_then(|card| self.registry.get(card))
            .filter(|_| !sources.contains(&DnaSource::Hand(hand_index)))
        else {
            self.refuse(None, FailReason::NothingToPlace);
            return Ok(None);
        };
        let selected = self.read_query(|reader| {
            reader.mixed_dna_requirement(player, into_def, sources, method, None)
        })?;
        let Some((requirement, _)) = selected else {
            self.refuse(None, FailReason::NotEligible);
            return Ok(None);
        };
        let index = hand_index;
        let mut tracked = Vec::new();
        let result = (|| {
            for (slot, source) in sources.iter().enumerate() {
                let location = match *source {
                    DnaSource::Field(_) => None,
                    DnaSource::Hand(index) => Some((ZoneId::Hand(player), index)),
                    DnaSource::Trash(index) => Some((ZoneId::Trash(player), index)),
                };
                if let Some((zone, index)) = location {
                    self.disclose_cards(zone, &[index], Recipients::Public)?;
                    if let Some(handle) = self
                        .decisions
                        .information
                        .track_public(self.game, zone, index)
                    {
                        tracked.push((slot, handle));
                    } else {
                        self.refuse(None, FailReason::NothingToPlace);
                        return Ok(None);
                    }
                }
            }
            self.disclose_cards(ZoneId::Hand(player), &[index], Recipients::Public)?;
            let reserved_in_preview = self.probe_reads_active();
            let Some(card) = self.take_declared_card(ZoneId::Hand(player), index) else {
                return Ok(None);
            };
            let prepared = (|| {
                let fields: Vec<Iid> = sources
                    .iter()
                    .filter_map(|source| match *source {
                        DnaSource::Field(iid) => Some(iid),
                        _ => None,
                    })
                    .collect();
                let reduction = self.poll_would_digivolve_sources(
                    player,
                    &fields,
                    &card,
                    DigivolveOrigin::Hand,
                    true,
                    &[],
                    generation,
                )?;
                if self.game.result.is_some() {
                    return Ok(None);
                }
                let mut fresh = sources;
                for &(slot, handle) in &tracked {
                    fresh[slot] = match self.decisions.information.tracked_slot(handle) {
                        Some((ZoneId::Hand(_), index)) => DnaSource::Hand(index),
                        Some((ZoneId::Trash(_), index)) => DnaSource::Trash(index),
                        _ => return Ok(None),
                    };
                }
                let priced = self.read_query(|reader| {
                    let (_, base) = reader.mixed_dna_requirement(
                        player,
                        into_def,
                        fresh,
                        method,
                        Some(requirement),
                    )?;
                    if !payment.pays() {
                        return Some(None);
                    }
                    let locked = reader.digivolve_cost_reduction_suppressed(player);
                    let base = match payment {
                        Payment::PrintedCost { discount } => {
                            base.saturating_sub(if locked { 0 } else { discount })
                        }
                        Payment::Specified(cost) => cost.saturating_add(
                            reader.opponent_digivolve_surcharge(player, &fields, &[]),
                        ),
                        Payment::WithoutPaying => return Some(None),
                    };
                    Some(Some(reader.digivolve_price(
                        player,
                        DigivolveOrigin::Hand,
                        &fields,
                        &[],
                        into_def,
                        base.saturating_sub(if locked { 0 } else { reduction }),
                    )))
                })?;
                let Some(price) = priced else {
                    return Ok(None);
                };
                if price
                    .as_ref()
                    .is_some_and(|price| !self.preparation_can_pay(player, price.cost))
                {
                    return Ok(None);
                }
                let Some(ordered) = self.order_dna_sources(
                    player,
                    into_def,
                    requirement,
                    DigivolveOrigin::Hand,
                    fresh,
                )?
                else {
                    return Ok(None);
                };
                let before = self.read_query(|reader| {
                    ordered
                        .iter()
                        .map(|source| {
                            reader
                                .mixed_dna_source(player, *source)
                                .and_then(|source| source.card.effective_level().raw())
                        })
                        .collect()
                })?;
                Ok(Some((card.clone(), ordered, price, before)))
            })();
            if matches!(prepared, Ok(None))
                || (reserved_in_preview
                    && prepared.is_err()
                    && self.probe.as_ref().is_some_and(|p| p.hidden_exit))
            {
                self.insert_known_card(ZoneId::Hand(player), index, card, KnownIdentity::PUBLIC);
            }
            prepared
        })();
        for (_, handle) in tracked {
            self.decisions.information.release_tracked(handle);
        }
        result
    }

    pub(super) fn burst_digivolve(
        &mut self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        tamer: Iid,
    ) -> Result<(), NeedDecision> {
        let Some((card, price)) = self.with_payment_preparation(
            player,
            |sim| sim.prepare_burst_digivolve(player, hand_idx, target, tamer, 0),
            |(_, price)| Some(price.cost),
        )?
        else {
            return Ok(());
        };
        #[cfg(test)]
        let priced_by = if crate::trace::enabled() {
            let priced = self.digivolve_pricing_sources(
                player,
                DigivolveOrigin::Hand,
                &[target],
                &[],
                self.registry.get(&card),
                true,
            );
            self.finish_op_query(priced)?
        } else {
            Vec::new()
        };
        self.pay_cost(player, price.cost)?;
        self.consume_digivolve_one_shots(Some(target), &price);
        // Register before the draw can pause, as in the ordinary burst procedure.
        if !self
            .game
            .burst_pending
            .iter()
            .any(|pending| pending.iid == target)
        {
            self.game.burst_pending.push(crate::state::PendingBurst {
                iid: target,
                origin: Some(FieldEffectOrigin {
                    card: card.number().clone(),
                    controller: Some(player),
                    actor: Some(target),
                    source_instance: Some(target),
                    ..FieldEffectOrigin::default()
                }),
            });
        }
        // §8-3 is a rule procedure, not an effect-driven digivolution.
        // §8-3 burst: the source is a Digimon, so no line reading is at issue.
        let stacked = self.do_digivolve_stack(player, card, target, false, false, false, 0)?;
        #[cfg(test)]
        if stacked {
            for card in priced_by {
                crate::trace::record_field("digivolve_cost", card);
            }
        }
        #[cfg(not(test))]
        let _ = stacked;
        Ok(())
    }

    fn prepare_burst_digivolve(
        &mut self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        tamer: Iid,
        generation: u32,
    ) -> Result<Option<(CardInstance, DigivolvePrice)>, NeedDecision> {
        if self
            .read_query(|r| r.burst_cost(player, hand_idx, target, tamer))?
            .is_none()
        {
            return Ok(None);
        }
        let zone = ZoneId::Hand(player);
        self.disclose_cards(zone, &[hand_idx], Recipients::Public)?;
        let Some(card) = self.take_declared_card(zone, hand_idx) else {
            return Ok(None);
        };
        // §8-1-2-4: the original source's Would window precedes the burst return.
        let reduction = self.poll_would_digivolve(
            player,
            target,
            &card,
            DigivolveOrigin::Hand,
            None,
            generation,
        )?;
        if self.game.result.is_some() {
            self.insert_known_card(zone, hand_idx, card, KnownIdentity::PUBLIC);
            return Ok(None);
        }
        let eligible = self.read_query(|r| {
            r.burst_requirement_cost(player, &card, target, tamer)
                .is_some()
        })?;
        if !eligible || !self.return_to_hand_by_rule(tamer, 0)? {
            self.insert_known_card(zone, hand_idx, card, KnownIdentity::PUBLIC);
            return Ok(None);
        }
        let price = self.read_query(|r| {
            // The declared Tamer has now actually returned. Recheck the remaining
            // source and price on the board left by that procedure and its Woulds.
            let base = r.burst_source_cost(player, &card, target)?;
            let into = r.registry.get(&card)?;
            let reduction = if r.digivolve_cost_reduction_suppressed(player) {
                0
            } else {
                reduction
            };
            Some(r.digivolve_price(
                player,
                DigivolveOrigin::Hand,
                &[target],
                &[],
                into,
                base.saturating_sub(reduction),
            ))
        })?;
        if price.is_none_or(|p| !self.preparation_can_pay(player, p.cost)) {
            // §8-1-2-6: keep completed processing, return only the declared card.
            self.insert_known_card(zone, hand_idx, card, KnownIdentity::PUBLIC);
            return Ok(None);
        }
        Ok(price.map(|price| (card, price)))
    }

    pub(super) fn app_fusion(
        &mut self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        link_from: Iid,
    ) -> Result<(), NeedDecision> {
        if target != link_from {
            return Ok(());
        }
        // §6-5/§8-4: legality + cost & the consumed link-card index (no-op if illegal).
        if self.probe_reads_active() {
            if player != self.game.turn
                || self.game.phase != Phase::Main
                || self.read_query(|r| r.digivolve_locked_by_breeding(player))?
                || self.read_op_query(|reader| reader.restricted(target, Restriction::Digivolve))?
                || self.read_op_query(|reader| {
                    [target, link_from].iter().any(|&iid| {
                        reader.find_instance(iid).is_none_or(|(p, _)| p != player)
                            || !reader.is_field_digimon(iid)
                    })
                })?
            {
                return Ok(());
            }
            self.probe_read_card(ZoneId::Hand(player), hand_idx)?;
        }
        if self
            .read_query(|r| r.app_fusion_plan(player, hand_idx, target, link_from))?
            .is_none()
        {
            return Ok(());
        }
        self.do_app_fusion(player, AppFuseSource::Hand(hand_idx), target, link_from, 0)?;
        Ok(())
    }

    /// An effect's AppFusion uses its native requirements without the action Main-phase gate.
    /// Action and effect share Would, complete payment preparation and material commit.
    pub(super) fn app_fusion_by_effect(
        &mut self,
        player: Pid,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if target != link_from {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(false);
        }
        if self.probe_reads_active() {
            if self.read_op_query(|reader| {
                [target, link_from].iter().any(|&iid| {
                    reader.find_instance(iid).is_none_or(|(p, _)| p != player)
                        || !reader.is_field_digimon(iid)
                })
            })? || self
                .read_op_query(|reader| reader.restricted(target, Restriction::Digivolve))?
                || self.read_query(|r| r.digivolve_locked_by_breeding(player))?
            {
                self.refuse(Some(target), FailReason::NotEligible);
                return Ok(false);
            }
            if let AppFuseSource::Hand(i) = source {
                self.probe_read_card(ZoneId::Hand(player), i)?;
            }
        }
        self.do_app_fusion(player, source, target, link_from, generation)
    }

    fn prepare_app_fusion(
        &mut self,
        player: Pid,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
        generation: u32,
    ) -> Result<Option<PreparedAppFusion>, NeedDecision> {
        let (zone, index, origin) = match source {
            AppFuseSource::Hand(index) => (ZoneId::Hand(player), index, DigivolveOrigin::Hand),
            AppFuseSource::Trash { trash } => {
                (ZoneId::Trash(player), trash, DigivolveOrigin::Trash)
            }
        };
        self.probe_read_card(zone, index)?;
        let card = match source {
            AppFuseSource::Hand(index) => self
                .game
                .players
                .get(player)
                .and_then(|p| p.hand.get(index)),
            AppFuseSource::Trash { trash } => self
                .game
                .players
                .get(player)
                .and_then(|p| p.trash.get(trash)),
        }
        .cloned();
        let Some(card) = card else {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        };
        let Some(into) = self.registry.get(&card) else {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        };
        let Some((requirement, link_index)) = self
            .read_query(|reader| reader.app_fusion_card_match(player, into, target, link_from))?
        else {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        };
        let link_zone = ZoneId::Under(link_from, UnderPile::Links);
        let Some(handle) = self
            .decisions
            .information
            .track_public(self.game, link_zone, link_index)
        else {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        };
        let result = (|| {
            self.disclose_cards(zone, &[index], Recipients::Public)?;
            let Some(card) = self.take_declared_card(zone, index) else {
                self.refuse(Some(target), FailReason::NotEligible);
                return Ok(None);
            };
            // The selected link stays in Links until Would and complete payment preparation finish.
            let reduction =
                self.poll_would_digivolve(player, target, &card, origin, None, generation)?;
            if self.game.result.is_some() {
                self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
                return Ok(None);
            }
            let fresh_link = self
                .decisions
                .information
                .tracked_slot(handle)
                .filter(|(zone, _)| *zone == link_zone)
                .map(|(_, index)| index);
            let price = if let Some(link_index) = fresh_link {
                self.read_query(|reader| {
                    let cost = reader.app_fusion_requirement_cost(
                        player,
                        into,
                        target,
                        link_from,
                        requirement,
                        link_index,
                    )?;
                    let surcharge = reader.opponent_digivolve_surcharge(player, &[target], &[]);
                    let reduction = if reader.digivolve_cost_reduction_suppressed(player) {
                        0
                    } else {
                        reduction
                    };
                    Some((
                        link_index,
                        reader.digivolve_price(
                            player,
                            origin,
                            &[target],
                            &[],
                            into,
                            cost.saturating_add(surcharge).saturating_sub(reduction),
                        ),
                    ))
                })?
            } else {
                None
            };
            let Some((link_index, price)) = price else {
                self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
                self.refuse(Some(target), FailReason::NotEligible);
                return Ok(None);
            };
            if !self.preparation_can_pay(player, price.cost) {
                self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
                return Ok(None);
            }
            Ok(Some(PreparedAppFusion {
                card,
                zone,
                index,
                link_index,
                price,
            }))
        })();
        // Replay reconstructs this local selection; no same-name replacement copy is allowed.
        self.decisions.information.release_tracked(handle);
        result
    }

    fn do_app_fusion(
        &mut self,
        player: Pid,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(prepared) = self.with_payment_preparation(
            player,
            |sim| sim.prepare_app_fusion(player, source, target, link_from, generation),
            |prepared| Some(prepared.price.cost),
        )?
        else {
            return Ok(false);
        };
        self.commit_app_fusion(player, target, link_from, prepared, generation)
    }

    fn commit_app_fusion(
        &mut self,
        player: Pid,
        target: Iid,
        link_from: Iid,
        prepared: PreparedAppFusion,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(_) = self.find_instance(target).filter(|(p, _)| *p == player) else {
            self.insert_known_card(
                prepared.zone,
                prepared.index,
                prepared.card,
                KnownIdentity::PUBLIC,
            );
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        #[cfg(test)]
        let priced_by = if crate::trace::enabled() {
            let priced = self.digivolve_pricing_sources(
                player,
                if matches!(prepared.zone, ZoneId::Trash(_)) {
                    DigivolveOrigin::Trash
                } else {
                    DigivolveOrigin::Hand
                },
                &[target],
                &[],
                self.registry.get(&prepared.card),
                true,
            );
            self.finish_op_query(priced)?
        } else {
            Vec::new()
        };
        let Some(link_card) = self.take_declared_card(
            ZoneId::Under(link_from, UnderPile::Links),
            prepared.link_index,
        ) else {
            self.insert_known_card(
                prepared.zone,
                prepared.index,
                prepared.card,
                KnownIdentity::PUBLIC,
            );
            self.refuse(Some(link_from), FailReason::NothingToPlace);
            return Ok(false);
        };
        self.pay_cost(player, prepared.price.cost)?;
        self.consume_digivolve_one_shots(Some(target), &prepared.price);
        let before = vec![
            crate::FieldCard::in_battle(self.game, self.registry, target)
                .and_then(|card| card.effective_level().raw()),
        ];
        let from = self.top_face(target);
        self.insert_stack_card(target, usize::MAX, StackCard::up(link_card));
        self.events.push(ClientEvent::Digivolved {
            card: CardRef {
                iid: Some(target),
                card: Some(prepared.card.number().clone()),
            },
            from,
        });
        self.insert_stack_card(target, usize::MAX, StackCard::up(prepared.card));
        let levels = self.completed_digivolution_levels(before, target);
        self.apply_sequence(vec![Op::Draw { player, n: 1 }], None, player, generation)?;
        self.emit_digivolved(target, false, false, false, Some(levels), false, generation)?;
        #[cfg(test)]
        for card in priced_by {
            crate::trace::record_field("digivolve_cost", card);
        }
        Ok(true)
    }

    /// Remove a battle instance by iid and return its stack (links discarded to trash —
    /// §8-2-2-1-2 link cards are trashed when a card becomes a digivolution card). Empty
    /// vec if not found.
    pub(super) fn take_instance_stack(&mut self, iid: Iid) -> Result<Vec<StackCard>, NeedDecision> {
        if let Some((p, ix)) = self.find_instance(iid) {
            // DNA/DigiXros material consumption is predominantly a player action (Q1931), so the
            // source's face-down slots are noted with `by_effect = false` (the cause-agnostic
            // `DigivolutionCardTrashed` broadcast still fires; only the rare M1 self-reactor of a
            // face-down card under an EFFECT-driven DNA source under-fires — no callers thread
            // their cause here today).
            // Earlier DNA sources are detached; the merge has not completed.
            let removed = self.remove_battle_instance(p, ix, PileExit::KeepFaces);
            let mut inst = self.finish_op_query(removed)?;
            for slot in &mut inst.stack {
                slot.card.renew();
            }
            self.trash_or_remove_stack(p, inst.links); // §8-2-2-1-2
            // §8-2-2: the source's whole pile — face-down cards included, each keeping its face —
            // becomes digivolution cards of the DNA-digivolved Digimon.
            Ok(inst.stack)
        } else {
            Ok(Vec::new())
        }
    }

    /// The ONE place a digivolution spends the one-shots that priced it. Kept apart from
    /// the pricing itself because the standard §8-1 executor prices its lines BEFORE the player
    /// picks one and pays much later — but every executor must still burn through this, or the
    /// "which one-shots did this digivolve spend" answer forks in two.
    /// `bind` is the instance that owes an M9 end-of-turn return, or `None` when the caller cannot
    /// name one yet (a §8-2 DNA digivolve mints a fresh iid only after the merge — see
    /// Backlog; today no `return_at_eot` card reaches the DNA path).
    fn consume_digivolve_one_shots(&mut self, bind: Option<Iid>, priced: &DigivolvePrice) {
        if priced.burns_flat_one_shot {
            self.game.next_digivolve_discount = 0;
        }
        if priced.burns_cond_one_shot {
            self.game.next_digivolve_discount_cond = None;
            let by = std::mem::take(&mut self.game.next_digivolve_return_effects);
            // M9 (BT5-109): bind the deferred end-of-turn return to THIS digivolving
            // instance ("return the Digimon that digivolved this way to the deck bottom"). Drained
            // at the genuine handover (`advance_phase`); the iid survives the stack merge.
            if priced.cond_returns_at_eot
                && let Some(iid) = bind
            {
                let sources: Vec<_> = if by.is_empty() {
                    vec![None]
                } else {
                    by.into_iter().map(Some).collect()
                };
                for by in sources {
                    let controller = by.as_ref().map_or(self.game.turn, |by| by.controller);
                    self.game
                        .pending_eot_returns
                        .push(crate::state::PendingReturn {
                            iid,
                            controller,
                            by,
                        });
                }
            }
        }
    }

    pub(super) fn digivolve(
        &mut self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        from_effect: bool,
    ) -> Result<bool, NeedDecision> {
        self.digivolve_with_payment(
            player,
            hand_idx,
            target,
            from_effect,
            Payment::FULL,
            LineQuery::PLAIN,
            0,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(super) fn digivolve_with_payment(
        &mut self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        from_effect: bool,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(prepared) = self.prepare_hand_digivolve(
            player,
            hand_idx,
            target,
            from_effect,
            payment,
            line_query,
            generation,
        )?
        else {
            return Ok(false);
        };
        let target = prepared.target;
        if let Some(price) = &prepared.price {
            self.pay_cost(player, price.cost)?;
            self.consume_digivolve_one_shots(Some(target), price);
        }
        let read_as_digimon = prepared.source_read_as_digimon;
        let stacked = self.do_digivolve_stack(
            player,
            prepared.card,
            target,
            false,
            from_effect,
            read_as_digimon,
            generation,
        )?;
        #[cfg(test)]
        if stacked {
            if let Some(card) = prepared.granted_by {
                crate::trace::record_field("digivolve_line", card);
            }
            for card in prepared.priced_by {
                crate::trace::record_field("digivolve_cost", card);
            }
            if prepared.reduction_denied {
                crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                    holder != player && matches!(lock, RuleLock::OpponentDigivolveCostReduction)
                });
            }
        }
        Ok(stacked)
    }

    /// §8-1-2-1: the player picks which satisfied requirement this digivolution uses. `payment`
    /// only reaches the LABELS — the line's own cost stays the cost, and a waived payment must not
    /// show up as a number the player is about to hand over.
    fn choose_digivolve_requirement(
        &mut self,
        player: Pid,
        into: &CardDef,
        mut lines: Vec<DigivolveLine>,
        target: Iid,
        payment: DigivolvePayment,
    ) -> Result<Option<DigivolveLine>, NeedDecision> {
        lines.sort_by_key(|line| line.cost);
        let mut groups: Vec<DigivolveLine> = Vec::new();
        for line in lines {
            if !groups
                .iter()
                .any(|group| same_digivolve_requirement(into, group.requirement, line.requirement))
            {
                groups.push(line);
            }
        }
        if groups.len() <= 1 {
            return Ok(groups.first().copied());
        }
        let reduction_locked =
            self.read_query(|reader| reader.digivolve_cost_reduction_suppressed(player))?;
        let payment = self.read_query(|reader| {
            payment.resolve(reader.board, reader.registry, target, reduction_locked)
        })?;
        let labels = groups
            .iter()
            .map(|&line| {
                digivolve_requirement_label(into, line, self.registry, payment, reduction_locked)
            })
            .collect();
        // Special routes can change how the source is treated or consume a granted condition.
        let ordinary = groups.iter().all(|line| {
            matches!(line.requirement, DigivolveRequirement::Printed(_))
                && line.granted_by.is_none()
        });
        let selected = self.ask_digivolve_cost(
            player,
            labels,
            Some(into.number.into()),
            DIGIVOLVE_REQUIREMENT_PROMPT.text().clone(),
            ordinary.then_some(0),
        )?;
        Ok(groups.get(selected).copied())
    }

    #[allow(clippy::too_many_arguments)]
    fn prepare_hand_digivolve(
        &mut self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        from_effect: bool,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        generation: u32,
    ) -> Result<Option<PreparedDigivolve>, NeedDecision> {
        self.with_payment_preparation(
            player,
            |sim| {
                sim.prepare_hand_digivolve_inner(
                    player,
                    hand_idx,
                    target,
                    from_effect,
                    payment,
                    line_query,
                    generation,
                )
            },
            |prepared| prepared.price.as_ref().map(|price| price.cost),
        )
    }

    #[allow(clippy::too_many_arguments)] // The three axes ride along with the slot they act on.
    fn prepare_hand_digivolve_inner(
        &mut self,
        player: Pid,
        hand_idx: usize,
        mut target: Iid,
        from_effect: bool,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        generation: u32,
    ) -> Result<Option<PreparedDigivolve>, NeedDecision> {
        let query = self.next_read_query();
        let reads = self.query_reads(Some(query));
        // §6-5/§8-1: gather the satisfied-line costs (no-op if illegal). A player `Action::Digivolve`
        // (`from_effect == false`) enforces the §6-5 turn/Main-phase gate; an effect-driven digivolve
        // (`Op::EffectDigivolveFromHand`, `from_effect == true`) resolves in its own trigger
        // window (any phase — e.g. BT22-101 Kyoko on the Unsuspend phase) so it uses the ungated
        // line-matching directly.
        if self.query_is_armed(Some(query)) {
            if (!from_effect && (player != self.game.turn || self.game.phase != Phase::Main))
                || self
                    .find_field_instance(target)
                    .is_none_or(|(p, _, _)| p != player)
            {
                self.refuse(Some(target), FailReason::NotEligible);
                return Ok(None);
            }
            if self.read_op_query(|reader| reader.restricted(target, Restriction::Digivolve))? {
                self.refuse(Some(target), FailReason::Prohibited);
                return Ok(None);
            }
            // Printed Tamer-source lines remain legal under the breeding lock.
            if self.read_query_with(reads.as_ref(), |r| r.digivolve_locked_by_breeding(player))?
                && crate::FieldCard::at(self.game, self.registry, target)
                    .is_some_and(|c| !c.is_tamer())
            {
                self.refuse(Some(target), FailReason::Prohibited);
                return Ok(None);
            }
            self.read_query_with(reads.as_ref(), |r| {
                r.hand_card(player, hand_idx).map(|_| ())
            })?;
        }
        let costs = if from_effect {
            self.read_query_with(reads.as_ref(), |r| {
                r.digivolve_line_costs(player, hand_idx, target, line_query)
            })?
        } else {
            self.read_query_with(reads.as_ref(), |r| {
                r.digivolve_costs(player, hand_idx, target, line_query)
            })?
        };
        if costs.is_empty() {
            // A3 (BT13-007): the source DOES satisfy the hand card's printed line and still no
            // line was offered — the breeding lock is why; otherwise the line is simply unmet.
            let locked = self
                .read_query_with(reads.as_ref(), |r| r.digivolve_locked_by_breeding(player))?
                && self.game.players[player]
                    .hand
                    .get(hand_idx)
                    .is_some_and(|c| {
                        crate::sim::digivolve_line_accepts(
                            self.board(player),
                            self.registry,
                            target,
                            c,
                        )
                    });
            // The action was submitted and the lock really bit.
            #[cfg(test)]
            if locked {
                crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                    holder == player && matches!(lock, RuleLock::OwnDigivolveWhileBreeding)
                });
            }
            let source_locked = self.read_query_with(reads.as_ref(), |reader| {
                reader.restricted(target, Restriction::Digivolve)
            })?;
            let reason = if locked || source_locked {
                FailReason::Prohibited
            } else {
                FailReason::NotEligible
            };
            self.refuse(Some(target), reason);
            return Ok(None);
        }
        // No-panic guard: `target` must still be on a field. (removed the only reader of
        // the resolved position — the conditional one-shot's source-top snapshot now lives inside
        // `Reader::digivolve_price`, which resolves it itself.)
        if self.find_field_instance(target).is_none() {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(None);
        }
        let Some(into) = self.game.players[player]
            .hand
            .get(hand_idx)
            .and_then(|card| self.registry.get(card))
        else {
            return Ok(None);
        };
        let spirit_cost = into
            .digivolve_onto_tamer
            .iter()
            .find_map(|spirit| match spirit.cost {
                SpiritCost::PlaceCards { count, pred } => Some((count, pred)),
                _ => None,
            });
        // Ordinary §8-1 declaration chooses its requirement before reserving the hand card.
        // Q1680's permission cost instead precedes the Spirit source/requirement choice.
        let selected = if spirit_cost.is_none() {
            let Some(line) =
                self.choose_digivolve_requirement(player, into, costs, target, payment)?
            else {
                return Ok(None);
            };
            Some(line)
        } else {
            None
        };
        // Only mutations after the probed answer are speculative. A declaration already
        // visible at the current question belongs to the retained history.
        let reservation_before = self
            .probe
            .as_ref()
            .filter(|probe| probe.hidden_stop && probe.after_answer(self.used))
            .map(|_| {
                (
                    self.game.clone(),
                    self.events.len(),
                    self.refusals.len(),
                    self.notes.len(),
                    self.loop_births.clone(),
                    self.loop_execution.checkpoint(),
                )
            });
        self.disclose_cards(ZoneId::Hand(player), &[hand_idx], Recipients::Public)?;
        let Some(card) = self.take_declared_card(ZoneId::Hand(player), hand_idx) else {
            self.refuse(Some(target), FailReason::NothingToPlace);
            return Ok(None);
        };
        let Some(into) = self.registry.get(&card) else {
            self.insert_known_card(ZoneId::Hand(player), hand_idx, card, KnownIdentity::PUBLIC);
            return Ok(None);
        };
        let reserved = self
            .probe
            .as_ref()
            .filter(|probe| probe.hidden_stop)
            .map(|_| (self.game.clone(), self.events.len()));
        let result = (|| {
            let mut spirit_paid = false;
            if let Some((count, pred)) = spirit_cost {
                let normal_sources = self.read_query(|reader| {
                    reader.spirit_declaration_sources(
                        player,
                        into,
                        card.identity.cid,
                        from_effect.then_some(target),
                        false,
                    )
                })?;
                let available = self.read_query(|reader| {
                    reader.spirit_place_available(player, count, pred, card.identity.cid)
                })?;
                let pay = available
                    && (normal_sources.is_empty()
                        || self.ask_yesno_labeled(player, &card, &SPIRIT_PERMISSION_PROMPT)?);
                if pay {
                    if !self.pay_spirit_place_cost(player, count, pred, card.identity.cid)? {
                        self.insert_known_card(
                            ZoneId::Hand(player),
                            hand_idx,
                            card,
                            KnownIdentity::PUBLIC,
                        );
                        return Ok(None);
                    }
                    spirit_paid = true;
                }
                // Q1680/1685: the completed cost admits both Digimon and Tamer sources.
                // An effect's previously specified source is binding (Q1686/1687).
                let sources = self.read_query(|reader| {
                    reader.spirit_declaration_sources(
                        player,
                        into,
                        card.identity.cid,
                        from_effect.then_some(target),
                        spirit_paid,
                    )
                })?;
                let Some(chosen) =
                    self.choose_required_labeled(player, sources, &card, &SPIRIT_SOURCE_PROMPT)?
                else {
                    self.insert_known_card(
                        ZoneId::Hand(player),
                        hand_idx,
                        card,
                        KnownIdentity::PUBLIC,
                    );
                    return Ok(None);
                };
                target = chosen;
            }
            let chosen = if let Some(selected) = selected {
                selected
            } else {
                let lines = self.read_query(|reader| {
                    let mut lines = reader.digivolve_card_lines(
                        player,
                        into,
                        target,
                        card.identity.cid,
                        spirit_paid,
                        line_query,
                    );
                    if !spirit_paid {
                        lines.retain(|line| {
                            !matches!(line.requirement, DigivolveRequirement::Spirit(..))
                        });
                    }
                    lines
                })?;
                let Some(chosen) =
                    self.choose_digivolve_requirement(player, into, lines, target, payment)?
                else {
                    self.insert_known_card(
                        ZoneId::Hand(player),
                        hand_idx,
                        card,
                        KnownIdentity::PUBLIC,
                    );
                    return Ok(None);
                };
                chosen
            };
            #[cfg(test)]
            let granted_by = chosen.granted_by;
            let source_treatment =
                line_source_treatment(target, into, chosen.requirement, line_query.source);
            let reduction = self.poll_would_digivolve(
                player,
                target,
                &card,
                DigivolveOrigin::Hand,
                source_treatment.clone(),
                generation,
            )?;
            if self.game.result.is_some() {
                self.insert_known_card(ZoneId::Hand(player), hand_idx, card, KnownIdentity::PUBLIC);
                return Ok(None);
            }
            let price_result = self.read_query(|reader| {
                let fresh = reader.digivolve_card_lines(
                    player,
                    into,
                    target,
                    card.identity.cid,
                    spirit_paid,
                    line_query,
                );
                let line = fresh.iter().find(|line| {
                    same_digivolve_requirement(into, chosen.requirement, line.requirement)
                })?;
                if !payment.pays() {
                    return Some(None);
                }
                let locked = reader.digivolve_cost_reduction_suppressed(player);
                let base = match payment.resolve(reader.board, reader.registry, target, locked) {
                    Payment::PrintedCost { discount } => {
                        line.base.saturating_sub(if locked { 0 } else { discount })
                    }
                    Payment::Specified(amount) => {
                        let surcharge = reader.opponent_digivolve_surcharge(
                            player,
                            &[target],
                            source_treatment.as_slice(),
                        );
                        amount.saturating_add(surcharge)
                    }
                    Payment::WithoutPaying => return Some(None),
                };
                Some(Some(reader.digivolve_price(
                    player,
                    DigivolveOrigin::Hand,
                    &[target],
                    source_treatment.as_slice(),
                    into,
                    base.saturating_sub(if locked { 0 } else { reduction }),
                )))
            });
            let price = price_result?;
            let Some(price) = price.filter(|price| {
                price
                    .as_ref()
                    .is_none_or(|price| self.preparation_can_pay(player, price.cost))
            }) else {
                self.insert_known_card(ZoneId::Hand(player), hand_idx, card, KnownIdentity::PUBLIC);
                return Ok(None);
            };
            #[cfg(test)]
            let priced_by = if payment.pays() && crate::trace::enabled() {
                self.digivolve_pricing_sources(
                    player,
                    DigivolveOrigin::Hand,
                    &[target],
                    source_treatment.as_slice(),
                    Some(into),
                    true,
                )?
            } else {
                Vec::new()
            };
            #[cfg(test)]
            let reduction_denied = self.read_query(|reader| {
                payment.pays()
                    && reader.digivolve_cost_reduction_suppressed(player)
                    && ((reader.game.next_digivolve_discount > 0
                        && reader
                            .digivolving_source_is_digimon(target, source_treatment.as_slice()))
                        || {
                            let mut total = 0;
                            reader.for_each_digivolve_cost_mod(
                                player,
                                DigivolveOrigin::Hand,
                                target,
                                source_treatment.as_slice(),
                                into,
                                |_, delta| total += delta,
                            );
                            total > 0
                        })
            })?;
            Ok(Some(PreparedDigivolve {
                target,
                card,
                price,
                source_read_as_digimon: line_reads_source_as_digimon(
                    into,
                    chosen.requirement,
                    line_query.source,
                ),
                #[cfg(test)]
                granted_by,
                #[cfg(test)]
                priced_by,
                #[cfg(test)]
                reduction_denied,
            }))
        })();
        if result.is_err() && self.probe.as_ref().is_some_and(|probe| probe.hidden_exit) {
            // Restore only a still-unfinished reservation; an actual cost or Would child
            // keeps its public prefix instead of rewinding that completed processing.
            if reserved.as_ref().is_some_and(|(game, events)| {
                game.board_eq(self.game) && *events == self.events.len()
            }) && let Some((game, events, refusals, notes, births, execution)) =
                reservation_before
            {
                *self.game = game;
                self.loop_births = births;
                self.loop_execution.rollback(execution);
                self.events.truncate(events);
                self.refusals.truncate(refusals);
                self.notes.truncate(notes);
            }
            if let Some(probe) = self.probe.as_mut() {
                probe.hidden_rollback_frame = None;
            }
        }
        result
    }

    /// The cards whose COST FIELDS moved this digivolution's price — the source top
    /// card's `digivolve_cost_mods` (ST10-04) and the opponent's under-card
    /// `opponent_digivolve_surcharge` (M3). Both go through the same functions the PRICING used,
    /// so the attribution cannot drift from what was actually charged.
    ///
    /// (362-04): `sources` mirrors [`Reader::digivolve_price`] — one for the
    /// single-source executors, two for a §8-2 DNA digivolve (each source's own printed Σ fired).
    /// The surcharge half runs only when `surcharge_priced`: the standard §8-1 line
    /// (`digivolve_costs`), DNA and burst costs fold the surcharge into their base.
    /// App fusion (`app_fusion_plan`) does not yet charge it; credit only callers
    /// whose actual quoted base included that surcharge.
    #[cfg(test)]
    fn digivolve_pricing_sources(
        &mut self,
        player: Pid,
        origin: DigivolveOrigin,
        sources: &[Iid],
        source_treatments: &[DigivolveSourceTreatment],
        into: Option<&CardDef>,
        surcharge_priced: bool,
    ) -> Result<Vec<&'static str>, NeedDecision> {
        self.read_query(|reader| {
            let mut out = Vec::new();
            if let Some(into) = into
                && !reader.digivolve_cost_reduction_suppressed(player)
            {
                for &target in sources {
                    reader.for_each_digivolve_cost_mod(
                        player,
                        origin,
                        target,
                        source_treatments,
                        into,
                        |def, delta| {
                            if delta > 0 {
                                out.push(def.definition().number);
                            }
                        },
                    );
                }
            }
            if surcharge_priced {
                let matches = reader.surcharge_matches_source(sources, source_treatments);
                reader.for_each_opponent_surcharge_source(player, matches, |d| {
                    out.push(d.definition().number)
                });
            }
            out
        })
    }

    /// BT21-091: a Tamer digivolves without paying the cost using a printed requirement.
    /// Use the same declaration, chosen-route facts, Would window, and live revalidation as
    /// other effect digivolutions. Waiving memory does not skip optional effect costs.
    pub(super) fn spirit_evolve_by_effect(
        &mut self,
        controller: Pid,
        target: Iid,
        hand_index: usize,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        if !self.read_query(|reader| {
            reader
                .board
                .battle(controller)
                .any(|source| source.iid() == target)
                && reader
                    .board
                    .live_field_top(reader.registry, target)
                    .is_some_and(|source| source.is_tamer())
        })? {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(false);
        }
        let stacked = self.digivolve_from_printed_source(
            controller,
            target,
            ZoneId::Hand(controller),
            hand_index,
            Payment::WithoutPaying,
            LineQuery::EFFECT,
            None,
            generation,
        )?;
        #[cfg(test)]
        if stacked
            && let Some(card) = self.game.players[controller]
                .battle
                .iter()
                .find(|source| source.iid == target)
                .and_then(|source| source.stack_top())
        {
            crate::trace::record_field("digivolve_line", card);
        }
        Ok(stacked)
    }

    /// M2 (BT7-112 Susanoomon): pay a place-cards SpiritCost — the controller chooses
    /// EXACTLY `count` cards (each `pred`-matching) from hand+trash and places them at the deck
    /// bottom, revealed (Q1684 "all or none" / Q1691 revealed / Q1682-1683 any mix). Presents the
    /// eligible cards as a single combined list (hand first, then trash); the chosen indices map back
    /// to their `(zone, card)` source for the move. A pause unwinds the whole draft and replays
    /// (the hand-removed digivolving card is replayed too). No-op if fewer than `count` eligible
    /// (defensive — the line wasn't offered).
    fn pay_spirit_place_cost(
        &mut self,
        player: Pid,
        count: u8,
        pred: fn(LiveCard<'_>) -> bool,
        incoming: Cid,
    ) -> Result<bool, NeedDecision> {
        self.probe_read_zone(ZoneId::Hand(player))?;
        let sources =
            self.read_query(|reader| reader.spirit_place_candidates(player, pred, incoming))?;
        let options: Vec<CardId> = sources.iter().map(|(_, _, c)| c.clone()).collect();
        let Some(chosen) = self
            .choose_exact_cards_labeled(
                player,
                options,
                count as usize,
                "Spirit Evolution",
                &SPIRIT_PLACE_PROMPT,
            )
            .map_err(|mut question| {
                if let DecisionKind::ChooseCards { zones, .. } = &mut question.0.kind {
                    *zones = sources
                        .iter()
                        .map(|(zone, _, _)| {
                            if *zone == Zone::Trash {
                                CardZone::Trash
                            } else {
                                CardZone::Hand
                            }
                        })
                        .collect();
                }
                question
            })?
        else {
            return Ok(false); // fewer than `count` eligible (defensive)
        };
        // Map chosen indices back to `(zone, card)` and place them at the deck bottom.
        let cards: Vec<(Zone, usize)> = chosen
            .iter()
            .filter_map(|&i| sources.get(i).map(|(zone, index, _)| (*zone, *index)))
            .collect();
        let applied = self.apply_sequence(
            vec![Op::PlaceCardsOnDeckBottom {
                order: PlacementOrder::Choose,
                player,
                cards,
            }],
            None,
            player,
            0,
        )?;
        Ok(applied.cost_paid())
    }

    /// Q3350 (EX2-064 Alice McCoy) / §8-1-2-6: TRUE when the digivolving SOURCE is no longer on
    /// any field after the §15-8-5 `WouldDigivolve` window closed — a responder's "by X" cost may
    /// remove the source itself (EX2-064 deletes "1 of your Digimon", a set that does not exclude
    /// it). The digivolution then cannot continue: the caller returns the revealed card to the
    /// zone it came from and the run ends — nothing is stacked and NOTHING is paid. §8-1-2-6 is
    /// the general rule ("if no longer digivolvable after reveal, the card returns to origin;
    /// memory doesn't move"), and Q3350 spells it out for this exact case ("the level 6 card
    /// returns to your hand … no digivolution cost is paid"). Every caller therefore checks this
    /// BEFORE the memory payment and before any pricing one-shot is consumed — an unconsummated
    /// digivolution burns no ＜Delay＞, on the same reading as Q1038's "does not activate".
    fn digivolve_aborted_by_window(&self, target: Iid) -> bool {
        self.find_field_instance(target).is_none()
    }

    /// §15-8-5 immediate poll for a standard or effect-driven hand/trash digivolution.
    /// The source, other friendly field cards and the incoming hand card may all perform
    /// ordinary processing through the same RunSite. Successful ReduceDigivolveCost replacements
    /// sum; a reduction lock denies only the reduction, after the chosen cost has resolved.
    /// Responders are re-validated because an earlier step may have removed their carrier.
    ///
    /// (§3-4-7-3, Q1038): a BREEDING-area source closes the whole window — all three
    /// responder pools AND the pool-4 BT3-103 ＜Digisorption＞ window polled below (which is
    /// likewise neither applied nor consumed, on the same §3-4-7-4 reading as the ＜Delay＞
    /// one-shot). Only pool-1 used to self-gate, and by accident — `collect_responders` happens to
    /// scan `battle` only. The others read the digivolving instance's zone nowhere, so another
    /// card's reducer (BT2-088 Taiga — the exact card Q1038 answers) and the in-hand card's
    /// ＜Digisorption＞ both priced breeding digivolutions. One early return states the rule once.
    pub(super) fn poll_would_digivolve(
        &mut self,
        player: Pid,
        target: Iid,
        into: &CardInstance,
        origin: DigivolveOrigin,
        treatment: Option<DigivolveSourceTreatment>,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        self.poll_would_digivolve_sources(
            player,
            &[target],
            into,
            origin,
            false,
            treatment.as_slice(),
            generation,
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn poll_would_digivolve_sources(
        &mut self,
        player: Pid,
        sources: &[Iid],
        into: &CardInstance,
        origin: DigivolveOrigin,
        dna: bool,
        source_treatments: &[DigivolveSourceTreatment],
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        let root = self.begin_immediate_cause();
        let result = (|| {
            let Some(&first) = sources.first() else {
                return Ok(0);
            };
            if sources
                .iter()
                .any(|&iid| crate::state::digivolve_source_in_breeding(self.game, iid))
            {
                return Ok(0);
            }
            let digimon_sources = self.read_query(|reader| {
                sources
                    .iter()
                    .copied()
                    .filter(|&iid| reader.digivolving_source_is_digimon(iid, source_treatments))
                    .collect::<Vec<_>>()
            })?;
            let event = |iid| Event::WouldDigivolve {
                iid,
                into: into.number().clone(),
                origin,
                digimon_sources: digimon_sources.clone(),
                source_treatments: source_treatments.to_vec(),
                sources: sources.to_vec(),
                dna,
            };
            // Each original source receives its own subject, while the ordinary field and
            // incoming pools are appended only once for this single digivolution.
            let mut responders = Vec::new();
            for &iid in sources {
                let ev = event(iid);
                responders.extend(
                    self.read_query(|reader| reader.collect_responders(&ev, Category::Immediate))?
                        .into_iter()
                        .map(|r| (r, ev.clone())),
                );
            }
            responders.extend(
                self.would_digivolve_other_field_responders(player, sources)
                    .into_iter()
                    .map(|r| (r, event(first))),
            );
            responders.extend(
                self.would_digivolve_on_card_responders(into, player)
                    .into_iter()
                    .map(|r| (r, event(first))),
            );
            responders.extend(
                self.would_digivolve_security_responders(player)
                    .into_iter()
                    .map(|r| (r, event(first))),
            );
            // Incoming boxes enforce their own printed origin. Q1914 permits reductions during
            // trash evolution when their activation conditions hold; Digisorption remains Hand-only.
            // Granted next-digivolution windows likewise keep their own conditions (Q3263/3264).
            // The digivolving Digimon's EFFECTIVE colours + level for the window match / trash-cost.
            let mut colors = Vec::new();
            for &iid in &digimon_sources {
                let source_colors = self.read_query(|reader| {
                    reader.digivolving_source_colors(iid, source_treatments)
                })?;
                for color in source_colors {
                    if !colors.contains(&color) {
                        colors.push(color);
                    }
                }
            }
            let from_level = if dna {
                None
            } else {
                self.read_query(|reader| reader.digivolving_source_level(first, source_treatments))?
            };
            let mut window = if digimon_sources.is_empty() {
                None
            } else {
                self.take_digisorption_window(&colors, from_level, into)
            };
            let mut reduction: i32 = 0;
            let mut declined = [false; 2];
            loop {
                if self.game.result.is_some() {
                    break;
                }
                let mut candidates =
                    self.immediate_candidates(responders.iter().map(|(r, event)| (r, event)))?;
                let payment = match window.as_ref() {
                    Some(window) => self.digisorption_payment(player, &colors, window)?,
                    None => None,
                };
                if payment.is_some()
                    && let Some(window) = &window
                {
                    candidates.push(triggers::ImmediateCandidate {
                        position: responders.len(),
                        controller: player,
                        source: window.source.clone(),
                        option: ReactionOption {
                            effect_ref: None,
                            card: window.source.clone(),
                            copy_position: None,
                            iid: None,
                            label: ReactionLabel::Effect(EffectTiming::from_when(
                                When::WouldDigivolve,
                            )),
                            inherited_from: None,
                            link: false,
                            granted: false,
                            granter: None,
                        },
                    });
                }
                let Some((position, gate)) = self.select_immediate(
                    candidates,
                    &mut declined,
                    &triggers::IMMEDIATE_REACTIONS,
                )?
                else {
                    break;
                };
                if position == responders.len() {
                    if let (Some(window), Some(payment)) = (window.take(), payment) {
                        reduction =
                            reduction.saturating_add(self.pay_digisorption_window(
                                player, window, payment, gate, generation,
                            )?);
                    }
                    continue;
                }
                let (r, event) = responders.remove(position);
                // An earlier responder's cost ops may have removed the carrier from the field.
                if r.iid.is_some_and(|id| self.find_instance(id).is_none()) {
                    continue;
                }
                let Some(eff) = self.resolve(&r.source, r.effect_idx) else {
                    continue;
                };
                if self.at_cap(&r.source, r.effect_idx, eff, r.origin.clone()) {
                    continue; // §15-14-1: already used this turn
                }
                // An on-field run displays its current face. Keep the printed source too, so a
                // continuation can still name its effect after its own cost removes the carrier.
                let off_field = Some(r.source.clone());
                let mut site = RunSite::new(eff, r.iid, off_field, r.controller, event.clone());
                if matches!(r.anchor, Some(ZoneAnchor::Security { .. })) {
                    let Some(slot) = self.security_responder_slot(&r) else {
                        continue;
                    };
                    site = site.at_security(slot, self.game);
                }
                let source = r
                    .effect_source(eff, self.board(self.game.turn), self.registry)
                    .acting_as(site.self_iid, None)
                    .with_source_fallback(self.board(self.game.turn), self.registry);
                let result = self.apply_in_run(&site, |sim| {
                    let (outcome, _) = sim.run_activated_at(
                        &site,
                        gate,
                        Activation::Responder {
                            source: &r.source,
                            index: r.effect_idx,
                            origin: r.origin.clone(),
                        },
                        source,
                    )?;
                    let (outcome, chain) = sim.resolve_body(outcome, &site, |sim, ops| {
                        sim.apply_sequence(ops, Some(source), r.controller, generation)
                    })?;
                    if let Some(crate::PendingReplacement {
                        cost_sequence: cost,
                        replace,
                    }) = outcome.accept(sim, ReplacementWindow::DigivolveCost)
                    {
                        // Only a digivolve-cost reduction is meaningful in this window; a mis-scoped
                        // replacement is skipped without paying its cost or burning its OPT.
                        let Replace::ReduceDigivolveCost(n) = replace else {
                            return Ok(());
                        };
                        // The reduction is folded into a local below, and a reducer with no "by X"
                        // cost emits no op at all — so this card's whole effect would be invisible to
                        // the coverage trace. An ACCEPTED replacement is this effect's board result;
                        // record it as one.
                        #[cfg(test)]
                        crate::trace::record(
                            "RPL",
                            Some(&format!("{}#{}", r.source, r.effect_idx)),
                            &Replace::ReduceDigivolveCost(n),
                        );

                        // §15-7-2 / §16-10: pay the "by X" cost now; once paid the reduction is
                        // mandatory. Then keep polling — overlapping instances all apply.
                        // Name the reducer before its cost's facts land (a "by trashing
                        // …" cost read as a causeless trash without it).

                        // (§15-7-2): reduce only when the cost went through in full.
                        let had_cost = !cost.is_empty();
                        let Some(applied) =
                            sim.apply_replacement_cost(cost, source, r.controller, generation)?
                        else {
                            return Ok(());
                        };
                        if !applied.cost_paid() {
                            // §15-7-2: a reduction whose cost was not executed is not granted — say so,
                            // or the full cost that follows reads as if the card never answered.
                            let (actor, _) = sim.prevent_src(r.iid, &r.source, eff.active_at);
                            sim.say_processing_condition_unmet(actor, r.controller);
                            return Ok(());
                        }
                        // Q1285 / §15-7-5: a reduction lock does not forbid choosing or paying
                        // the optional processing condition. Ask AFTER payment: the cost may
                        // have removed the lock's source. Only the actual reduction is denied.
                        if let Some(block) =
                            sim.read_query(|r| r.digivolve_cost_reduction_block(player))?
                        {
                            sim.note_suppressed_replacement(
                                &site,
                                chain,
                                had_cost,
                                (n > 0).then_some(block),
                            );
                            #[cfg(test)]
                            crate::state::note_rule_lock(sim.game, sim.registry, |lock, holder| {
                                holder != player
                                    && matches!(lock, RuleLock::OpponentDigivolveCostReduction)
                            });
                        } else {
                            // Reduce cannot smuggle in a surcharge.
                            reduction = reduction.saturating_add(n.max(0));
                        }
                    }
                    Ok(())
                });
                self.finish_site(&site, result)?;
            }
            Ok(reduction)
        })();
        self.finish_immediate_cause(root);
        result
    }

    fn take_digisorption_window(
        &mut self,
        colors: &[Color],
        level: Option<u8>,
        into: &CardId,
    ) -> Option<crate::state::DigisorptionWindow> {
        let window = self.game.next_digisorption_window.as_ref()?;
        let matches = window.color.is_none_or(|c| colors.contains(&c))
            && window.from_level.is_none_or(|l| level == Some(l))
            && window
                .to_level
                .is_none_or(|l| self.registry.get(into).and_then(|d| d.level.raw()) == Some(l));
        // The first matching declaration consumes the offer even if its cost cannot be paid.
        matches
            .then(|| self.game.next_digisorption_window.take())
            .flatten()
    }

    fn digisorption_payment(
        &mut self,
        player: Pid,
        colors: &[Color],
        window: &crate::state::DigisorptionWindow,
    ) -> Result<Option<DigisorptionPayment>, NeedDecision> {
        match window.cost {
            crate::state::DigisorptionCost::SuspendDigimon => {
                let source = self.registry.get(&window.source);
                let candidates = self.read_query(|r| {
                    crate::card_def::digisorption_suspend_candidates(
                        r.board.for_viewer(player),
                        r.registry,
                        player,
                        source,
                        Some(EffectSource::effect(&window.source, BoxIdx::Effect(0))),
                    )
                })?;
                Ok((!candidates.is_empty()).then_some(DigisorptionPayment::Suspend(candidates)))
            }
            crate::state::DigisorptionCost::TrashHandDigimonMatchingColor => {
                self.probe_read_zone(ZoneId::Hand(player))?;
                let candidates: Vec<_> = self
                    .game
                    .players
                    .get(player)
                    .into_iter()
                    .flat_map(|owner| owner.hand.iter().enumerate())
                    .filter(|(_, card)| {
                        self.registry.get(card).is_some_and(|def| {
                            def.card_type == CardType::Digimon
                                && def.colors.iter().any(|color| colors.contains(color))
                        })
                    })
                    .map(|(i, card)| (i, card.number().clone()))
                    .collect();
                Ok((!candidates.is_empty()).then_some(DigisorptionPayment::Trash(candidates)))
            }
        }
    }

    fn pay_digisorption_window(
        &mut self,
        player: Pid,
        window: crate::state::DigisorptionWindow,
        payment: DigisorptionPayment,
        gate: Option<bool>,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        let accepted = match gate {
            Some(accepted) => accepted,
            None => self.ask_yesno_labeled(player, &window.source, &window.gate)?,
        };
        if !accepted {
            return Ok(0);
        }
        let op = match payment {
            DigisorptionPayment::Suspend(candidates) => {
                let Some(iid) =
                    self.choose_required_labeled(player, candidates, &window.source, &window.pick)?
                else {
                    return Ok(0);
                };
                Op::SuspendForDigisorption { iid }
            }
            DigisorptionPayment::Trash(candidates) => {
                let cards = candidates.iter().map(|(_, card)| card.clone()).collect();
                let Some(chosen) = self.choose_exact_cards_labeled(
                    player,
                    cards,
                    1,
                    &window.source,
                    &window.pick,
                )?
                else {
                    return Ok(0);
                };
                let Some(&(index, _)) = chosen.first().and_then(|&index| candidates.get(index))
                else {
                    return Ok(0);
                };
                Op::TrashFromHand {
                    player,
                    indices: vec![index],
                }
            }
        };
        let applied = self.apply_effect_ops(
            vec![op],
            &window.source,
            BoxIdx::Effect(0),
            None,
            player,
            generation,
        )?;
        if self.game.result.is_some() || !applied.cost_paid() {
            return Ok(0);
        }
        // Q1285: a reduction lock does not forbid paying the optional cost.
        if self.read_query(|r| r.digivolve_cost_reduction_suppressed(player))? {
            #[cfg(test)]
            crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                holder != player && matches!(lock, RuleLock::OpponentDigivolveCostReduction)
            });
            Ok(0)
        } else {
            Ok(window.reduce.max(0))
        }
    }

    #[cfg(test)]
    fn poll_digisorption_window(
        &mut self,
        player: Pid,
        colors: &[Color],
        level: Option<u8>,
        into: &CardId,
        generation: u32,
    ) -> Result<i32, NeedDecision> {
        let Some(window) = self.take_digisorption_window(colors, level, into) else {
            return Ok(0);
        };
        let Some(payment) = self.digisorption_payment(player, colors, &window)? else {
            return Ok(0);
        };
        self.pay_digisorption_window(player, window, payment, None, generation)
    }

    /// N1 pool-2 (BT2-088 Taiga): the digivolving `player`'s OTHER battle-area instances'
    /// `When::WouldDigivolve` immediates (Top / Inherited / installed / link), i.e. a reducer
    /// printed on a DIFFERENT friendly card than the one digivolving. Mirrors
    /// `collect_responders`' inner loop but scoped to `player`'s board and EXCLUDING all `sources`
    /// (whose own immediates are already pool-1, each with its subject — never twice).
    /// `iid: Some(inst.iid)` so the responder loop re-validates the carrier and keys its OPT.
    fn would_digivolve_other_field_responders(
        &self,
        player: Pid,
        sources: &[Iid],
    ) -> Vec<Responder> {
        let mut out = Vec::new();
        let Some(player) = self.game.players.get(player) else {
            return out;
        };
        for inst in &player.battle {
            if !sources.contains(&inst.iid) {
                Reader::on(self.board(self.game.turn), self.registry).collect_field_responders(
                    When::WouldDigivolve,
                    Category::Immediate,
                    Some(inst.iid),
                    &mut out,
                );
            }
        }
        for responder in &mut out {
            responder.owned = false;
        }
        out
    }

    /// N1 pool-3 (BT2-045/047/050 ＜Digisorption＞): `When::WouldDigivolve` immediates printed on
    /// the IN-HAND card `into` being digivolved into (the card text "when one of your Digimon
    /// digivolves INTO THIS CARD from your hand"). An OFF-FIELD source — `iid: None`, so the
    /// responder loop's `find_instance` skip is bypassed, the `run` reads `into` as its source,
    /// and the §15-14-1 allowance belongs to that hand copy.
    ///
    /// Keyed `ActiveAt::Hand` — the zone the card is actually in while it is being digivolved into,
    /// and one the on-field sweeps (pools 1-2, `ActiveAt::{Top,Inherited,Link}`) can never produce.
    /// That is what keeps this pool DISJOINT from them: an ＜Digisorption＞ box was `ActiveAt::Top`
    /// until, so a second copy of the same card sitting on the field was swept up by the
    /// on-field pools carrying the same card number and effect index, and answered this window too —
    /// one digivolution took the reduction twice and asked for its cost twice. The merge point can
    /// see that the two differ — one carries `iid: None` — but not which of them is the LEGITIMATE
    /// answer: same card, same effect index, and only the box's wording says whether it meant the
    /// hand copy or the board one. A dedup rule there would have to guess, and guessing "prefer the
    /// off-field one" drops a real on-field reducer the moment its own card becomes a digivolve
    /// target. So the separation is declared where the wording is instead: `active_at`.
    /// A box that means "a Digimon of mine digivolves" stays on the field; a box that means "…into
    /// THIS card in my hand" belongs here. Mis-key one and it stops firing anywhere (on the field
    /// its own gate is false by construction) — which `cards::guard` catches at the mis-key rather
    /// than leaving to a card test that may not assert the reduction at all.
    /// Mirrors `Sim::would_be_played_on_card_responders`, keyed the same way for the same reason.
    fn would_digivolve_on_card_responders(
        &self,
        into: &CardInstance,
        player: Pid,
    ) -> Vec<Responder> {
        let mut out = Vec::new();
        if let Some(def) = self.registry.get(into) {
            for (idx, eff) in def.effects.iter().enumerate() {
                if eff.when == When::WouldDigivolve
                    && eff.active_at == ActiveAt::IncomingDigivolution
                {
                    out.push(Responder {
                        display_grant: None,
                        origin: Some(EffectOrigin::Card(into.identity)),
                        iid: None,
                        source: into.number().clone(),
                        effect_idx: idx,
                        controller: player,
                        owned: false,
                        granter: None,
                        granted_source: None,
                        anchor: None,
                    });
                }
            }
        }
        out
    }

    fn would_digivolve_security_responders(&self, player: Pid) -> Vec<Responder> {
        let Some(side) = self.game.players.get(player) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for (ix, slot) in side.security.iter().enumerate() {
            if !slot.faceup {
                continue;
            }
            let Some(card) = self.registry.get(&slot.card) else {
                continue;
            };
            for (effect_idx, effect) in card.effects.iter().enumerate() {
                if effect.when == When::WouldDigivolve
                    && effect.active_at == ActiveAt::Security
                    && crate::state::turn_scope_active(self.game.turn, player, effect.turn)
                {
                    out.push(Responder {
                        display_grant: None,
                        origin: Some(EffectOrigin::Card(slot.card.identity)),
                        iid: None,
                        source: slot.card.number().clone(),
                        effect_idx,
                        controller: player,
                        owned: false,
                        granter: None,
                        granted_source: None,
                        anchor: Some(ZoneAnchor::Security { owner: player, ix }),
                    });
                }
            }
        }
        out
    }

    pub(super) fn completed_digivolution_levels(
        &self,
        before: Vec<Option<u8>>,
        target: Iid,
    ) -> crate::state::DigivolutionLevels {
        crate::state::DigivolutionLevels {
            before,
            after: crate::FieldCard::at(self.game, self.registry, target)
                .and_then(|card| card.effective_level().raw()),
        }
    }

    /// Complete field digivolution once: stack, bonus draw, then zone-scoped self triggers.
    #[allow(clippy::too_many_arguments)] // The chosen line's reading rides with the stack move.
    pub(super) fn do_digivolve_stack(
        &mut self,
        player: Pid,
        card: CardInstance,
        target: Iid,
        from_trash: bool,
        by_effect: bool,
        source_read_as_digimon: bool,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((tp, zone, ix)) = self.find_field_instance(target) else {
            self.insert_card(ZoneId::Trash(player), usize::MAX, card);
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        let from = match zone {
            FieldZone::Battle => self.game.players[tp].battle[ix].top().cloned(),
            FieldZone::Breeding => self.game.players[tp].breeding[ix].top().cloned(),
        };
        self.events.push(ClientEvent::Digivolved {
            card: CardRef {
                iid: Some(target),
                card: Some(card.number().clone()),
            },
            from,
        });
        let before = vec![
            crate::FieldCard::at(self.game, self.registry, target)
                .and_then(|card| card.effective_level().raw()),
        ];
        self.insert_stack_card(target, usize::MAX, StackCard::up(card));
        let levels = self.completed_digivolution_levels(before, target);
        self.apply_sequence(vec![Op::Draw { player, n: 1 }], None, player, generation)?;
        self.emit_digivolved(
            target,
            false,
            from_trash,
            by_effect,
            Some(levels),
            source_read_as_digimon,
            generation,
        )?;
        Ok(true)
    }

    /// The fixed-cost (requirement-ignoring) digivolve's payment: `Specified(n)` pays `n` (plus any
    /// opponent surcharge). `WithoutPaying` pays nothing: Q4452 rules that "without paying" is not a
    /// reduction to 0; that it therefore leaves a parked one-shot reduction alone is inferred from
    /// §2-3-5-2 (nothing is paid, so nothing is reduced). `PrintedCost` has no meaning here.
    fn fixed_digivolve_payment(
        &mut self,
        target: Iid,
        payment: DigivolvePayment,
    ) -> Option<(i32, bool)> {
        match payment {
            Payment::Specified(cost) => Some((cost, false)),
            Payment::WithoutPaying => Some((0, true)),
            Payment::PrintedCost { .. } | Payment::PrintedCostLive { .. } => {
                self.refuse(Some(target), FailReason::Malformed);
                None
            }
        }
    }

    fn prepare_fixed_trash_digivolve(
        &mut self,
        target: Iid,
        trash_index: usize,
        cost: i32,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Option<(CardInstance, DigivolvePrice)>, NeedDecision> {
        // M7: the host may sit in the battle OR the breeding area (§3-4-6 — the
        // BT18-100 family); a breeding host takes `do_digivolve_stack`'s §3-4-7 branch.
        let Some((tp, _, _)) = self.find_field_instance(target) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(None);
        };
        // Whether the SOURCE may digivolve at all is not a line question, so §8-1-2-2 leaves it
        // standing even here, where every requirement is ignored. ONE predicate answers it for the
        // candidate query and for this op, and it reads whether THIS digivolution treats the
        // source as a Digimon (Q2260) — not the card type the source happens to print (Q2261).
        if !self.printed_digivolve_source_ready(tp, target, None, line_query)? {
            return Ok(None);
        }
        // M3 (BT8-059): a `RuleLock::IgnoreDigivolveRequirements` only blocks IGNORING the
        // requirements. This op is the ignore-reqs path, but a caller may use it for a from-trash
        // digivolve whose source ACTUALLY MEETS the trash card's printed line (BT9-071/073/106:
        // "digivolve … from your trash for its digivolution cost", reqs RESPECTED). When the source
        // meets the line no requirement is ignored, so the lock does NOT apply — only a GENUINE
        // ignore-reqs from-trash digivolve (line NOT met) is no-op'd. Mirrors the hand variant. The
        // cost is still paid below (Q1740: not a cost waiver), keeping the boundary precise.
        let trash_card = self.game.players[tp].trash.get(trash_index).cloned();
        if let Some(_lock) = self.read_query(|r| r.ignore_digivolve_requirements_locked())?
            && !self.read_op_query(|reader| {
                trash_card.as_deref().is_some_and(|c| {
                    crate::sim::digivolve_line_accepts(reader.board, reader.registry, target, c)
                })
            })?
        {
            // The lock really bit — an attempted op just became a no-op.
            #[cfg(test)]
            crate::trace::record_field("rules", _lock);
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(None);
        }
        // §8-1: only a Digimon card can be placed on a digivolution stack. Re-validate at the op
        // choke point (don't rely on the caller's pick filter) — a non-Digimon trash card is a
        // no-op (B1: an index/zone-driven op re-applies its own card-type gate).
        let is_digimon = self.read_query(|reader| {
            trash_card
                .as_ref()
                .and_then(|card| reader.registry.get(card))
                .is_some_and(|into| {
                    into.card_type == CardType::Digimon
                        && reader.digivolve_destination_allowed(target, into)
                })
        })?;
        if !is_digimon {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        }
        self.disclose_cards(ZoneId::Trash(tp), &[trash_index], Recipients::Public)?;
        let Some(card) = self.take_declared_card(ZoneId::Trash(tp), trash_index) else {
            self.refuse(Some(target), FailReason::NothingToPlace);
            return Ok(None); // defensive: re-validated above
        };
        self.prepare_fixed_digivolve_payment(
            tp,
            target,
            ZoneId::Trash(tp),
            trash_index,
            card,
            cost,
            line_query,
            source,
            generation,
        )
    }

    pub(super) fn digivolve_from_trash_with_payment(
        &mut self,
        controller: Pid,
        target: Iid,
        trash_index: usize,
        payment: DigivolvePayment,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.digivolve_from_printed_source(
            controller,
            target,
            ZoneId::Trash(controller),
            trash_index,
            payment,
            // These two stand in for the effect ops in the payability proof, so they ask the
            // same lines the op will.
            LineQuery::EFFECT,
            None,
            generation,
        )
    }

    pub(super) fn digivolve_from_hand_printed_with_payment(
        &mut self,
        controller: Pid,
        target: Iid,
        hand_index: usize,
        payment: DigivolvePayment,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.digivolve_from_printed_source(
            controller,
            target,
            ZoneId::Hand(controller),
            hand_index,
            payment,
            // These two stand in for the effect ops in the payability proof, so they ask the
            // same lines the op will.
            LineQuery::EFFECT,
            None,
            generation,
        )
    }

    #[allow(clippy::too_many_arguments)] // The three axes ride along with the slot they act on.
    fn digivolve_from_printed_source(
        &mut self,
        player: Pid,
        target: Iid,
        zone: ZoneId,
        index: usize,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((card, price, read_as_digimon)) = self.with_payment_preparation(
            player,
            |sim| {
                sim.prepare_printed_digivolve(
                    player, target, zone, index, payment, line_query, source, generation,
                )
            },
            |(_, price, _)| price.as_ref().map(|price| price.cost),
        )?
        else {
            return Ok(false);
        };
        if let Some(price) = price {
            self.pay_cost(player, price.cost)?;
            self.consume_digivolve_one_shots(Some(target), &price);
        }
        self.do_digivolve_stack(
            player,
            card,
            target,
            matches!(zone, ZoneId::Trash(_)),
            true,
            read_as_digimon,
            generation,
        )
    }

    /// §8-1-2-6: the chosen line did not survive the §15-8-5 window, so say it on the effect that
    /// tried, naming the Digimon that was digivolving and the card that went back.
    fn say_requirement_lost(
        &mut self,
        player: Pid,
        target: Iid,
        into: &str,
        source: Option<EffectSource<'_>>,
    ) {
        let Some(actor) = source.map(|s| CardRef {
            iid: s.iid,
            card: Some(s.card.to_string()),
        }) else {
            return;
        };
        let from = CardRef {
            iid: Some(target),
            card: crate::FieldCard::at(self.game, self.registry, target)
                .map(|c| c.number().to_string()),
        };
        self.say_digivolution_requirement_lost(
            actor,
            from,
            CardRef::named(into.to_string()),
            player,
        );
    }

    fn printed_digivolve_source_ready(
        &mut self,
        player: Pid,
        target: Iid,
        known: Option<(&CardDef, Option<DigivolveRequirement>)>,
        line_query: LineQuery<'_>,
    ) -> Result<bool, NeedDecision> {
        let refusal = self.read_query(|reader| {
            reader.printed_digivolve_source_refusal(player, target, line_query)
        })?;
        if let Some((reason, breeding_lock)) = refusal {
            #[cfg(test)]
            if breeding_lock
                && !self.probe_reads_active()
                && known.is_some_and(|(into, selected)| {
                    let reader = Reader::new(self.game, self.registry);
                    into.card_type == CardType::Digimon
                        && reader.digivolve_destination_allowed(target, into)
                        && !reader.restricted(target, Restriction::Digivolve)
                        && reader
                            .matching_printed_digivolve_requirements(
                                player,
                                into,
                                target,
                                LineQuery::PLAIN,
                            )
                            .into_iter()
                            .any(|index| {
                                selected.is_none_or(|selected| {
                                    same_digivolve_requirement(
                                        into,
                                        selected,
                                        DigivolveRequirement::Printed(index),
                                    )
                                })
                            })
                })
            {
                crate::state::note_rule_lock(self.game, self.registry, |lock, holder| {
                    holder == player && matches!(lock, RuleLock::OwnDigivolveWhileBreeding)
                });
            }
            #[cfg(not(test))]
            let _ = (breeding_lock, known);
            self.refuse(Some(target), reason);
            return Ok(false);
        }
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)] // The three axes ride along with the slot they act on.
    fn prepare_printed_digivolve(
        &mut self,
        player: Pid,
        target: Iid,
        zone: ZoneId,
        index: usize,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Option<(CardInstance, Option<DigivolvePrice>, bool)>, NeedDecision> {
        let origin = if matches!(zone, ZoneId::Trash(_)) {
            DigivolveOrigin::Trash
        } else {
            DigivolveOrigin::Hand
        };
        // Trash is already public. Never inspect a hidden Hand slot just to earn trace credit.
        let known = match zone {
            ZoneId::Trash(owner) if owner == player => self
                .game
                .players
                .get(owner)
                .and_then(|player| player.trash.get(index))
                .and_then(|card| self.registry.get(card))
                .map(|into| (into, None)),
            _ => None,
        };
        if !self.printed_digivolve_source_ready(player, target, known, line_query)? {
            return Ok(None);
        }
        self.probe_read_card(zone, index)?;
        let card = match zone {
            ZoneId::Hand(owner) if owner == player => self.game.players[player].hand.get(index),
            ZoneId::Trash(owner) if owner == player => self.game.players[player].trash.get(index),
            _ => None,
        }
        .cloned();
        let Some(card) = card else {
            self.refuse(Some(target), FailReason::NothingToPlace);
            return Ok(None);
        };
        let Some(into) = self.registry.get(&card) else {
            return Ok(None);
        };

        let lines = self.read_query(|reader| {
            reader.printed_effect_digivolve_lines(player, into, target, origin, line_query)
        })?;
        let Some(chosen) =
            self.choose_digivolve_requirement(player, into, lines, target, payment)?
        else {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        };
        self.disclose_cards(zone, &[index], Recipients::Public)?;
        let Some(card) = self.take_declared_card(zone, index) else {
            return Ok(None);
        };
        let Some(price) = self.prepare_printed_digivolve_price(
            player, target, &card, into, chosen, origin, payment, line_query, source, generation,
        )?
        else {
            self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
            return Ok(None);
        };
        Ok(Some((
            card,
            price,
            line_reads_source_as_digimon(into, chosen.requirement, line_query.source),
        )))
    }

    #[allow(clippy::too_many_arguments)] // The chosen line and actual origin survive the Would window.
    fn prepare_printed_digivolve_price(
        &mut self,
        player: Pid,
        target: Iid,
        card: &CardInstance,
        into: &CardDef,
        chosen: DigivolveLine,
        origin: DigivolveOrigin,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Option<Option<DigivolvePrice>>, NeedDecision> {
        let reduction = self.poll_would_digivolve(
            player,
            target,
            card,
            origin,
            line_source_treatment(target, into, chosen.requirement, line_query.source),
            generation,
        )?;
        if self.game.result.is_some() {
            return Ok(None);
        }
        self.finish_printed_digivolve_price(
            player, target, into, chosen, origin, payment, reduction, line_query, source,
        )
    }

    #[allow(clippy::too_many_arguments)] // Same preparation inputs, with the completed Would reduction.
    fn finish_printed_digivolve_price(
        &mut self,
        player: Pid,
        target: Iid,
        into: &CardDef,
        chosen: DigivolveLine,
        origin: DigivolveOrigin,
        payment: DigivolvePayment,
        reduction: i32,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
    ) -> Result<Option<Option<DigivolvePrice>>, NeedDecision> {
        if !self.printed_digivolve_source_ready(
            player,
            target,
            Some((into, Some(chosen.requirement))),
            line_query,
        )? {
            // The same §8-1-2-6 answer from the other half of the check: the line held and the
            // SOURCE stopped being able to digivolve. The player had already chosen, so say so.
            self.say_requirement_lost(player, target, into.number, source);
            return Ok(None);
        }
        let source_treatment =
            line_source_treatment(target, into, chosen.requirement, line_query.source);
        let prepared = self.read_query(|reader| {
            let line = reader
                .printed_effect_digivolve_lines(player, into, target, origin, line_query)
                .into_iter()
                .filter(|line| {
                    same_digivolve_requirement(into, chosen.requirement, line.requirement)
                })
                .min_by_key(|line| line.cost)?;
            if !payment.pays() {
                return Some(None); // valid requirements, intentionally no payment or one-shot spend
            }
            let surcharge =
                reader.opponent_digivolve_surcharge(player, &[target], source_treatment.as_slice());
            let locked = reader.digivolve_cost_reduction_suppressed(player);
            let base = match payment.resolve(reader.board, reader.registry, target, locked) {
                Payment::PrintedCost { discount } => line
                    .base
                    .saturating_add(surcharge)
                    .saturating_sub(if locked { 0 } else { discount }),
                Payment::Specified(amount) => amount.saturating_add(surcharge),
                Payment::WithoutPaying => return Some(None),
            }
            .saturating_sub(if locked { 0 } else { reduction });
            Some(Some(reader.digivolve_price(
                player,
                origin,
                &[target],
                source_treatment.as_slice(),
                into,
                base,
            )))
        })?;
        if prepared.is_none() {
            // §8-1-2-6: the player already answered the line choice, and the §15-8-5 window then
            // took the line away. `FailReason` reaches no client, so say it in the channel the FE
            // renders — otherwise the card simply goes back and nothing explains why.
            self.say_requirement_lost(player, target, into.number, source);
            self.refuse(Some(target), FailReason::NotEligible);
        }
        Ok(prepared.filter(|price| {
            price
                .as_ref()
                .is_none_or(|price| self.preparation_can_pay(player, price.cost))
        }))
    }

    /// The ONE effect-driven digivolution ([`Op::EffectDigivolveFromHand`] /
    /// [`Op::EffectDigivolveFromTrash`]): the same enumerate → choose (§8-1-2-1) → §15-8-5 Would
    /// window → RE-VALIDATE on the post-window board (§8-1-2-6) → pay → stack → §8-1-3 draw →
    /// `[When Digivolving]` procedure for every combination of the three axes.
    ///
    /// Q1740 is the reason `payment` is not folded into `requirements`: "Digivolving without
    /// paying the cost isn't the same as ignoring the digivolution requirements."
    #[allow(clippy::too_many_arguments)] // The three axes ride along with the slot they act on.
    pub(super) fn effect_digivolve(
        &mut self,
        controller: Pid,
        target: Iid,
        zone: ZoneId,
        index: usize,
        payment: DigivolvePayment,
        requirements: &RequirementMode,
        lines: LineScope,
        line_cost_cap: Option<u8>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // §8-1-2-2: an all-ignoring digivolution never asks a line whether it holds, so `lines`
        // has nothing to gate here — a card with no printed line at all still digivolves — and the
        // price comes from `payment` alone.
        // A trash source has no "routes a player could use" to mirror, whatever the mode.
        if matches!(lines, LineScope::StandardActionRoutes) && !matches!(zone, ZoneId::Hand(_)) {
            self.refuse(Some(target), FailReason::Malformed);
            return Ok(false);
        }
        // Both faces read 「自分のデジモン/テイマー1体を…」, so the printed Tamer row is on offer.
        let line_query =
            self.read_query(|r| r.line_query_for(requirements, line_cost_cap, true))?;
        if matches!(requirements.rule(), crate::op::RequirementRule::IgnoreAll) {
            // A cap names which LINE may be used, and an all-ignoring digivolution asks no line —
            // the two cannot both be meant.
            if line_cost_cap.is_some() {
                self.refuse(Some(target), FailReason::Malformed);
                return Ok(false);
            }
            return self.ignore_reqs_digivolve(
                controller, target, zone, index, payment, line_query, source, generation,
            );
        }
        match (lines, zone) {
            (LineScope::StandardActionRoutes, ZoneId::Hand(_)) => self.digivolve_with_payment(
                controller, index, target, true, payment, line_query, generation,
            ),
            (LineScope::StandardActionRoutes, _) => {
                // A player's Digivolve action never reaches the trash, so this source has no
                // "routes a player could use" to mirror and no executor to share.
                self.refuse(Some(target), FailReason::Malformed);
                Ok(false)
            }
            (LineScope::PrintedRequirements, _) => self.digivolve_from_printed_source(
                controller, target, zone, index, payment, line_query, source, generation,
            ),
        }
    }

    /// The 「進化条件を無視して」 branch: no line is consulted, so the fixed price the face names is
    /// the whole cost story. [`Payment::PrintedCost`] has no meaning without a line to read a cost
    /// from and is refused by [`Sim::fixed_digivolve_payment`].
    #[allow(clippy::too_many_arguments)] // The query rides along with the slot it acts on.
    fn ignore_reqs_digivolve(
        &mut self,
        controller: Pid,
        target: Iid,
        zone: ZoneId,
        index: usize,
        payment: DigivolvePayment,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        // §8-1: you digivolve YOUR own Digimon, and the slot the index names is yours.
        match self.find_field_instance(target) {
            None => {
                self.refuse(Some(target), FailReason::Gone);
                return Ok(false);
            }
            Some((owner, _, _)) if owner != controller => {
                self.refuse(Some(target), FailReason::NotEligible);
                return Ok(false);
            }
            Some(_) => {}
        }
        let Some((cost, waived)) = self.fixed_digivolve_payment(target, payment) else {
            return Ok(false);
        };
        let from_trash = matches!(zone, ZoneId::Trash(_));
        let Some((card, price)) = self.with_payment_preparation(
            controller,
            |sim| {
                if from_trash {
                    sim.prepare_fixed_trash_digivolve(
                        target, index, cost, line_query, source, generation,
                    )
                } else {
                    sim.prepare_fixed_hand_digivolve(
                        target, index, cost, line_query, source, generation,
                    )
                }
            },
            |(_, price)| (!waived).then_some(price.cost),
        )?
        else {
            return Ok(false);
        };
        if !waived {
            self.pay_cost(controller, price.cost)?;
            self.consume_digivolve_one_shots(Some(target), &price);
        }
        // 「進化条件を無視して」 asks no line at all, so nothing read the source as a Digimon.
        self.do_digivolve_stack(
            controller, card, target, from_trash, true, false, generation,
        )
    }

    fn prepare_fixed_hand_digivolve(
        &mut self,
        target: Iid,
        hand_index: usize,
        cost: i32,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Option<(CardInstance, DigivolvePrice)>, NeedDecision> {
        // M7: the host may sit in the battle OR the breeding area (§3-4-6 — the
        // BT20-018/056/095 family); a breeding host takes `do_digivolve_stack`'s §3-4-7 branch.
        let Some((tp, _, _)) = self.find_field_instance(target) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(None);
        };
        // The probe answers from the board it can already see, before spending a hidden read.
        if self.probe_reads_active()
            && self.game.players[tp].hand.get(hand_index).is_some()
            && !self.printed_digivolve_source_ready(tp, target, None, line_query)?
        {
            return Ok(None);
        }
        self.probe_read_card(ZoneId::Hand(tp), hand_index)?;
        let Some(hand_card) = self.game.players[tp].hand.get(hand_index).cloned() else {
            self.refuse(Some(target), FailReason::NothingToPlace);
            return Ok(None);
        };
        // Whether the SOURCE may digivolve at all is not a line question, so §8-1-2-2 leaves it
        // standing even here, where every requirement is ignored. ONE predicate answers it for the
        // candidate query and for this op, and it reads whether THIS digivolution treats the
        // source as a Digimon (Q2260) — not the card type the source happens to print (Q2261).
        if !self.printed_digivolve_source_ready(tp, target, None, line_query)? {
            return Ok(None);
        }
        // M3 (BT8-059): a `RuleLock::IgnoreDigivolveRequirements` only blocks IGNORING the
        // requirements. This op is the ignore-reqs path, but a caller may use it for a digivolve
        // whose source ACTUALLY MEETS the hand card's printed line (BT8-110 / BT7-051: "requirements
        // NOT ignored", pre-filtered by `digivolve_line_accepts`). When the source meets the line no
        // requirement is ignored, so the lock does NOT apply. It only no-ops a GENUINE ignore-reqs
        // digivolve (BT8-081 / BT7-110 partial-ignore / ST17-10) where the source DOESN'T meet the
        // line. The cost is still paid below (not a Q1740 cost waiver), keeping the boundary precise.
        if let Some(_lock) = self.read_query(|r| r.ignore_digivolve_requirements_locked())?
            && !self.read_op_query(|reader| {
                crate::sim::digivolve_line_accepts(
                    reader.board,
                    reader.registry,
                    target,
                    &hand_card,
                )
            })?
        {
            // The lock really bit — an attempted op just became a no-op.
            #[cfg(test)]
            crate::trace::record_field("rules", _lock);
            self.refuse(None, FailReason::PlayerLocked);
            return Ok(None);
        }
        // §8-1: only a Digimon card can be placed on a digivolution stack. Re-validate at the op
        // choke point (don't rely on the caller's pick filter) — a non-Digimon hand card is a no-op.
        let is_digimon = self.read_query(|reader| {
            reader.registry.get(&hand_card).is_some_and(|into| {
                into.card_type == CardType::Digimon
                    && reader.digivolve_destination_allowed(target, into)
            })
        })?;
        if !is_digimon {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        }
        self.disclose_cards(ZoneId::Hand(tp), &[hand_index], Recipients::Public)?;
        let Some(card) = self.take_declared_card(ZoneId::Hand(tp), hand_index) else {
            self.refuse(Some(target), FailReason::NothingToPlace);
            return Ok(None); // defensive: re-validated above
        };
        self.prepare_fixed_digivolve_payment(
            tp,
            target,
            ZoneId::Hand(tp),
            hand_index,
            card,
            cost,
            line_query,
            source,
            generation,
        )
    }

    /// Finish the same fixed-price procedure for either actual origin. The incoming
    /// card is already reserved; only a successful preparation can consume pricing
    /// one-shots, pay memory, or enter the stack.
    #[allow(clippy::too_many_arguments)] // The query rides along with the slot it acts on.
    fn prepare_fixed_digivolve_payment(
        &mut self,
        player: Pid,
        target: Iid,
        zone: ZoneId,
        index: usize,
        card: CardInstance,
        cost: i32,
        line_query: LineQuery<'_>,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Option<(CardInstance, DigivolvePrice)>, NeedDecision> {
        let origin = if matches!(zone, ZoneId::Trash(_)) {
            DigivolveOrigin::Trash
        } else {
            DigivolveOrigin::Hand
        };
        let source_treatment = source_match_treatment(target, line_query.source);
        let reduction = self.poll_would_digivolve(
            player,
            target,
            &card,
            origin,
            source_treatment.clone(),
            generation,
        )?;
        if self.game.result.is_some() {
            self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
            return Ok(None);
        }
        if self.digivolve_aborted_by_window(target) {
            self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
            self.refuse(Some(target), FailReason::Gone);
            return Ok(None);
        }
        let price = self.read_query(|reader| {
            // §8-1-2-6 re-validation on the post-window board, through the same source-legality
            // predicate the enumeration used — so the window cannot make the two disagree.
            if reader
                .printed_digivolve_source_refusal(player, target, line_query)
                .is_some()
            {
                return None;
            }
            if reader.ignore_digivolve_requirements_locked().is_some()
                && !crate::sim::digivolve_line_accepts(reader.board, reader.registry, target, &card)
            {
                return None;
            }
            let into = reader.registry.get(&card)?;
            if !reader.digivolve_destination_allowed(target, into) {
                return None;
            }
            let reduction = if reader.digivolve_cost_reduction_suppressed(player) {
                0
            } else {
                reduction
            };
            // 「支払う進化コスト+1」 (EX3-016/019) is part of the cost to pay whichever executor
            // names the price (§2-3-5-2); a breeding-area source is out of its reach.
            let surcharge =
                reader.opponent_digivolve_surcharge(player, &[target], source_treatment.as_slice());
            Some(reader.digivolve_price(
                player,
                origin,
                &[target],
                source_treatment.as_slice(),
                into,
                cost.saturating_add(surcharge).saturating_sub(reduction),
            ))
        })?;
        if price.is_none() {
            // §8-1-2-6 again: the window took the source's permission away after the effect had
            // already committed to this card. Not a shortfall — that one is silent below.
            self.say_requirement_lost(player, target, &card, source);
        }
        if price.is_none_or(|price| !self.preparation_can_pay(player, price.cost)) {
            self.insert_known_card(zone, index, card, KnownIdentity::PUBLIC);
            return Ok(None);
        }
        Ok(price.map(|price| (card, price)))
    }

    /// Keep the selected public under-card in place through Would and payment preparation.
    pub(super) fn digivolve_from_under_tamer(
        &mut self,
        target: Iid,
        tamer_iid: Iid,
        under_idx: usize,
        payment: DigivolvePayment,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((player, _)) = self.find_instance(target) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        let Some((index, price)) = self.with_payment_preparation(
            player,
            |sim| {
                sim.prepare_under_tamer_digivolve(
                    player, target, tamer_iid, under_idx, payment, source, generation,
                )
            },
            |(_, price)| price.as_ref().map(|price| price.cost),
        )?
        else {
            return Ok(false);
        };
        let Some(card) = self.take_declared_card(ZoneId::Under(tamer_iid, UnderPile::Stack), index)
        else {
            self.refuse(Some(tamer_iid), FailReason::NothingToPlace);
            return Ok(false);
        };
        if let Some(price) = price {
            self.pay_cost(player, price.cost)?;
            self.consume_digivolve_one_shots(Some(target), &price);
        }
        self.do_digivolve_stack(player, card, target, false, true, false, generation)
    }

    fn under_tamer_digivolve_card(
        &mut self,
        player: Pid,
        tamer_iid: Iid,
        index: usize,
    ) -> Result<Option<CardInstance>, NeedDecision> {
        let Some((owner, position)) = self.find_instance(tamer_iid) else {
            self.refuse(Some(tamer_iid), FailReason::Gone);
            return Ok(None);
        };
        if owner != player
            || !self.read_query(|reader| {
                reader
                    .board
                    .live_top(reader.registry, tamer_iid)
                    .is_some_and(|card| card.is_tamer())
            })?
        {
            self.refuse(Some(tamer_iid), FailReason::NotEligible);
            return Ok(None);
        }
        if index
            >= self.game.players[owner].battle[position]
                .stack
                .len()
                .saturating_sub(1)
        {
            self.refuse(Some(tamer_iid), FailReason::NothingToPlace);
            return Ok(None);
        }
        self.probe_read_card(ZoneId::Under(tamer_iid, UnderPile::Stack), index)?;
        Ok(self.game.players[owner].battle[position]
            .stack
            .get(index)
            .filter(|c| !c.face_down)
            .map(|c| c.card.clone()))
    }

    #[allow(clippy::too_many_arguments)] // The effect source rides along with the slot it acts on.
    fn prepare_under_tamer_digivolve(
        &mut self,
        player: Pid,
        target: Iid,
        tamer_iid: Iid,
        under_idx: usize,
        payment: DigivolvePayment,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<Option<(usize, Option<DigivolvePrice>)>, NeedDecision> {
        if !self.printed_digivolve_source_ready(player, target, None, LineQuery::PLAIN)? {
            return Ok(None);
        }
        let Some(card) = self.under_tamer_digivolve_card(player, tamer_iid, under_idx)? else {
            return Ok(None);
        };
        let Some(into) = self.registry.get(&card) else {
            return Ok(None);
        };
        let origin = DigivolveOrigin::UnderTamer;
        let lines = self.read_query(|reader| {
            reader.printed_effect_digivolve_lines(player, into, target, origin, LineQuery::PLAIN)
        })?;
        let Some(chosen) =
            self.choose_digivolve_requirement(player, into, lines, target, payment)?
        else {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(None);
        };
        let zone = ZoneId::Under(tamer_iid, UnderPile::Stack);
        self.disclose_cards(zone, &[under_idx], Recipients::Public)?;
        let Some(handle) = self
            .decisions
            .information
            .track_public(self.game, zone, under_idx)
        else {
            return Ok(None);
        };
        let result = (|| {
            let reduction = self.poll_would_digivolve(
                player,
                target,
                &card,
                origin,
                line_source_treatment(target, into, chosen.requirement, SourceMatch::AsIs),
                generation,
            )?;
            if self.game.result.is_some() {
                return Ok(None);
            }
            let Some((fresh_zone, index)) = self.decisions.information.tracked_slot(handle) else {
                self.refuse(Some(tamer_iid), FailReason::NothingToPlace);
                return Ok(None);
            };
            if fresh_zone != zone
                || self
                    .under_tamer_digivolve_card(player, tamer_iid, index)?
                    .is_none()
            {
                return Ok(None);
            }
            Ok(self
                .finish_printed_digivolve_price(
                    player,
                    target,
                    into,
                    chosen,
                    origin,
                    payment,
                    reduction,
                    LineQuery::PLAIN,
                    source,
                )?
                .map(|price| (index, price)))
        })();
        // Replay reconstructs this operation-local selection, including every index shift.
        self.decisions.information.release_tracked(handle);
        result
    }

    /// The ordinary Security-slot entrance and the protected inspection share one preparation.
    pub(super) fn digivolve_from_security(
        &mut self,
        target: Iid,
        sec_index: usize,
        payment: DigivolvePayment,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some((player, _)) = self.find_instance(target) else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        if !self.printed_digivolve_source_ready(player, target, None, LineQuery::PLAIN)? {
            return Ok(false);
        }
        if self.game.players[player].security.get(sec_index).is_none() {
            self.refuse(Some(target), FailReason::NothingToPlace);
            return Ok(false);
        }
        self.probe_read_card(ZoneId::Security(player), sec_index)?;
        let eligible = self.read_query(|reader| {
            reader.game.players[player]
                .security
                .get(sec_index)
                .and_then(|card| reader.registry.get(&card.card))
                .is_some_and(|into| {
                    !reader
                        .printed_effect_digivolve_lines(
                            player,
                            into,
                            target,
                            DigivolveOrigin::Security,
                            LineQuery::PLAIN,
                        )
                        .is_empty()
                })
        })?;
        if !eligible {
            self.refuse(Some(target), FailReason::NotEligible);
            return Ok(false);
        }
        let handle = self.hold_security_cards(player, sec_index, 1, Recipients::Public)?;
        let result = self.digivolve_inspected_security(
            RevealBatch::new(handle),
            0,
            target,
            payment,
            source,
            generation,
        )?;
        self.finish_security_inspection(handle, false);
        Ok(result)
    }

    #[allow(clippy::too_many_arguments)] // The effect source rides along with the slot it acts on.
    pub(super) fn digivolve_inspected_security(
        &mut self,
        batch: RevealBatch,
        index: usize,
        target: Iid,
        payment: DigivolvePayment,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        let Some(player) = self
            .game
            .owned_reveal(batch.0)
            .filter(|batch| {
                batch.security.as_ref().is_some_and(|meta| {
                    meta.kind == crate::state::SecurityRevealKind::PrivateInspection
                })
            })
            .map(|batch| batch.player)
        else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        let Some(price) = self.with_payment_preparation(
            player,
            |sim| {
                if !sim.printed_digivolve_source_ready(player, target, None, LineQuery::PLAIN)? {
                    return Ok(None);
                }
                if !sim.disclose_inspected_security(batch.0, index)? {
                    sim.refuse(Some(target), FailReason::Gone);
                    return Ok(None);
                }
                let Some(card) = sim
                    .game
                    .owned_reveal(batch.0)
                    .and_then(|batch| batch.slots.get(index))
                    .and_then(Option::as_ref)
                    .cloned()
                else {
                    sim.refuse(Some(target), FailReason::Gone);
                    return Ok(None);
                };
                let Some(into) = sim.registry.get(&card) else {
                    sim.refuse(Some(target), FailReason::NotEligible);
                    return Ok(None);
                };
                let lines = sim.read_query(|reader| {
                    reader.printed_effect_digivolve_lines(
                        player,
                        into,
                        target,
                        DigivolveOrigin::Security,
                        LineQuery::PLAIN,
                    )
                })?;
                let Some(chosen) =
                    sim.choose_digivolve_requirement(player, into, lines, target, payment)?
                else {
                    sim.refuse(Some(target), FailReason::NotEligible);
                    return Ok(None);
                };
                sim.prepare_printed_digivolve_price(
                    player,
                    target,
                    &card,
                    into,
                    chosen,
                    DigivolveOrigin::Security,
                    payment,
                    LineQuery::PLAIN,
                    source,
                    generation,
                )
            },
            |price| price.as_ref().map(|price| price.cost),
        )?
        else {
            return Ok(false);
        };
        let Some(card) = self
            .game
            .owned_reveal_slot_mut(batch.0)
            .and_then(Option::as_mut)
            .and_then(|batch| batch.slots.get_mut(index))
            .and_then(Option::take)
        else {
            self.refuse(Some(target), FailReason::Gone);
            return Ok(false);
        };
        if let Some(price) = price {
            self.pay_cost(player, price.cost)?;
            self.consume_digivolve_one_shots(Some(target), &price);
        }
        self.emit_trigger(
            Event::SecurityRemoved {
                cause: SecurityRemovalCause::EffectOtherRemoval,
                players: vec![player],
            },
            generation,
        )?;
        self.do_digivolve_stack(player, card, target, false, true, false, generation)
    }

    /// A requirement-respecting hand digivolution, including a waived Blast payment.
    /// Would costs still resolve; payment mode never suppresses the window.
    pub(super) fn blast_digivolve(
        &mut self,
        player: Pid,
        target: Iid,
        hand_index: usize,
        payment: DigivolvePayment,
        source: Option<EffectSource<'_>>,
        generation: u32,
    ) -> Result<bool, NeedDecision> {
        self.digivolve_from_printed_source(
            player,
            target,
            ZoneId::Hand(player),
            hand_index,
            payment,
            LineQuery::PLAIN,
            source,
            generation,
        )
    }

    /// Blast DNA uses the same preparation and merge, with the explicit fee waiver.
    /// Hand material stays public in its original zone until preparation succeeds.
    pub(super) fn blast_dna_digivolve(
        &mut self,
        player: Pid,
        hand_index: usize,
        field_source: Iid,
        hand_source: usize,
        generation: u32,
    ) -> Result<Option<Iid>, NeedDecision> {
        self.mixed_dna_with_payment(
            player,
            hand_index,
            [DnaSource::Hand(hand_source), DnaSource::Field(field_source)],
            Payment::WithoutPaying,
            DnaMethod::Blast,
            generation,
        )
    }
}

impl Reader<'_> {
    fn mixed_dna_source(&self, player: Pid, source: DnaSource) -> Option<DnaMaterial<'_>> {
        let card = match source {
            DnaSource::Field(iid) => {
                if self.find_instance(iid)?.0 != player
                    || !self.is_field_digimon(iid)
                    || self.restricted(iid, Restriction::Digivolve)
                {
                    return None;
                }
                self.board
                    .live_top(self.registry, iid)
                    .map(crate::FieldCard::into_card)
            }
            DnaSource::Hand(index) => self
                .hand_card(player, index)
                .and_then(|card| self.registry.get(card))
                .map(crate::LiveCard::loose),
            DnaSource::Trash(index) => self
                .game
                .players
                .get(player)?
                .trash
                .get(index)
                .and_then(|card| self.registry.get(card))
                .map(crate::LiveCard::loose),
        }?;
        Some(DnaMaterial {
            card,
            battle: matches!(source, DnaSource::Field(_)),
            own_turn: self.game.turn == player,
        })
    }

    /// Exact Blast-DNA material identity, qualified at its actual source location.
    pub(crate) fn dna_material_named(
        &self,
        player: Pid,
        source: DnaSource,
        into: &CardDef,
        name: &str,
    ) -> bool {
        self.mixed_dna_source(player, source)
            .is_some_and(|material| material.named(into, DigivolveOrigin::Hand, name))
    }

    pub(crate) fn mixed_dna_from_hand_available(
        &self,
        player: Pid,
        target_index: usize,
        sources: [DnaSource; 2],
    ) -> bool {
        if sources.contains(&DnaSource::Hand(target_index)) {
            return false;
        }
        self.hand_card(player, target_index)
            .and_then(|card| self.registry.get(card))
            .and_then(|into| {
                self.mixed_dna_requirement(player, into, sources, DnaMethod::Ordinary, None)
            })
            .is_some()
    }

    pub(crate) fn blast_dna_from_hand_available(
        &self,
        player: Pid,
        target_index: usize,
        sources: [DnaSource; 2],
    ) -> bool {
        if sources.contains(&DnaSource::Hand(target_index)) {
            return false;
        }
        self.hand_card(player, target_index)
            .and_then(|card| self.registry.get(card))
            .and_then(|into| {
                self.mixed_dna_requirement(player, into, sources, DnaMethod::Blast, None)
            })
            .is_some()
    }

    pub(super) fn mixed_dna_requirement(
        &self,
        player: Pid,
        into: &CardDef,
        sources: [DnaSource; 2],
        method: DnaMethod,
        chosen: Option<usize>,
    ) -> Option<(usize, i32)> {
        if sources[0] == sources[1]
            || self.digivolve_locked_by_breeding(player)
            || sources.iter().any(|source| matches!(*source, DnaSource::Field(iid) if !self.digivolve_destination_allowed(iid, into)))
        {
            return None;
        }
        let left = self.mixed_dna_source(player, sources[0])?;
        let right = self.mixed_dna_source(player, sources[1])?;
        if method == DnaMethod::Blast {
            let [first, second] = into.blast_dna?;
            let fits = |a: &DnaMaterial<'_>, b: &DnaMaterial<'_>| {
                a.named(into, DigivolveOrigin::Hand, first)
                    && b.named(into, DigivolveOrigin::Hand, second)
            };
            if !fits(&left, &right) && !fits(&right, &left) {
                return None;
            }
        }
        let (index, req) = into.dna.iter().enumerate().find(|(index, _)| {
            chosen.is_none_or(|chosen| *index == chosen)
                && dna_req_ok(into, DigivolveOrigin::Hand, *index, &left, &right)
        })?;
        let fields: Vec<_> = sources
            .iter()
            .filter_map(|source| match *source {
                DnaSource::Field(iid) => Some(iid),
                _ => None,
            })
            .collect();
        Some((
            index,
            req.cost
                .saturating_add(self.opponent_digivolve_surcharge(player, &fields, &[])),
        ))
    }

    /// §8-2 DNA Digivolution: stack the hand card `hand_idx` onto the COMBINED stacks of
    /// the two battle-area `sources` (left source's stack on top per §8-2-2-2, the DNA
    /// card above all), paying the matched requirement's cost. §8-2-2-1: the result is a
    /// new card — it digivolves unsuspended, summoning sickness cleared (may attack),
    /// granted effects on the merged digivolution cards end, and `[Once Per Turn]` uses
    /// reset. An illegal request is a no-op.
    /// §8-2: the DNA cost if `player` may DNA-digivolve hand card `hand_idx` over the two
    /// battle-area `sources` now — turn player, Main phase, index in range, the two sources
    /// are distinct, both the player's field Digimon (§4-3-1 incl. egg, never a Tamer/Option
    /// whose name happens to match), and a `[DNA Digivolution]` line matches the two source
    /// tops (either source may fill either side). `None` ⇒ illegal (no-op). The single
    /// legality source shared by `dna_digivolve` and `legal_actions`.
    pub(super) fn dna_cost(&self, player: Pid, hand_idx: usize, sources: [Iid; 2]) -> Option<i32> {
        // Action-timing gate (turn player, Main phase, ordinary action timing) — applies ONLY to the player's
        // §8-2 ACTION and its `legal_actions` projection. The effect-driven `Op::DnaDigivolve` path
        // (EX5-065 Sayo & Koh, which fires on the OPPONENT's turn) skips this gate and
        // calls [`Self::dna_cost_core`] directly, so an off-turn granted DNA still pays its DnaReq cost.
        if player != self.game.turn || self.game.phase != Phase::Main {
            return None;
        }
        self.dna_cost_core(player, hand_idx, sources)
    }

    /// §8-2 DNA legality + cost WITHOUT the action-timing gate (turn/Main/Blitz) — the shared core of
    /// [`Self::dna_cost`]. Checks the FUNDAMENTALS only: the two sources are distinct, both the
    /// player's field Digimon (§4-3-1 incl. egg, never a Tamer/Option whose name matches), neither
    /// breeding-locked nor `Restriction::Digivolve`-locked, and a `[DNA Digivolution]` line matches
    /// (with the §M3 surcharge). `None` ⇒ illegal (no-op). Called directly by the effect-driven
    /// `Op::DnaDigivolve`: EX5-065 Sayo & Koh's `[Start of Opponent's Turn]` box grants a
    /// DNA digivolve on the OPPONENT's turn, where the action gate above would wrongly reject it — the
    /// clause is not cost-waived, so the DnaReq cost must still be paid (unlike free ops like
    /// `Op::DnaDigivolveMixedZone`).
    pub(crate) fn dna_cost_core(
        &self,
        player: Pid,
        hand_idx: usize,
        sources: [Iid; 2],
    ) -> Option<i32> {
        let card = self.hand_card(player, hand_idx)?;
        self.dna_requirement(
            player,
            self.registry.get(card)?,
            DigivolveOrigin::Hand,
            sources,
            None,
        )
        .map(|(_, cost)| cost)
    }

    /// Shared declaration and post-Would qualification, independent of the incoming card's zone.
    /// `chosen` retains the declared line when Would changes source characteristics.
    fn dna_requirement(
        &self,
        player: Pid,
        def: &CardDef,
        origin: DigivolveOrigin,
        sources: [Iid; 2],
        chosen: Option<usize>,
    ) -> Option<(usize, i32)> {
        if sources[0] == sources[1] || self.digivolve_locked_by_breeding(player) {
            return None;
        }
        let (lp, _) = self.find_instance(sources[0])?;
        let (rp, _) = self.find_instance(sources[1])?;
        if lp != player || rp != player {
            return None;
        }
        if !self.is_field_digimon(sources[0]) || !self.is_field_digimon(sources[1]) {
            return None;
        }
        // A4 (ST17-08): "can't digivolve" forbids EITHER source from being a DNA-digivolve source.
        if !sources
            .iter()
            .all(|&source| self.digivolve_destination_allowed(source, def))
            || self.restricted(sources[0], Restriction::Digivolve)
            || self.restricted(sources[1], Restriction::Digivolve)
        {
            return None;
        }
        // NEW-5 / : each source is read as it stands on the board, so its
        // effective colours satisfy a DNA colour spec and its current name satisfies a name slot.
        let l_def = self.mixed_dna_source(player, DnaSource::Field(sources[0]))?;
        let r_def = self.mixed_dna_source(player, DnaSource::Field(sources[1]))?;
        def.dna
            .iter()
            .enumerate()
            .find(|(i, _)| {
                chosen.is_none_or(|selected| selected == *i)
                    && dna_req_ok(def, origin, *i, &l_def, &r_def)
            })
            // M3 (Q3380/Q3381): a DNA digivolve is ONE digivolution, so the surcharge is
            // applied ONCE — when EITHER source has no digivolution cards.
            .map(|(index, req)| {
                (
                    index,
                    req.cost.saturating_add(self.opponent_digivolve_surcharge(
                        player,
                        &sources,
                        &[],
                    )),
                )
            })
    }

    /// N1-family ext (BT17-101): §8-2 DNA legality + cost when the DNA card is sourced from
    /// `player`'s TRASH at `trash_idx` (BT17-101's `[Trash][Your Turn]` reactor: "2 of your Digimon
    /// may DNA digivolve into THIS card"). Identical legality to [`Self::dna_cost`] EXCEPT the def is
    /// read from the trash, not the hand. The `[Trash][Your Turn]` reactor only resolves on the turn
    /// player's Main phase (a play just happened), so the turn/Main/memory/breeding-lock gates hold.
    /// `None` ⇒ illegal (no-op).
    pub(crate) fn dna_cost_from_trash(
        &self,
        player: Pid,
        trash_idx: usize,
        sources: [Iid; 2],
    ) -> Option<i32> {
        if player != self.game.turn || self.game.phase != Phase::Main || sources[0] == sources[1] {
            return None;
        }
        let card = self.game.players.get(player)?.trash.get(trash_idx)?;
        self.dna_requirement(
            player,
            self.registry.get(card)?,
            DigivolveOrigin::Trash,
            sources,
            None,
        )
        .map(|(_, cost)| cost)
    }

    /// §8-3 Burst Digivolve: digivolve hand card `hand_idx` onto `target`, returning the
    /// battle-area Tamer `tamer` to hand as the cost (§8-3-1). The hand card must declare
    /// a `BurstReq` whose `from_name` matches the target's top and `return_tamer` matches
    /// the returned Tamer. The burst-digivolved instance is registered in
    /// `game.burst_pending` so its §8-3-2-1 end-of-turn top-card trash is processed in
    /// `advance_phase`'s turn-end path. Illegal ⇒ no-op.
    /// §8-3: the burst cost if `player` may burst-digivolve hand card `hand_idx` onto
    /// `target`, returning the battle-area `tamer` to hand — turn player, Main phase, index
    /// in range, the hand card declares a `BurstReq`, both `target` and `tamer` are the
    /// player's instances, the target's top matches `from_name`, and the tamer's top is a
    /// Tamer matching `return_tamer`. `None` ⇒ illegal (no-op). The single legality source
    /// shared by `burst_digivolve` and `legal_actions`.
    pub(super) fn burst_cost(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        tamer: Iid,
    ) -> Option<i32> {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return None;
        }
        let card = self.hand_card(player, hand_idx)?;
        self.burst_requirement_cost(player, card, target, tamer)
    }

    fn burst_requirement_cost(
        &self,
        player: Pid,
        card: &CardId,
        target: Iid,
        tamer: Iid,
    ) -> Option<i32> {
        let cost = self.burst_source_cost(player, card, target)?;
        let req = self.registry.get(card)?.burst.as_ref()?;
        let (owner, _) = self.find_instance(tamer)?;
        let tamer_ok = owner == player
            && self
                .board
                .live_top(self.registry, tamer)
                .is_some_and(|d| d.is_tamer())
            && self.board.name_is(self.registry, tamer, req.return_tamer);
        tamer_ok.then_some(cost)
    }

    fn burst_source_cost(&self, player: Pid, card: &CardId, target: Iid) -> Option<i32> {
        if self.digivolve_locked_by_breeding(player)
            || self.restricted(target, Restriction::Digivolve)
            || self
                .find_instance(target)
                .is_none_or(|(owner, _)| owner != player)
        {
            return None;
        }
        let into = self.registry.get(card)?;
        if !self.digivolve_destination_allowed(target, into) {
            return None;
        }
        let req = into.burst.as_ref()?;
        if !crate::state::name_matches_is_for(
            into,
            self.board,
            self.registry,
            target,
            req.from_name,
        ) {
            return None;
        }
        // §8-3-2-3 explicitly applies ordinary digivolution surcharges to burst.
        Some(
            req.cost
                .saturating_add(self.opponent_digivolve_surcharge(player, &[target], &[])),
        )
    }

    /// §8-4 App Fusion: digivolve hand card `hand_idx` onto `target`, consuming a link
    /// card on `link_from` per the matched `AppFusionReq` (place the link card on top,
    /// then the app-fusion card §8-4-3). Illegal ⇒ no-op.
    /// §8-4: the app-fusion cost + the consumed link-card index if `player` may app-fuse
    /// hand card `hand_idx` onto `target` using a link card on `link_from` now — turn
    /// player, Main phase, index in range, `target == link_from` is the player's battle
    /// Digimon, and a requirement matches (target top = `from_name` and that same host
    /// carries a link card named `link_card`). `None` ⇒ illegal (no-op). The
    /// single legality source shared by `app_fusion` and `legal_actions`.
    pub(super) fn app_fusion_plan(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        link_from: Iid,
    ) -> Option<(i32, usize)> {
        if player != self.game.turn || self.game.phase != Phase::Main {
            return None;
        }
        self.app_fusion_match(player, hand_idx, target, link_from)
    }

    /// S1 (BT21-084 Haru Shinkai): the §8-4 app-fusion legality core WITHOUT the
    /// turn/phase/＜Blitz＞ gate — the SHARED matcher behind both the player-action
    /// [`Self::app_fusion_plan`] (which adds that gate, for `Action::AppFusion` + `legal_actions`)
    /// and the EFFECT-driven [`Sim::app_fusion_by_effect`] (Haru's `[Your Turn]` trigger fires
    /// inside its own resolving effect, so it is NOT re-gated by the Main-phase action window).
    /// Returns the cost + the consumed link-card index, or `None` (illegal). The A3 King Drasil
    /// breeding lock is checked here (app fusion is a digivolution, Q2259 — blocked in any context),
    /// as are the §8-4 role/requirement checks.
    pub(crate) fn app_fusion_match(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        link_from: Iid,
    ) -> Option<(i32, usize)> {
        self.app_fusion_match_from(player, AppFuseSource::Hand(hand_idx), target, link_from)
    }

    /// M17 (BT24-087): the zone-generic §8-4 matcher — the into-card comes from the
    /// controller's HAND or TRASH per `source`. Everything else is the S1 matcher unchanged.
    pub(crate) fn app_fusion_match_from(
        &self,
        player: Pid,
        source: AppFuseSource,
        target: Iid,
        link_from: Iid,
    ) -> Option<(i32, usize)> {
        if target != link_from {
            return None;
        }
        let card = match source {
            AppFuseSource::Hand(index) => self.hand_card(player, index)?,
            AppFuseSource::Trash { trash } => {
                self.board.for_viewer(player).trash(player).get(trash)?
            }
        };
        let into = self.registry.get(card)?;
        let (requirement, link_index) =
            self.app_fusion_card_match(player, into, target, link_from)?;
        Some((into.app_fusion[requirement].cost, link_index))
    }

    fn app_fusion_card_match(
        &self,
        player: Pid,
        into: &CardDef,
        target: Iid,
        link_from: Iid,
    ) -> Option<(usize, usize)> {
        let (owner, index) = self.find_instance(link_from)?;
        if owner != player {
            return None;
        }
        into.app_fusion
            .iter()
            .enumerate()
            .find_map(|(requirement, _)| {
                (0..self.game.players[owner].battle[index].links.len()).find_map(|link_index| {
                    self.app_fusion_requirement_cost(
                        player,
                        into,
                        target,
                        link_from,
                        requirement,
                        link_index,
                    )
                    .map(|_| (requirement, link_index))
                })
            })
    }

    fn app_fusion_requirement_cost(
        &self,
        player: Pid,
        into: &CardDef,
        target: Iid,
        link_from: Iid,
        requirement: usize,
        link_index: usize,
    ) -> Option<i32> {
        if target != link_from
            || !self.digivolve_destination_allowed(target, into)
            || self.digivolve_locked_by_breeding(player)
            || self.restricted(target, Restriction::Digivolve)
            || [target, link_from].iter().any(|&iid| {
                self.find_instance(iid)
                    .is_none_or(|(owner, _)| owner != player)
                    || !self.is_field_digimon(iid)
            })
        {
            return None;
        }
        let req = into.app_fusion.get(requirement)?;
        if !crate::state::name_matches_is_for(
            into,
            self.board,
            self.registry,
            target,
            req.from_name,
        ) {
            return None;
        }
        let (owner, index) = self.find_instance(link_from)?;
        self.game.players[owner].battle[index]
            .links
            .get(link_index)
            .and_then(|card| self.registry.get(card))
            .filter(|card| crate::card_def::name_is_for(into, *card, req.link_card))
            .map(|_| req.cost)
    }

    /// §8-1: standard digivolution. Stack the hand Digimon `hand_idx` on top of the
    /// player's battle-area `target`, if a digivolution requirement is met (§8-1-2-1).
    /// **The §8-1-3 draw-1 bonus is a RULE applied here in engine code** — not a card
    /// effect — whereas the card's own `[When Digivolving]` text (§8-1-2-4) is DATA in
    /// [`CardDef::effects`] that the emitted [`Event::Digivolved`] fires. Orientation /
    /// "played this turn" carry over (§8-1-2-3/§3-4-5): standard digivolve does NOT clear
    /// summoning sickness (only DNA does, §8-2-2-1-7). An illegal request is a no-op.
    /// B1: with **multiple satisfied requirement lines, the PLAYER chooses** which to use
    /// (§8-1-2-1) — a mode decision over the qualifying lines (replay-safe), replacing the
    /// old "auto-take the cheapest". (`[When Digivolving would occur]` immediates deferred.)
    /// §8-1-2-1: the costs of EVERY satisfied digivolution requirement line if `player`
    /// may digivolve hand card `hand_idx` onto `target` now — turn player, Main phase,
    /// index in range, `target` is the player's battle Digimon, the hand card is a Digimon,
    /// and at least one line accepts the target's current top card (the card digivolved
    /// FROM). Empty ⇒ illegal (no-op). The single legality source shared by `digivolve` and
    /// `legal_actions`.
    pub(super) fn digivolve_costs(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        line_query: LineQuery<'_>,
    ) -> Vec<DigivolveLine> {
        // §6-5 player-ACTION gate: turn player, Main phase, before turn end. EFFECT-driven digivolutions
        // (`Op::EffectDigivolveFromHand`, e.g. BT22-101 Kyoko firing on the Unsuspend phase)
        // bypass this gate via `digivolve_line_costs` — an effect resolves in its own trigger window
        // regardless of phase. This gated entry is the one `legal_actions`/`can_digivolve` use.
        if player != self.game.turn || self.game.phase != Phase::Main {
            return Vec::new();
        }
        self.digivolve_line_costs(player, hand_idx, target, line_query)
    }

    /// §8-1-2-1 satisfied-requirement-line matching + costs, WITHOUT the §6-5 player-action gate —
    /// the effect-driven digivolve path (`Op::EffectDigivolveFromHand`) resolves in its trigger
    /// window irrespective of turn/phase. [`Self::digivolve_costs`] wraps this with the player gate.
    pub(super) fn digivolve_line_costs(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        line_query: LineQuery<'_>,
    ) -> Vec<DigivolveLine> {
        let Some(card) = self.hand_card(player, hand_idx) else {
            return Vec::new();
        };
        let Some(hand_def) = self.registry.get(card) else {
            return Vec::new();
        };
        self.digivolve_card_lines(
            player,
            hand_def,
            target,
            card.identity.cid,
            false,
            line_query,
        )
    }

    fn spirit_place_candidates(
        &self,
        player: Pid,
        pred: fn(LiveCard<'_>) -> bool,
        incoming: Cid,
    ) -> Vec<(Zone, usize, CardId)> {
        let Some(cards) = self.game.players.get(player) else {
            return Vec::new();
        };
        let view = self.board.for_viewer(player);
        let hand = view.own_hand();
        let trash = view.trash(player);
        hand.iter()
            .enumerate()
            .filter_map(|(index, _)| cards.hand.get(index).map(|card| (Zone::Hand, index, card)))
            .chain(trash.iter().enumerate().filter_map(|(index, _)| {
                cards
                    .trash
                    .get(index)
                    .map(|card| (Zone::Trash, index, card))
            }))
            .filter(|(_, _, card)| card.identity.cid != incoming)
            .filter(|(_, _, card)| {
                self.registry
                    .get(card)
                    .is_some_and(|def| pred(LiveCard::loose(def)))
            })
            .map(|(zone, index, card)| (zone, index, card.number().clone()))
            .collect()
    }

    fn spirit_place_available(
        &self,
        player: Pid,
        count: u8,
        pred: fn(LiveCard<'_>) -> bool,
        incoming: Cid,
    ) -> bool {
        self.spirit_place_candidates(player, pred, incoming).len() >= count as usize
    }

    fn spirit_declaration_sources(
        &self,
        player: Pid,
        into: &CardDef,
        incoming: Cid,
        fixed: Option<Iid>,
        paid: bool,
    ) -> Vec<Iid> {
        self.game.players[player]
            .battle
            .iter()
            .chain(self.game.players[player].breeding.iter())
            .filter(|inst| fixed.is_none_or(|fixed| fixed == inst.iid))
            .filter(|inst| {
                self.digivolve_card_lines(player, into, inst.iid, incoming, paid, LineQuery::PLAIN)
                    .iter()
                    .any(|line| {
                        paid || !matches!(line.requirement, DigivolveRequirement::Spirit(..))
                    })
            })
            .map(|inst| inst.iid)
            .collect()
    }

    /// Match printed conditions, including their under-card and per-line price clauses.
    /// Hand-only effect/Spirit/granted lines are deliberately added by the hand caller.
    fn matching_printed_digivolve_requirements(
        &self,
        player: Pid,
        into: &CardDef,
        target: Iid,
        line_query: LineQuery<'_>,
    ) -> Vec<usize> {
        let Some((owner, zone, index)) = self.find_field_instance(target) else {
            return Vec::new();
        };
        if owner != player {
            return Vec::new();
        }
        let Some(source) = self.board.live_field_top(self.registry, target) else {
            return Vec::new();
        };
        let instance = match zone {
            FieldZone::Battle => &self.game.players[owner].battle[index],
            FieldZone::Breeding => &self.game.players[owner].breeding[index],
        };
        let under = instance
            .stack
            .split_last()
            .map(|(_, under)| under)
            .unwrap_or(&[]);
        into.digivolve
            .iter()
            .enumerate()
            .filter_map(|(index, req)| {
                if !crate::sim::digivolve_line_ok_for(req, &source, line_query.source)
                    || !req.under_name.is_none_or(|name| {
                        under
                            .iter()
                            .filter_map(StackCard::face_up)
                            .filter_map(|card| self.registry.get(card))
                            .any(|card| crate::card_def::name_is(card, name))
                    })
                {
                    return None;
                }
                Some(index)
            })
            .collect()
    }

    fn printed_digivolve_lines(
        &self,
        player: Pid,
        into: &CardDef,
        target: Iid,
        line_query: LineQuery<'_>,
    ) -> Vec<DigivolveLine> {
        self.matching_printed_digivolve_requirements(player, into, target, line_query)
            .into_iter()
            .map(|index| {
                let req = &into.digivolve[index];
                let cost = into
                    .dynamic_line_cost
                    .and_then(|price| price(req, &self.callback_ctx(target, player)))
                    .unwrap_or(req.cost);
                DigivolveLine::printed(index, cost)
            })
            .collect()
    }

    /// Destination prohibitions remain binding even when evolution requirements are ignored.
    pub(in crate::internals) fn digivolve_destination_allowed(
        &self,
        target: Iid,
        into: &CardDef,
    ) -> bool {
        if into
            .level
            .raw()
            .is_some_and(|level| self.restricted(target, Restriction::DigivolveToLevel(level)))
        {
            return false;
        }
        let Some((owner, zone, _)) = self.find_field_instance(target) else {
            return false;
        };
        // These are continuous effects, not printed evolution requirements (§3-4-7).
        if zone == FieldZone::Breeding {
            return true;
        }
        let Some((player, index)) = self.find_instance(target) else {
            return false;
        };
        let mut allowed = true;
        crate::state::for_each_stack_effect_set(
            &self.game.players[player].battle[index].stack,
            self.registry,
            self.game.turn,
            owner,
            target,
            |set, location, _| {
                if location == ActiveAt::Top
                    && let Some(restriction) = set.digivolve_into()
                    && crate::state::turn_scope_active(self.game.turn, owner, restriction.turn)
                    && !(restriction.accept)(LiveCard::loose(into))
                {
                    allowed = false;
                }
            },
        );
        allowed
    }

    // The second value records the particular rule lock for attribution.
    fn printed_digivolve_source_refusal(
        &self,
        player: Pid,
        target: Iid,
        line_query: LineQuery<'_>,
    ) -> Option<(FailReason, bool)> {
        let Some((owner, _, _)) = self.find_field_instance(target) else {
            return Some((FailReason::Gone, false));
        };
        if owner != player {
            return Some((FailReason::NotEligible, false));
        }
        let Some(source) = self.board.live_field_top(self.registry, target) else {
            return Some((FailReason::Gone, false));
        };
        // Q2261: a printed Tamer-source line does not treat it as a Digimon. A 「として扱い」
        // source answers with the card type that sentence gave it, so King Drasil blocks it
        // exactly like the treat-the-Tamer-as-a-Lv.3-Digimon spirit line (Q2260).
        if self.digivolve_locked_by_breeding(player) && !line_query.source.is_tamer(&source) {
            return Some((FailReason::Prohibited, true));
        }
        let treated_lock = match line_query.source {
            SourceMatch::TreatedAs(source) => self.source_as_digivolve_locked(target, source),
            _ => false,
        };
        (self.restricted(target, Restriction::Digivolve) || treated_lock)
            .then_some((FailReason::Prohibited, false))
    }

    /// The ONE answer to "which cards in `zone` could this effect digivolve `target` into right
    /// now" — the same enumeration [`Sim::effect_digivolve`] runs, with the same mode, scope and
    /// cap. A card file asks this instead of reimplementing the judgment, so its candidate list
    /// and the op can never disagree.
    ///
    /// `IgnoreAll` consults no line (§8-1-2-2), so the only question left is the one the op's own
    /// choke point asks: is the card a Digimon card at all — unless a "players can't ignore
    /// digivolution requirements" lock is live (Q1741), and then the card must meet a printed line
    /// as it stands; a 「として扱い」 source still meets one, because adding card information is
    /// not ignoring a requirement (Q1743).
    pub(in crate::internals) fn public_card_digivolution_qualified(
        &self,
        player: Pid,
        target: Iid,
        card: &str,
        origin: DigivolveOrigin,
    ) -> bool {
        self.registry.get(card).is_some_and(|into| {
            into.card_type == CardType::Digimon
                && !self
                    .printed_effect_digivolve_lines(player, into, target, origin, LineQuery::PLAIN)
                    .is_empty()
        })
    }

    pub(in crate::internals) fn under_tamer_digivolution_candidates(
        &self,
        player: Pid,
        target: Iid,
        accept: impl Fn(LiveCard<'_>) -> bool,
    ) -> Vec<(Iid, usize)> {
        self.board
            .battle(player)
            .filter(|inst| {
                self.board
                    .live_top(self.registry, inst.iid())
                    .is_some_and(|card| card.is_tamer())
            })
            .flat_map(|inst| {
                inst.under_cards(self.registry)
                    .filter(|(_, card)| {
                        accept(*card)
                            && self.public_card_digivolution_qualified(
                                player,
                                target,
                                card.definition().number,
                                DigivolveOrigin::UnderTamer,
                            )
                    })
                    .map(move |(position, _)| (inst.iid(), position))
            })
            .collect()
    }

    #[allow(clippy::too_many_arguments)] // The three axes and the cap ride along with the zone.
    pub(in crate::internals) fn effect_digivolve_candidates(
        &self,
        player: Pid,
        target: Iid,
        zone: CardZone,
        requirements: &RequirementMode,
        lines: LineScope,
        line_cost_cap: Option<u8>,
        tamer_row: bool,
        accept: &dyn Fn(LiveCard<'_>) -> bool,
    ) -> Vec<usize> {
        if matches!(lines, LineScope::StandardActionRoutes) && zone != CardZone::Hand {
            return Vec::new();
        }
        let (cards, origin): (Vec<CardId>, DigivolveOrigin) = match zone {
            CardZone::Trash => (
                self.board.for_viewer(player).trash(player).to_vec(),
                DigivolveOrigin::Trash,
            ),
            CardZone::Hand => (
                self.board.for_viewer(player).own_hand().to_vec(),
                DigivolveOrigin::Hand,
            ),
            // Every other zone reaches a different executor with its own rules; listing the hand
            // for it would answer a question nobody asked.
            _ => return Vec::new(),
        };
        let line_query = self.line_query_for(requirements, line_cost_cap, tamer_row);
        // §8-1-2-2 asks no line whether it holds — unless the BT8-059 lock is live, and then even
        // an all-ignoring digivolution only goes through on a line the source meets by itself.
        // That gate is the executor's own reader (`digivolve_line_accepts`, the printed
        // `DigivolveReq` + `[Special Digivolution Condition]` lines), NOT this scope's enumeration:
        // asking a different question here is how a list and an op start disagreeing.
        let ignore_all_under_lock =
            matches!(requirements.rule(), crate::op::RequirementRule::IgnoreAll)
                && self.ignore_digivolve_requirements_locked().is_some();
        // Whether the SOURCE may digivolve at all is not a line question, so §8-1-2-2 leaves it
        // standing even when every requirement is ignored: a `Restriction::Digivolve` lock, the
        // King Drasil breeding lock (Q2259/Q2260 — it voids the ignore-reqs lines too) and a
        // target that is not this player's instance all refuse in the executor. Ask it once here,
        // or the list offers a card the op then turns down.
        if self
            .printed_digivolve_source_refusal(player, target, line_query)
            .is_some()
        {
            return Vec::new();
        }
        cards
            .iter()
            .enumerate()
            .filter(|(index, card)| {
                self.registry.get(card).is_some_and(|into| {
                    into.card_type == CardType::Digimon
                        && self.digivolve_destination_allowed(target, into)
                        && accept(LiveCard::loose(into))
                        && if ignore_all_under_lock {
                            crate::sim::digivolve_line_accepts(
                                self.board,
                                self.registry,
                                target,
                                card,
                            )
                        } else if matches!(
                            requirements.rule(),
                            crate::op::RequirementRule::IgnoreAll
                        ) {
                            true
                        } else {
                            !match lines {
                                LineScope::PrintedRequirements => self
                                    .printed_effect_digivolve_lines(
                                        player, into, target, origin, line_query,
                                    ),
                                // Q1680: the incoming physical card cannot pay its own permission.
                                LineScope::StandardActionRoutes => self.digivolve_card_lines(
                                    player,
                                    into,
                                    target,
                                    match self.hand_card(player, *index) {
                                        Some(card) => card.identity.cid,
                                        None => return false,
                                    },
                                    false,
                                    line_query,
                                ),
                            }
                            .is_empty()
                        }
                })
            })
            .map(|(index, _)| index)
            .collect()
    }

    /// The [`LineQuery`] one effect digivolution runs with — the ONE place the BT8-059 fold
    /// lives. §8-1-2-2's 「お互いは進化条件を無視できない」 lock forbids IGNORING and nothing else:
    /// **Q1740** exempts a cost waiver, **Q1743** exempts 「〜として扱い」 ("Effects that add to
    /// card information for digivolution aren't the same as effects that ignore digivolution
    /// requirements"), and **Q1741** catches the level waiver ("players can't ignore part of the
    /// digivolution requirements"). So only [`SourceMatch::LevelWaived`] drops back to the plain
    /// reading while the lock is live. Both the candidate query and the executor build their query
    /// here, or the list would offer a card the op then refuses.
    pub(super) fn line_query_for<'m>(
        &self,
        requirements: &'m RequirementMode,
        cost_cap: Option<u8>,
        tamer_row: bool,
    ) -> LineQuery<'m> {
        let source = match requirements.rule() {
            crate::op::RequirementRule::Respect | crate::op::RequirementRule::IgnoreAll => {
                SourceMatch::AsIs
            }
            crate::op::RequirementRule::IgnoreLevel => SourceMatch::LevelWaived,
            crate::op::RequirementRule::SourceTreatedAs(as_) => SourceMatch::TreatedAs(as_),
        };
        let source = if source.waives() && self.ignore_digivolve_requirements_locked().is_some() {
            SourceMatch::AsIs
        } else {
            source
        };
        LineQuery {
            source,
            cost_cap,
            tamer_row,
        }
    }

    pub(super) fn printed_hand_digivolution_qualified(
        &self,
        player: Pid,
        hand_index: usize,
        target: Iid,
    ) -> bool {
        self.board
            .for_viewer(player)
            .own_hand()
            .get(hand_index)
            .and_then(|card| self.registry.get(card))
            .is_some_and(|into| {
                !self
                    .printed_effect_digivolve_lines(
                        player,
                        into,
                        target,
                        DigivolveOrigin::Hand,
                        // This qualification backs the candidate pre-check of sites that build
                        // the effect op, so it asks the lines that op will.
                        LineQuery::EFFECT,
                    )
                    .is_empty()
            })
    }

    pub(super) fn trash_digivolution_qualified(
        &self,
        player: Pid,
        trash_index: usize,
        target: Iid,
    ) -> bool {
        self.board
            .for_viewer(player)
            .trash(player)
            .get(trash_index)
            .and_then(|card| self.registry.get(card))
            .is_some_and(|into| {
                !self
                    .printed_effect_digivolve_lines(
                        player,
                        into,
                        target,
                        DigivolveOrigin::Trash,
                        // This qualification backs the candidate pre-check of sites that build
                        // the effect op, so it asks the lines that op will.
                        LineQuery::EFFECT,
                    )
                    .is_empty()
            })
    }

    /// Whether the `conditional_digivolve_from` entry `c` accepts `source_card` (the source as it
    /// stands, §8-1-2-1 — a rewritten name or gained colour is the card's information, Q2080 /
    /// Q1728) and its board condition holds now. The one matcher behind the hand path and the
    /// printed-line path.
    pub(super) fn conditional_line_accepts(
        &self,
        player: Pid,
        target: Iid,
        source_card: &crate::LiveCard<'_>,
        referrer: &CardDef,
        c: &ConditionalDigivolveFrom,
    ) -> bool {
        let name_ok = match (c.from_name, c.from_name_contains) {
            (None, None) => c.from_pred.is_some(),
            _ => {
                // `referrer` is the card that PRINTS this line — 完全同一名称 lets it reach only
                // its own family's 「ハックモン」.
                c.from_name
                    .is_some_and(|n| crate::card_def::name_is_for(referrer, source_card, n))
                    || c.from_name_contains
                        .is_some_and(|n| source_card.name_contains(n))
            }
        };
        let pred_ok = c.from_pred.is_none_or(|p| p(source_card));
        name_ok && pred_ok && (c.condition)(&self.callback_ctx(target, player))
    }

    pub(super) fn printed_effect_digivolve_lines(
        &self,
        player: Pid,
        into: &CardDef,
        target: Iid,
        origin: DigivolveOrigin,
        line_query: LineQuery<'_>,
    ) -> Vec<DigivolveLine> {
        let Some(source) = self.board.live_field_top(self.registry, target) else {
            return Vec::new();
        };
        // ONE source-legality answer, read by every scan below — not just by this early return.
        // The spirit branch needs it too (a `treats_tamer_as_digimon: false` row has no guard of
        // its own against the lock), and gating on the value rather than on the order is what
        // keeps a later reordering from quietly re-opening it.
        let source_refused = self
            .printed_digivolve_source_refusal(player, target, line_query)
            .is_some();
        if !self.digivolve_destination_allowed(target, into)
            || into.card_type != CardType::Digimon
            || source_refused
        {
            return Vec::new();
        }
        let mut lines = self.printed_digivolve_lines(player, into, target, line_query);
        // A `[Special Digivolution Condition]` line the `DigivolveReq` form cannot express is still
        // a printed requirement (§8-1-2-1), so it is offered from every origin under the same rules
        // as the printed lines above: no "can't ignore requirements" lock touches it (§8-1-2-2 —
        // meeting a printed requirement ignores nothing, and Q1743 says the same of a source that
        // ADDS information to meet one), and the King Drasil lock was already
        // applied by `printed_digivolve_source_refusal` (Q2261 keeps a Tamer source). An effect-box
        // line is not a printed requirement and stays with the hand path.
        for (index, c) in into.conditional_digivolve_from.iter().enumerate() {
            if c.kind == DigivolveLineKind::Condition
                && self.conditional_line_accepts(player, target, &source.into_card(), into, c)
            {
                lines.push(DigivolveLine {
                    cost: c.cost,
                    base: c.cost,
                    requirement: DigivolveRequirement::Conditional(index),
                    granted_by: Some(into.number),
                });
            }
        }
        // The ＜Hybrid＞ card's TAMER-SOURCE line is printed on this card's own requirement box —
        // the dump lists it as a second requirement row with no level (BT18-022:
        // {blue/red, cost 3, level 3} and {blue/red, cost 3, level null}), and the Frontier faces
        // print 「テイマー：コスト3」 there. So it is a printed requirement like any other and
        // belongs to this scope, from either origin: what this scope excludes is only what ANOTHER
        // card's effect creates. The line is matched by the Tamer's own effective colours at
        // Lv.`se.method.printed_cost_level()` (Q1158/Q4633). **Q2913** says this row digivolves "from the Tamer as-is",
        // so BT13-007's lock does NOT reach it (Q2261 from the lock's side); only the EFFECT-box
        // 「として扱い」 row reads the Tamer as a Digimon, and that one the lock voids (Q2260).
        for (route, se) in into
            .digivolve_onto_tamer
            .iter()
            .enumerate()
            .filter(|_| line_query.tamer_row)
        {
            if !source_refused
                && source.is_tamer()
                && !(se.method.treats_as_digimon() && self.digivolve_locked_by_breeding(player))
                && self.spirit_evolve_target_ok(player, se, target)
            {
                let tamer_colors = self.board.effective_colors(self.registry, target);
                let spirit = |index, cost: i32| DigivolveLine {
                    cost,
                    base: cost,
                    requirement: DigivolveRequirement::Spirit(route, index),
                    granted_by: Some(into.number),
                };
                match se.cost {
                    // The printed level-`se.method.printed_cost_level()` row(s). A name- or trait-scoped row names a
                    // Digimon and so can never be the Tamer row.
                    SpiritCost::PrintedLine => {
                        for (index, req) in into.digivolve.iter().enumerate() {
                            if req
                                .level
                                .is_none_or(|l| l == se.method.printed_cost_level())
                                && req.colors.iter().all(|c| tamer_colors.contains(c))
                                && req.name.is_none()
                                && req.name_exact.is_none()
                                && req.in_text.is_none()
                                && req.traits.is_empty()
                            {
                                lines.push(spirit(Some(index), req.cost));
                            }
                        }
                    }
                    // 「テイマー：コストN」 — its own printed row, at its own price.
                    SpiritCost::Memory(n) => lines.push(spirit(None, n)),
                    // BT7-112's row is printed HAND-ONLY: 「手札のこのカードは、…10枚を…デッキの下
                    // に戻すことで、自分のテイマーをLv.6のデジモンとして扱い進化できる」, and Q1680
                    // has the declaration happen "after declaring a digivolution and revealing this
                    // card". A card sitting in the trash is not revealed from the hand, so the row
                    // is not available to it.
                    SpiritCost::PlaceCards { .. } => {}
                }
            }
        }
        if origin == DigivolveOrigin::Hand
            && !crate::state::digivolve_source_in_breeding(self.game, target)
            && let Some(price) = into.dynamic_digivolve_cost
        {
            let cost = price(&self.callback_ctx(target, player));
            for line in &mut lines {
                line.cost = cost;
                line.base = cost;
            }
        }
        // Q3360: a 「進化コストN以下で進化できる」 face restricts WHICH line may be used, read on
        // the line's own cost before the surcharge and the reductions.
        lines.retain(|line| line_query.admits_cost(line.cost));
        lines
    }

    fn digivolve_card_lines(
        &self,
        player: Pid,
        hand_def: &CardDef,
        target: Iid,
        incoming: Cid,
        spirit_cost_paid: bool,
        line_query: LineQuery<'_>,
    ) -> Vec<DigivolveLine> {
        let Some((tp, zone, _)) = self.find_field_instance(target) else {
            return Vec::new();
        };
        if tp != player {
            return Vec::new(); // §8-1: you digivolve YOUR own Digimon
        }
        // A4 (ST17-08): "can't digivolve until …" forbids this instance as a digivolution source.
        if self.restricted(target, Restriction::Digivolve)
            || !self.digivolve_destination_allowed(target, hand_def)
        {
            return Vec::new();
        }
        // N6 (BT21-081 Owen Dreadnought / retroactively BT20-088 Violet Inboots): a TAMER
        // card that PRINTS digivolve requirements can be digivolved INTO from a field Digimon source.
        // Tamers & Digimon share `Player::battle`, so the Tamer simply stacks onto the source's top —
        // the instance BECOMES a Tamer with the former Digimon's cards as its digivolution cards, with
        // NO zone move and NO change to the generic `do_digivolve_stack` executor. Allow a Tamer hand
        // target ONLY when it prints digivolve lines (a plain Tamer has none → still rejected); the
        // printed-line scan below gates the source's colour/level exactly as for a Digimon target.
        // (The spirit `digivolve_onto_tamer` path is the INVERSE — a Tamer SOURCE digivolving into a
        // Hybrid Digimon hand card — and keeps its Digimon hand card, so the two never overlap.)
        let into_digivolving_tamer =
            hand_def.card_type == CardType::Tamer && !hand_def.digivolve.is_empty();
        if hand_def.card_type != CardType::Digimon && !into_digivolving_tamer {
            return Vec::new();
        }
        // The source AS A CARD — one carrier for every question this function puts to
        // it. `is_tamer()` is the card-type membership question; `digivolve_grants()` /
        // `digivolve_into()` / `number()` are printed STRUCTURE (no effect adds or removes a
        // requirement line), named as such on `CardFacts`.
        let Some(from) = self.board.live_field_top(self.registry, target) else {
            return Vec::new();
        };
        // A3 (BT13-007 King Drasil): "[Breeding] all your Digimon can't digivolve". This
        // blocks every Digimon-source digivolve line + the treat-Tamer-as-Lv3 SPIRIT line + the
        // grant/conditional ignore-reqs lines (Q2259/Q2260), but NOT a PRINTED digivolve-from-Tamer
        // requirement line (Q2261 — a Digimon digivolving FROM a Tamer source stays legal). So: when
        // the lock is live, keep the printed-line scan ONLY for a TAMER source (`from`), and skip the
        // spirit/grant/conditional lines entirely (below). Computed once here.
        let breeding_locked = self.digivolve_locked_by_breeding(player);
        let printed_lines_blocked = breeding_locked && !line_query.source.is_tamer(&from);
        // (§3-4-7-3): the SOURCE sits in the breeding area, so no EFFECT may price this
        // digivolution — not a granted ignore-reqs line (Q6388), not the in-hand card's effect-box
        // line (Q1042/Q1291), not the opponent's surcharge, not the ＜Delay＞ one-shot. The printed
        // requirement lines, the `[Special Digivolution Condition]` lines and the §8-1-3 draw are
        // CONDITIONS and RULES, not effects, and are untouched. Same question as
        // `state::digivolve_source_in_breeding` (which the iid-only callers use); read here off the
        // zone this function already resolved.
        let source_in_breeding = zone == FieldZone::Breeding;
        // NEW-5 / : the source as the requirement matcher must read it — a
        // battle-area source answers with its effective colours and current name, a breeding-area
        // one with its print (§3-4-7: no live persistents there). `from` above stays the printed
        // def, which is what the surrounding reads (card type, `digivolve_into`, `number`) want.
        let Some(source_card) = self.board.live_field_top(self.registry, target) else {
            return Vec::new();
        };
        let mut costs = if printed_lines_blocked {
            Vec::new()
        } else {
            self.printed_digivolve_lines(player, hand_def, target, line_query)
        };
        // M3 (BT7-040 Rasenmon): a DYNAMIC base cost — "when digivolving into this card
        // from your hand, the cost is <board value>". OVERRIDE every PRINTED-line cost with `f(ctx)`
        // (the printed Lv.5/yellow REQUIREMENT still gates the line above — this is not an
        // ignore-reqs alternate line). Applied BEFORE the spirit/grant/conditional lines (those keep
        // their own costs) and BEFORE the reduction machinery below (Q1568: cost MINUS reductions).
        // (§3-4-7-3): NOT for a breeding-area source. BT7-040 prints this under `[Effect]`
        // ("When digivolving into this card from your hand, the memory cost … is equal to the
        // number of cards in your security stack"), and it OVERRIDES the printed line's cost — an
        // effect pricing the digivolution, which a breeding card can't be affected by.
        //
        // `dynamic_line_cost` above is deliberately NOT gated, and the difference is structural
        // rather than which field it happens to live in: it takes a `&DigivolveReq` because it
        // prices ONE requirement line, and BT24-101's is printed under `[Special Digivolution
        // Condition]` — a digivolution CONDITION, which the breeding area honours like any printed
        // cost. A future card that prints a PER-LINE cost in its effect box would break that
        // alignment and need the per-entry `DigivolveLineKind` treatment.
        if let Some(f) = hand_def
            .dynamic_digivolve_cost
            .filter(|_| !source_in_breeding)
        {
            let ctx = self.callback_ctx(target, player);
            let base = f(&ctx);
            for line in costs.iter_mut() {
                line.cost = base;
            }
        }
        // M2 (BT4 Spirit Evolution): a ＜Hybrid＞ hand card "may digivolve from your hand
        // onto your [colour] Tamer, treating the Tamer as a Lv.3 Digimon" (Q1158/4633). Add a line
        // when the TARGET is the controller's Tamer of the declared colour: evaluate the hand card's
        // own printed `digivolve` lines against a SYNTHETIC "Lv.3 Digimon of the Tamer's effective
        // colours" source (so the Hybrid uses its normal Lv.3-line cost, and printed normal Lv.3
        // lines coexist). The whole standard digivolve machinery is reused downstream — `digivolve`
        // stacks the hand card onto the Tamer's instance, keeping its iid/`played_this_turn`
        // (Q1161/1162), and on deletion the Tamer trashes as a digivolution card (Q1159/1163).
        // A3 (BT13-007): the King Drasil breeding lock blocks the treat-Tamer-as-a-Lv3
        // EFFECT-box row (Q2260) and not the requirement box's own from-a-Tamer row, which
        // digivolves from the Tamer as-is (Q2913/Q2261).
        for (route, se) in hand_def.digivolve_onto_tamer.iter().enumerate() {
            if from.is_tamer() && !(se.method.treats_as_digimon() && breeding_locked) {
                // S2: the spirit name/colour + under-card gate, factored into the ONE
                // [`Reader::spirit_evolve_target_ok`] shared with the effect-driven
                // [`Sim::spirit_evolve_by_effect`] (BT21-091 Spirit Evolution!) so legality has a
                // single source. `tamer_colors` (printed ∪ AddColor) is kept here for the PrintedLine
                // arm, which evaluates the hand card's printed level-`se.method.printed_cost_level()` lines against the
                // Tamer's effective colours.
                let tamer_colors = self.board.effective_colors(self.registry, target);
                // Every arm below is a SPIRIT line, so it is authorized by the hand card's own
                // `digivolve_onto_tamer` — including the `PrintedLine` arm, whose costs come from
                // `hand_def.digivolve` but which only exist because the spirit gate passed.
                let spirit = |index, cost: i32| DigivolveLine {
                    cost,
                    base: cost,
                    requirement: DigivolveRequirement::Spirit(route, index),
                    granted_by: Some(hand_def.number),
                };
                if self.spirit_evolve_target_ok(player, se, target) {
                    match se.cost {
                        // PrintedLine (today's behaviour): the hand card's own printed level-`level`
                        // line cost(s) — every matching printed line coexists (Q1158).
                        SpiritCost::PrintedLine => {
                            for (index, req) in hand_def.digivolve.iter().enumerate() {
                                let level_ok = req
                                    .level
                                    .is_none_or(|l| l == se.method.printed_cost_level());
                                let color_ok = req.colors.iter().all(|c| tamer_colors.contains(c));
                                // A Tamer has no Digimon name/traits, so a name/trait-scoped line
                                // never applies to Spirit Evolution (it would name a Digimon).
                                let no_name_trait = req.name.is_none()
                                    && req.name_exact.is_none()
                                    && req.in_text.is_none()
                                    && req.traits.is_empty();
                                if level_ok && color_ok && no_name_trait {
                                    costs.push(spirit(Some(index), req.cost));
                                }
                            }
                        }
                        // Memory(n): a single fixed-cost line ("for a memory cost of N") — the
                        // card's printed Lv.3 line cost does NOT apply (BT7-011/022/…).
                        SpiritCost::Memory(n) => costs.push(spirit(None, n)),
                        // The cards pay the permission condition. Memory still uses a matching
                        // printed line; the publicly declared incoming card is never a material.
                        SpiritCost::PlaceCards { count, pred } => {
                            let eligible = spirit_cost_paid
                                || self.spirit_place_available(player, count, pred, incoming);
                            if eligible {
                                for (index, req) in hand_def.digivolve.iter().enumerate() {
                                    if req
                                        .level
                                        .is_none_or(|level| level == se.method.printed_cost_level())
                                        && req
                                            .colors
                                            .iter()
                                            .all(|color| tamer_colors.contains(color))
                                        && req.name.is_none()
                                        && req.name_exact.is_none()
                                        && req.in_text.is_none()
                                        && req.traits.is_empty()
                                    {
                                        costs.push(spirit(Some(index), req.cost));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        // M3 (BT8-059): "Players can't ignore digivolution requirements" voids BOTH the
        // O1 granted-line and the N6 conditional-line alternates below — they are the two
        // declarative "ignoring its digivolution requirements" lines (each bypasses `digivolve_line_ok`).
        // Computed ONCE here so a future ignore-reqs line can't forget the guard (the recurring
        // "擴張既有路徑沒重套規則" class). The printed lines above (which enforce reqs), DNA/burst/
        // app-fusion (Q1739), and cost waivers (Q1740) are untouched.
        let ignore_reqs_lock = self.ignore_digivolve_requirements_locked();
        let ignore_reqs_locked = ignore_reqs_lock.is_some();
        // O1: granted alternate digivolution lines printed on the SOURCE's top card (`from`)
        // — "this Digimon can digivolve into a [X] in your hand for cost N, ignoring its
        // digivolution requirements" gated by a board condition (e.g. ST7-03 Guilmon →
        // Gallantmon when the opponent has a Lv.6+ Digimon). Adds a line on top of the
        // printed `digivolve` ones; everything downstream (pay, stack, §8-1-3 draw, [When
        // Digivolving]) reuses the normal path, so the cost just joins this list.
        for (author, index, g) in self.source_digivolve_grants(target) {
            if ignore_reqs_locked || breeding_locked || source_in_breeding {
                // M3 (BT8-059): a granted ignore-reqs line isn't offered while that lock is live.
                // A3 (BT13-007): a granted alternate digivolve LINE is a digivolution of
                // the controller's Digimon — blocked by the King Drasil breeding lock (Q2259).
                // (§3-4-7-3, Q6388): all 9 grants are printed in an effect box (the
                // `[Special Digivolution Condition]` those cards ALSO print lives in
                // `DigivolveReq`, a different field), so a breeding source gets none of them.
                break;
            }
            let turn_ok = crate::state::turn_scope_active(self.game.turn, player, g.turn);
            // M2 (BT6-060): the legal target is either a PREDICATE match (e.g. "[Three
            // Musketeers] in its type") or — the common O1 case — the EXACT `into_name`. A name is a
            // degenerate predicate, so this widens the single grant rather than minting a parallel one.
            let target_ok = g.into_pred.map_or_else(
                || crate::card_def::name_is(hand_def, g.into_name),
                |p| p(LiveCard::loose(hand_def)),
            );
            if g.active_at == ActiveAt::Top && turn_ok && target_ok {
                let ctx = self.callback_ctx(target, player);
                if (g.condition)(&ctx) {
                    // Authorized by the SOURCE's top card, not the hand card.
                    costs.push(DigivolveLine {
                        cost: g.cost,
                        base: g.cost,
                        requirement: DigivolveRequirement::Granted {
                            source: author.number,
                            index,
                        },
                        granted_by: Some(author.number),
                    });
                }
            }
        }
        // N6 (BT2-111 Beelzemon): conditional alternate lines printed on the IN-HAND
        // TARGET card (`hand_def`) — "while <board condition>, your [from_name] can digivolve
        // into this card for cost N, ignoring this card's digivolution requirements". The mirror
        // of O1 but TARGET-side: it ignores `hand_def`'s printed reqs, available only when the
        // SOURCE's top is named `from_name` (alias-aware) AND the condition holds. Joins the cost
        // list like any other satisfied line.
        for (index, c) in hand_def.conditional_digivolve_from.iter().enumerate() {
            // Per line, by what the line IS (§8-1-2-1/-2): an effect-box line ignores the printed
            // requirements, so the "can't ignore requirements" lock (BT8-059) and the King Drasil
            // lock (Q2259) void it; a `[Special Digivolution Condition]` line is a printed
            // requirement — no lock on ignoring touches it, and King Drasil blocks it only for a
            // non-Tamer source, exactly like the printed lines above (Q2261).
            let locked = match c.kind {
                DigivolveLineKind::EffectBox => ignore_reqs_locked || breeding_locked,
                DigivolveLineKind::Condition => printed_lines_blocked,
            };
            if locked {
                continue;
            }
            // (§3-4-7-3, Q1042/Q1291): `continue`, not `break` — unlike the locks above,
            // this is a property of the LINE, not of the card or the board, so it cannot end the
            // scan. An effect-box line ("your [Impmon] can digivolve into this card…") can't reach
            // a breeding source; the `[Special Digivolution Condition]` text half is a condition
            // and still can. No shipped card yet puts both kinds in THIS array (BT14-101 /
            // BT15-101 print both, but their SDC half lands in `digivolve`), so the choice is
            // proven by a two-entry synthetic in `digivolution_source_area_tests`, not by a real card.
            if source_in_breeding && c.kind == DigivolveLineKind::EffectBox {
                continue;
            }
            // M11: the source's top matches by EXACT name (`from_name`, bare "[X]")
            // OR by name-CONTAINS (`from_name_contains`, "w/[X] in its name") — at most one set.
            // N10 (BT23-070): a pred-only line (no name field) matches on the predicate
            // alone; a line with both requires name AND predicate ("w/[Belphemon] in name w/o
            // [X Antibody] trait").
            // Every `from_*` half reads the SOURCE as it stands (`source_card`) —
            // the name halves and `from_pred` alike. §8-1-2-1 matches a line against the card's
            // CURRENT information, and a `from_pred` asking a colour (EX12-063 "non-white",
            // BT25-084 "w/o 3 colors") or a name is asking something the board can change
            // (Q2080/Q2081, Q1728/Q1729). Level / trait questions come out the same either way —
            // no effect changes those — but they now route through the one live carrier too.
            if self.conditional_line_accepts(player, target, &source_card.into_card(), hand_def, c)
            {
                // The TARGET-side mirror of O1: authorized by the in-hand card itself.
                costs.push(DigivolveLine {
                    cost: c.cost,
                    base: c.cost,
                    requirement: DigivolveRequirement::Conditional(index),
                    granted_by: Some(hand_def.number),
                });
            }
        }
        // M3 (EX3-016 SnowAgumon / EX3-019 Paledramon): the opponent-digivolve SURCHARGE
        // — "[Opponent's Turn] when an opponent's Digimon with no digivolution cards would digivolve,
        // increase the digivolution cost by 1". Applied to EVERY line's base cost BEFORE the
        // reductions below (Q1568: cost MINUS reductions; Q3384: an unpayable increased cost fails the
        // digivolve). The source's "no digivolution cards" precondition reads `base.stack.len() <= 1`
        // (top only). A DNA digivolve pays its own path (see `dna_digivolve_cost`); this is the
        // standard §8-1 hand-digivolve line.
        // (§3-4-7-3): NOT for a breeding-area source. The surcharge's SOURCE is in the
        // opponent's battle area, but what it AFFECTS is our digivolving Digimon — and a breeding
        // card can't be affected by effects. The gate cuts in the player's favour here; it is the
        // same sentence either way.
        // Q3360: the cap picks which lines are admissible at all, on their own cost — before the
        // surcharge below and before the reductions after it.
        costs.retain(|line| line_query.admits_cost(line.cost));
        for line in &mut costs {
            let treatment =
                line_source_treatment(target, hand_def, line.requirement, line_query.source);
            let surcharge =
                self.opponent_digivolve_surcharge(player, &[target], treatment.as_slice());
            line.cost = line.cost.saturating_add(surcharge);
        }
        // The DECLARATIVE digivolve-cost reductions (the source's `digivolve_cost_mods` Σ, the
        // ＜Delay＞ one-shot, and the G conditional one-shot) all apply here, in this
        // order, each gated by the SAME M5 lock — moved the whole computation into
        // `Reader::digivolve_price`, which every other digivolve executor now shares.
        for line in &mut costs {
            line.base = line.cost;
        }
        self.apply_declarative_digivolve_reductions(
            player,
            target,
            hand_def,
            line_query.source,
            &mut costs,
        );
        costs
    }

    fn digivolving_source_is_digimon(
        &self,
        iid: Iid,
        treatments: &[DigivolveSourceTreatment],
    ) -> bool {
        treatments
            .iter()
            .find(|source| source.iid == iid)
            .map_or_else(
                || {
                    self.board
                        .live_field_top(self.registry, iid)
                        .is_some_and(|source| source.is_digimon())
                },
                |source| source.card_type == CardType::Digimon,
            )
    }

    fn digivolving_source_colors(
        &self,
        iid: Iid,
        treatments: &[DigivolveSourceTreatment],
    ) -> Vec<Color> {
        treatments
            .iter()
            .find(|source| source.iid == iid)
            .and_then(|source| source.colors.clone())
            .unwrap_or_else(|| self.board.effective_colors(self.registry, iid))
    }

    fn digivolving_source_level(
        &self,
        iid: Iid,
        treatments: &[DigivolveSourceTreatment],
    ) -> Option<u8> {
        treatments
            .iter()
            .find(|source| source.iid == iid)
            .map(|source| source.level)
            .or_else(|| {
                self.board
                    .live_field_top(self.registry, iid)
                    .and_then(|source| source.effective_level().raw())
            })
    }

    fn surcharge_matches_source(
        &self,
        sources: &[Iid],
        treatments: &[DigivolveSourceTreatment],
    ) -> bool {
        // Q3382/Q3383: the subject is an opponent's Digimon, including a Tamer treated as one.
        !sources
            .iter()
            .any(|&iid| crate::state::digivolve_source_in_breeding(self.game, iid))
            && sources.iter().any(|&iid| {
                self.digivolving_source_is_digimon(iid, treatments)
                    && self.instance_has_no_undercards(iid)
            })
    }

    /// M3 (EX3-016 SnowAgumon / EX3-019 Paledramon): the total opponent-digivolve
    /// SURCHARGE applied to a digivolution by `digivolver` whose source has no digivolution cards —
    /// the Σ of `opponent_digivolve_surcharge` over every UNDER-CARD (an inherited-box source) on
    /// the digivolver's OPPONENT's BATTLE-area board. Gated on `game.turn == digivolver` (the
    /// `[Opponent's Turn]` scope from the surcharge source's view) AND `source_no_undercards`
    /// (Q3379: each source instance stacks +N; Q3380/Q3381: a DNA digivolve is ONE event → the DNA
    /// caller passes `source_no_undercards = at least one source has no under-cards`, applied once).
    /// Returns 0 unless both gates hold. Scans BATTLE only (an active digivolution stack's inherited
    /// box). This surcharge is collected from active battle-area sources.
    fn opponent_digivolve_surcharge(
        &self,
        digivolver: Pid,
        sources: &[Iid],
        source_treatments: &[DigivolveSourceTreatment],
    ) -> i32 {
        let source_no_undercards = self.surcharge_matches_source(sources, source_treatments);
        let mut total: i32 = 0;
        self.for_each_opponent_surcharge_source(digivolver, source_no_undercards, |d| {
            total = total.saturating_add(i32::from(d.definition().opponent_digivolve_surcharge));
        });
        total
    }

    /// The ONE scan behind the surcharge: invokes `f` for each opponent under-card that carries a
    /// non-zero `opponent_digivolve_surcharge` right now. Shared by the total above and the
    /// Attribution at the pay site, so the two can never disagree about WHICH cards
    /// priced a digivolution.
    fn for_each_opponent_surcharge_source(
        &self,
        digivolver: Pid,
        source_no_undercards: bool,
        mut f: impl FnMut(LiveCard<'_>),
    ) {
        if !source_no_undercards || self.game.turn != digivolver || digivolver >= 2 {
            return;
        }
        let opp = 1 - digivolver;
        let Some(opp_player) = self.game.players.get(opp) else {
            return;
        };
        for inst in &opp_player.battle {
            // Under-cards = every stack position BELOW the active top (§4-3-2 digivolution cards).
            if let Some((_top, under)) = inst.stack.split_last() {
                for c in under {
                    if let Some(d) = c.face_up().and_then(|c| self.registry.get(c))
                        && d.opponent_digivolve_surcharge > 0
                    {
                        f(LiveCard::loose(d));
                    }
                }
            }
        }
    }

    /// M3: whether field instance `iid`'s stack has NO digivolution cards (only the
    /// active top). The "no digivolution cards" precondition of the opponent-digivolve surcharge.
    /// An unknown iid reads as `false` (no surcharge on a non-instance) — no-panic.
    fn instance_has_no_undercards(&self, iid: Iid) -> bool {
        self.find_field_instance(iid)
            .and_then(|(p, zone, i)| match zone {
                FieldZone::Battle => self.game.players.get(p)?.battle.get(i),
                FieldZone::Breeding => self.game.players.get(p)?.breeding.get(i),
            })
            .is_some_and(|inst| {
                inst.stack.len()
                    + self
                        .game
                        .declared_count(ZoneId::Under(iid, UnderPile::Stack))
                    <= 1
            })
    }

    /// S2 §8-1 / M2 (BT4 Spirit Evolution): whether `player`'s field instance `target`
    /// is a legal SPIRIT-evolution host for a hand card whose `digivolve_onto_tamer == Some(se)` —
    /// `target`'s TOP must be the controller's Tamer whose name/colour matches `se`, carrying ≥
    /// `se.min_under_cards` matching digivolution cards. The SHARED gate behind the player Main-phase
    /// spirit line ([`Reader::digivolve_costs`]) and the effect-driven [`Sim::spirit_evolve_by_effect`]
    /// (BT21-091), so the name/colour/under-card legality has a SINGLE source. Does NOT check the
    /// breeding lock / `Restriction::Digivolve` / the turn-phase window — each caller applies the
    /// gates appropriate to its context.
    // Q3422: a Tamer treated as a Digimon must obey whole-side Digimon restrictions.
    fn source_as_digivolve_locked(&self, target: Iid, source: &crate::SourceAs) -> bool {
        let Some((owner, FieldZone::Battle, _)) = self.find_field_instance(target) else {
            return false;
        };
        self.game.timed_auras.iter().any(|a| {
            a.controller < self.game.players.len()
                && source.card_type == CardType::Digimon
                && a.restriction == Some(Restriction::Digivolve)
                && owner
                    == match a.side {
                        AuraSide::Own => a.controller,
                        AuraSide::Opponent => 1 - a.controller,
                    }
                && crate::state::timed_aura_recipient_as_ok(
                    self.board,
                    self.registry,
                    a,
                    target,
                    Some(source),
                )
                && a.provenance
                    .is_none_or(|p| !self.board.effect_is_dormant(self.registry, target, p))
        })
    }

    pub(crate) fn spirit_evolve_target_ok(
        &self,
        player: Pid,
        se: &SpiritEvolution,
        target: Iid,
    ) -> bool {
        let Some((tp, zone, ti)) = self.find_field_instance(target) else {
            return false;
        };
        if tp != player {
            return false; // §8-1: you spirit-evolve YOUR own Tamer
        }
        let base = match zone {
            FieldZone::Battle => &self.game.players[tp].battle[ti],
            FieldZone::Breeding => &self.game.players[tp].breeding[ti],
        };
        let Some(from) = self.board.live_field_top(self.registry, target) else {
            return false;
        };
        if !from.is_tamer() {
            return false; // the spirit direction stacks ONTO a Tamer (the Tamer is the source)
        }
        if se.method.treats_as_digimon()
            && self.source_as_digivolve_locked(
                target,
                &crate::SourceAs {
                    card_type: CardType::Digimon,
                    colors: &[],
                    level: se.method.printed_cost_level(),
                },
            )
        {
            return false;
        }
        // E2/N2: a NAME-keyed line (alias-aware) REPLACES the colour gate; an empty `names` keeps
        // the colour gate (`se.color == None` = any-colour, BT7-112 Susanoomon Q1692). The Tamer's
        // EFFECTIVE colours include AddColor grants.
        // ONE carrier answers both halves, and it is the field-wide `FieldCard::at` the
        // other converted sites use. This function accepts a BREEDING target (`find_field_instance`
        // above), while the free `crate::name_matches_is` / `crate::effective_colors` it used to
        // call resolve through the battle-only `find_instance` and would answer "no name, no
        // colour" for one. Consistency, not a live bug: §6-4-1 keeps Tamers out of the breeding
        // area and the `CardType::Tamer` gate above rejects everything else, so no reachable board
        // hits that half of the mismatch today.
        let Some(source_card) = self.board.live_field_top(self.registry, target) else {
            return false;
        };
        let name_ok = se.accepts_identity(&source_card);
        // N2: the Tamer SOURCE must ALREADY carry ≥ `min_under_cardsunder_pred`-matching
        // digivolution cards (the stack BELOW the top). Q2925/2966/3055: ≥N (more still qualifies).
        let under_gate_ok = se.min_under_cards == 0 || {
            let pred = se.under_pred;
            base.stack
                .split_last()
                .map(|(_top, under)| under)
                .unwrap_or(&[])
                .iter()
                .filter_map(StackCard::face_up)
                .filter_map(|c| self.registry.get(c))
                .filter(|d| pred.is_none_or(|p| p(LiveCard::loose(d))))
                .count()
                >= se.min_under_cards as usize
        };
        name_ok && under_gate_ok
    }

    /// REFACTOR-10: apply ALL declarative digivolve-cost reductions to `costs`, with the M5 lock
    /// checked ONCE. The single home for "reduce the cost by N" mechanisms so a new one can't
    /// silently skip the §1-3-9 boundary guard (the recurring "擴張既有路徑沒重套規則" bug class).
    ///
    /// M5 (ST20-07): a live "your opponent can't reduce digivolution costs" lock
    /// (`digivolve_cost_reduction_suppressed`) suppresses EVERY reduction below. The qualifying
    /// lines themselves (printed + O1 granted, each at its own cost) are NOT reductions and stay
    /// untouched — and `dynamic_digivolve_cost` (a base-cost OVERRIDE) was already applied by the caller
    /// BEFORE this, not here (Q1568: cost MINUS reductions). The exact application ORDER is
    /// preserved: `digivolve_cost_mods` Σ → flat ＜Delay＞ one-shot → conditional one-shot; each
    /// floors every cost at 0.
    fn apply_declarative_digivolve_reductions(
        &self,
        player: Pid,
        target: Iid,
        hand_def: &CardDef,
        source: SourceMatch<'_>,
        costs: &mut [DigivolveLine],
    ) {
        // Q2913: ordinary Tamer and treat-as-Digimon routes have different effect subjects.
        for line in costs.iter_mut() {
            let treatment = line_source_treatment(target, hand_def, line.requirement, source);
            line.cost = self
                .digivolve_price(
                    player,
                    DigivolveOrigin::Hand,
                    &[target],
                    treatment.as_slice(),
                    hand_def,
                    line.cost,
                )
                .cost;
        }
    }

    /// The ONE answer to "what does this digivolution actually cost, and which one-shots
    /// did paying it burn". `base` is whatever the CALLER's own cost system produced — a printed or
    /// granted §8-1 line, an effect-fixed cost (`Op::DigivolveFrom{Hand,Trash,UnderTamer}`), a DNA
    /// cost, a burst cost, an app-fusion cost, a ＜Blast Digivolve＞ discounted line. This function
    /// owns everything that happens to that number afterwards, so a new digivolve executor cannot
    /// silently skip a reduction, the §1-3-9 floor, or the §3-4-7-3 breeding exclusion.
    ///
    /// Reductions apply in a FIXED order — `digivolve_cost_mods` Σ → flat ＜Delay＞ one-shot →
    /// G conditional one-shot — each flooring at 0 (Q1568: cost MINUS reductions).
    ///
    /// Read-only on purpose: `preview.rs` and `legal_actions` ask this same question, and the
    /// interactive §15-8-5 `WouldDigivolve` window (`Sim::poll_would_digivolve`) cannot live here
    /// because it is `&mut` and may pause. Callers subtract that window's reduction from `base`
    /// BEFORE asking — except the standard §8-1 executor, which prices its lines first (inside
    /// `digivolve_costs`) and subtracts the window at its own pay site AFTER. The two orders
    /// cannot disagree on the number paid: every step is a nonnegative subtraction under the
    /// shared §1-3-9 floor (Q1568: cost MINUS reductions), so either order resolves to
    /// `max(base − Σ, 0)`.
    /// `sources` is EVERY instance that is digivolving — one for the ten single-source executors,
    /// TWO for a §8-2 DNA digivolve. The per-source `digivolve_cost_mods` Σ runs over all of them
    /// ("when THIS Digimon would digivolve…" is printed on each, and in a DNA digivolve both are);
    /// the two one-shots apply ONCE, because a DNA digivolve is ONE event.
    ///
    /// No ruling names the DNA case. The reason to SUM is that each material carries its own,
    /// independently printed ability, exactly like the several `digivolve_cost_mods` entries down
    /// ONE source's stack, which already sum via `for_each_stack_mod` — §8-2-2-5 ("effects
    /// affecting digivolution also affect DNA digivolution") gives no basis for silencing one
    /// material's printed line because a second material is present. The M3 surcharge is NOT the
    /// same shape and is a weaker analogy than it looks: it applies once because it reads a single
    /// opponent-board quantity that does not change with which material triggered it
    /// (Q3379/Q3380/Q3381), which is why the ONE-SHOTS follow it and the Σ does not.
    pub(super) fn digivolve_price(
        &self,
        player: Pid,
        origin: DigivolveOrigin,
        sources: &[Iid],
        source_treatments: &[DigivolveSourceTreatment],
        into: &CardDef,
        base: i32,
    ) -> DigivolvePrice {
        let mut priced = DigivolvePrice {
            cost: base.max(0),
            burns_flat_one_shot: false,
            burns_cond_one_shot: false,
            cond_returns_at_eot: false,
        };
        // (§3-4-7-3): a breeding-area source takes NO reduction and BURNS NO one-shot —
        // the only case where both halves switch off together. Ruled directly, not inferred: Q979
        // (BT1-109 Smashed Potatoes) and Q3259 (EX1-071 Win Rate) answer "no" for a breeding
        // digivolve, Q979 giving the general reason ("since the card doesn't specify breeding
        // areas, the effect doesn't apply to Digimon there"), and Q1038's wording is "does not
        // activate" rather than "activates with no effect" — which is why the player's ＜Delay＞ is
        // still waiting for a battle-area digivolution afterwards.
        if sources
            .iter()
            .any(|&s| crate::state::digivolve_source_in_breeding(self.game, s))
        {
            return priced;
        }
        // M5 (ST20-07) suppresses the REDUCTIONS, but the two one-shots part ways on whether the
        // suppressed digivolution still SPENDS them — and they always have:
        //   * the flat ＜Delay＞ one-shot burns anyway. "The NEXT time one of your Digimon would
        //     digivolve" happened; the lock denied the discount, it did not un-happen the trigger.
        //     (`m5_denied` attribution counts exactly this as the lock "biting".)
        //   * the G conditional one-shot does NOT burn, because its own match gate is
        //     never even consulted under the lock.
        // Preserved verbatim from the legacy standard executor; the asymmetry is deliberate
        // and neither half is covered by a plain `cargo test` if it flips.
        let locked = self.digivolve_cost_reduction_suppressed(player);
        let digimon_sources = sources
            .iter()
            .copied()
            .filter(|&iid| self.digivolving_source_is_digimon(iid, source_treatments))
            .collect::<Vec<_>>();
        priced.burns_flat_one_shot = !digimon_sources.is_empty();
        if locked {
            return priced;
        }
        // ST10-04: reductions printed on a digivolve SOURCE's stack — "[Your Turn] when this
        // Digimon would digivolve into [predicate], reduce the digivolution cost by N". Σ over
        // every source: each one is digivolving, so each one's own printed line fires.
        let discount: i32 = sources
            .iter()
            .map(|&s| self.digivolve_cost_mod_discount(player, origin, s, source_treatments, into))
            .fold(0i32, |a, b| a.saturating_add(b));
        if discount > 0 {
            priced.cost = (priced.cost - discount).max(0);
        }
        // A8 ＜Delay＞ (ST12-15 From Master to Disciple): a one-shot, this-turn board discount, on
        // top of any per-source `digivolve_cost_mods`. Reset at turn end (`advance_phase`).
        let one_shot = self.game.next_digivolve_discount;
        if !digimon_sources.is_empty() && one_shot > 0 {
            priced.cost = (priced.cost - one_shot).max(0);
        }
        // G (BT1-109 Smashed Potatoes): a one-shot CONDITIONAL discount, applied only when
        // this digivolution matches the stored condition. The source's top card is read HERE rather
        // than passed in: every executor can name `target`, but only the standard §8-1 caller had
        // the `from` def already in hand, and requiring it is what kept the other ten out.
        // A matching `cond` with `delta == 0` still BURNS (the match is the trigger, the delta is
        // only the size) — the legacy consume site gated on `matches` alone.
        // ANY source matching is enough — the same shape the M3 surcharge uses for its own
        // two-source precondition (Q3379/Q3380/Q3381: one event, but either source can satisfy it).
        if let Some(cond) = self.game.next_digivolve_discount_cond.as_ref() {
            let matched = digimon_sources.iter().any(|&iid| {
                cond.matches_source(
                    &self.digivolving_source_colors(iid, source_treatments),
                    self.digivolving_source_level(iid, source_treatments),
                    into,
                )
            });
            if matched {
                if cond.delta > 0 {
                    priced.cost = (priced.cost - cond.delta).max(0);
                }
                priced.burns_cond_one_shot = true;
                priced.cond_returns_at_eot = cond.return_at_eot;
            }
        }
        priced
    }

    /// The Σ of the SOURCE top card's (`from`) `digivolve_cost_mods` that apply to digivolving into
    /// `into` right now (ST10-04), or 0 while the M5 reduction lock is live. The ONE home of that
    /// filter, shared by the pricing pass above and the attribution at the pay site — the
    /// attribution has to ask the same question the pricing asked, or it credits the wrong card.
    ///
    /// The M5 lock check here is redundant TODAY — `digivolve_price`, the only caller, already
    /// returned early on it. It stays as the fail-closed guard for the next caller: this function
    /// answers "how much do the cost-mod boxes take off", and a caller that asks without knowing
    /// about the lock must not get a number the lock denied. (The attribution is such a
    /// caller in spirit — it reaches `for_each_digivolve_cost_mod` directly and repeats the same
    /// check for the same reason.)
    fn digivolve_cost_mod_discount(
        &self,
        player: Pid,
        origin: DigivolveOrigin,
        target: Iid,
        source_treatments: &[DigivolveSourceTreatment],
        into: &CardDef,
    ) -> i32 {
        if self.digivolve_cost_reduction_suppressed(player) {
            return 0;
        }
        let mut total = 0;
        self.for_each_digivolve_cost_mod(
            player,
            origin,
            target,
            source_treatments,
            into,
            |_, delta| total += delta,
        );
        total
    }

    /// The ONE scan behind that discount: invokes `f(def, delta)` for each live `digivolve_cost_mods`
    /// entry on the digivolve SOURCE instance `target` that applies to digivolving into `into`.
    ///
    /// Walks the whole stack, not just the top card. `digivolve_cost_mods` carries an `active_at`
    /// precisely so a card can print the discount in its INHERITED box (§4-3-3), and reading only
    /// the top made every `ActiveAt::Inherited` entry unreachable — BT22-031's inherited [CS]
    /// discount was silently doing nothing until the field-coverage gate asked for proof.
    ///
    /// (§3-4-7-3): a BREEDING-area source contributes nothing. All 18 cards carrying the
    /// field print it in the effect box (`[Your Turn] … reduce the digivolution cost by N`), and
    /// none names the breeding area, so the gate needs no per-card exception. Nine rulings say so:
    /// Q3239 / Q3246 / Q3845 / Q3881 / Q4521 / Q4573 / Q4873 / Q5215 / Q5630.
    ///
    /// `Reader::digivolve_price` returns early for a breeding source. The attribution
    /// caller (`digivolve_pricing_sources`)
    /// reaches this scan directly, and without the gate it would credit a cost-mod card for a
    /// price it did not move. Same fix as the surcharge half of that helper. For reviewers:
    /// no COVERAGE gate reddens if this line is dropped (removing it only ADDS records for a
    /// card already covered from elsewhere — measured exactly that); what guards it is
    /// `the_attribution_credits_a_battle_source_and_never_a_breeding_one` below, which asserts
    /// on the attribution's answer itself under a plain `cargo test`.
    fn source_digivolve_grants(
        &self,
        host: Iid,
    ) -> Vec<(&'static CardDef, usize, &'static DigivolveGrant)> {
        let Some((owner, index)) = self.find_instance(host) else {
            return Vec::new();
        };
        let inst = &self.game.players[owner].battle[index];
        let mut out = Vec::new();
        crate::state::for_each_stack_effect_set(
            &inst.stack,
            self.registry,
            self.game.turn,
            owner,
            host,
            |set, location, _| {
                out.extend(
                    set.digivolve_grants()
                        .filter(|(_, grant)| grant.active_at == location)
                        .map(|(index, grant)| (set.definition, index, grant)),
                );
            },
        );
        out
    }

    fn for_each_digivolve_cost_mod(
        &self,
        player: Pid,
        origin: DigivolveOrigin,
        target: Iid,
        source_treatments: &[DigivolveSourceTreatment],
        into: &CardDef,
        mut f: impl FnMut(LiveCard<'_>, i32),
    ) {
        if crate::state::digivolve_source_in_breeding(self.game, target) {
            return;
        }
        let Some((p, zone, ix)) = self.find_field_instance(target) else {
            return;
        };
        let Some(pl) = self.game.players.get(p) else {
            return;
        };
        let inst = match zone {
            FieldZone::Battle => pl.battle.get(ix),
            FieldZone::Breeding => pl.breeding.get(ix),
        };
        let Some(inst) = inst else {
            return;
        };
        crate::state::for_each_stack_effect_set(
            &inst.stack,
            self.registry,
            self.game.turn,
            player,
            target,
            |def, at, _| {
                for m in def.digivolve_cost_mods() {
                    let subject_matches = match m.subject {
                        DigivolveCostSubject::Digimon => {
                            self.digivolving_source_is_digimon(target, source_treatments)
                        }
                        DigivolveCostSubject::Tamer => self
                            .board
                            .live_field_top(self.registry, target)
                            .is_some_and(|source| source.is_tamer()),
                    };
                    if subject_matches
                        && m.origin.is_none_or(|required| required == origin)
                        && m.active_at == at
                        && crate::state::turn_scope_active(self.game.turn, player, m.turn)
                        && (m.applies)(LiveCard::loose(into))
                    {
                        f(LiveCard::loose(def.definition()), m.delta);
                    }
                }
            },
        );
    }

    /// M5 (ST20-07): whether `digivolver`'s digivolution-cost REDUCTIONS are locked right now —
    /// a live [`RuleLock::OpponentDigivolveCostReduction`] source sits on `digivolver`'s
    /// OPPONENT's side ("YOUR OPPONENT can't reduce…" — the lock never binds its own
    /// controller, hence `holder != digivolver`). The top-card/turn gating lives in the one
    /// `rule_lock_active` scan, so the lock lapses automatically when the carrier leaves /
    /// becomes a digivolution card. Suppresses ONLY reductions (`digivolve_cost_mods` Σ + the
    /// ＜Delay＞ one-shot) — never a cost waiver or an alternative line's own cost (§1-3-9
    /// boundary, see [`RuleLock::OpponentDigivolveCostReduction`]).
    pub(super) fn digivolve_cost_reduction_suppressed(&self, digivolver: Pid) -> bool {
        self.rule_lock_active(|lock, holder| {
            holder != digivolver && matches!(lock, RuleLock::OpponentDigivolveCostReduction)
        })
    }

    pub(super) fn digivolve_cost_reduction_block(
        &self,
        digivolver: Pid,
    ) -> Option<BlockedProcessing> {
        self.blocking_rule_source(|lock, holder| {
            holder != digivolver && matches!(lock, RuleLock::OpponentDigivolveCostReduction)
        })
        .map(|source| BlockedProcessing {
            action: BlockedAction::DigivolveCostReduction,
            source: Some(source),
        })
    }

    /// M3 (BT8-059 Kokuwamon): whether "Players can't ignore digivolution requirements"
    /// is live right now — a [`RuleLock::IgnoreDigivolveRequirements`] source on EITHER side. The
    /// lock is SYMMETRIC (binds both players, Q1738), so the holder is irrelevant; the top-card/turn
    /// gating lives in the one `rule_lock_active` scan, so it lapses automatically when the carrier
    /// leaves the field / becomes a digivolution card. Consulted by EVERY ignore-requirements
    /// digivolve path (the `digivolve_grants` lines and the effect-box `conditional_digivolve_from`
    /// lines in `digivolve_costs`, and the `Op::DigivolveFrom{Trash,Hand}` executors) — never by a
    /// printed line, a `[Special Digivolution Condition]` line (both validate reqs anyway),
    /// DNA/burst/app-fusion (Q1739), or a cost waiver (Q1740).
    pub(super) fn ignore_digivolve_requirements_locked(&self) -> Option<&'static str> {
        // Uses `rule_lock_source`, not `rule_lock_active`: this is asked ONCE at the top of
        // `digivolve_line_costs`, before anyone knows whether there is a grant/conditional line to
        // suppress, so a bare "yes" here does not mean the lock changed anything. The caller records
        // at the point it actually drops a line.
        self.rule_lock_source(|lock, _holder| matches!(lock, RuleLock::IgnoreDigivolveRequirements))
    }

    /// A3 (BT13-007 King Drasil_7D6): whether `digivolver`'s OWN Digimon are barred from
    /// digivolving right now — a live [`RuleLock::OwnDigivolveWhileBreeding`] source sits on
    /// `digivolver`'s OWN side ("ALL of YOUR Digimon can't digivolve" — a self-permission lock, so
    /// `holder == digivolver`). The breeding-area/turn gating lives in the one `rule_lock_active`
    /// scan (which scans the BREEDING area for the `ActiveAt::Breeding` source), so the lock lapses
    /// automatically when King Drasil leaves the breeding area. Consulted by EVERY digivolution
    /// legality choke (`digivolve_costs` / `dna_cost` / `burst_cost` / `app_fusion_plan`) — Q2259
    /// (DNA + burst) / Q2260 (the treat-Tamer-as-Lv3 spirit line). NOT a printed digivolve-from-Tamer
    /// line (Q2261) — that exemption is handled at the `digivolve_costs` site (keep Tamer-source
    /// printed lines, drop Digimon-source + spirit lines).
    pub(super) fn digivolve_locked_by_breeding(&self, digivolver: Pid) -> bool {
        self.rule_lock_active(|lock, holder| {
            holder == digivolver && matches!(lock, RuleLock::OwnDigivolveWhileBreeding)
        })
    }

    pub(crate) fn can_dna_digivolve(
        &self,
        player: Pid,
        hand_idx: usize,
        sources: [Iid; 2],
    ) -> bool {
        self.dna_cost(player, hand_idx, sources).is_some()
    }

    pub(crate) fn can_burst_digivolve(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        tamer: Iid,
    ) -> bool {
        self.burst_cost(player, hand_idx, target, tamer).is_some()
    }

    pub(crate) fn can_app_fusion(
        &self,
        player: Pid,
        hand_idx: usize,
        target: Iid,
        link_from: Iid,
    ) -> bool {
        self.app_fusion_plan(player, hand_idx, target, link_from)
            .is_some()
    }

    pub(crate) fn can_digivolve(&self, player: Pid, hand_idx: usize, target: Iid) -> bool {
        !self
            .digivolve_costs(player, hand_idx, target, LineQuery::PLAIN)
            .is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::super::digivolve_line_ok;
    use super::{DigivolveLine, DigivolveOrigin, digivolve_requirement_label};
    use crate::*;

    #[test]
    fn destination_level_prohibition_binds_effect_candidates_and_fixed_execution() {
        use crate::cards::{card_ex3_035 as EX3_035, card_ex9_045 as EX9_045};
        let reg = Registry::new(vec![&EX3_035::CARD, &EX9_045::CARD]);
        for zone in [CardZone::Hand, CardZone::Trash] {
            for requirements in [RequirementMode::RESPECT, RequirementMode::IGNORE_ALL] {
                for restricted in [false, true] {
                    let mut g = Game::new();
                    g.phase = Phase::Main;
                    g.memory = 10;
                    g.players[0].battle.push(inst(1, &["EX3-035"]));
                    if zone == CardZone::Hand {
                        g.players[0].hand = vec!["EX9-045".into()];
                    } else {
                        g.players[0].trash = vec!["EX9-045".into()];
                    }
                    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
                    if restricted {
                        sim.apply_sequence(
                            vec![crate::OpData::Restrict {
                                iid: 1,
                                restriction: Restriction::DigivolveToLevel(7),
                                duration: crate::DurationData::Permanent,
                            }],
                            None,
                            0,
                            0,
                        )
                        .unwrap();
                    }
                    let candidates = sim
                        .read_query(|r| {
                            r.effect_digivolve_candidates(
                                0,
                                1,
                                zone,
                                &requirements,
                                LineScope::PrintedRequirements,
                                None,
                                false,
                                &|_| true,
                            )
                        })
                        .unwrap();
                    assert_eq!(candidates, if restricted { vec![] } else { vec![0] });
                    let op = if zone == CardZone::Hand {
                        crate::OpData::EffectDigivolveFromHand {
                            target: 1,
                            hand_index: 0,
                            controller: 0,
                            payment: Payment::WithoutPaying,
                            requirements: requirements.clone(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }
                    } else {
                        crate::OpData::EffectDigivolveFromTrash {
                            target: 1,
                            trash_index: 0,
                            controller: 0,
                            payment: Payment::WithoutPaying,
                            requirements: requirements.clone(),
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }
                    };
                    sim.apply_sequence(vec![op], None, 0, 0).unwrap();
                    assert_eq!(
                        sim.game.players[0].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(if restricted { "EX3-035" } else { "EX9-045" })
                    );
                    assert_eq!(sim.game.memory, 10);
                    assert_eq!(
                        sim.game.players[0].hand.len() + sim.game.players[0].trash.len(),
                        usize::from(restricted)
                    );
                }
            }
        }
    }

    static BURST43_GATE: PromptRef = PromptRef::new(
        "Pay the burst reduction?",
        "バーストの軽減コストを払う？",
        "支付爆裂減費成本？",
        "支付爆裂减费成本？",
    );
    const BURST43_BASE: CardDef = CardDef {
        number: "T-BURST43-BASE",
        name: "Burst base",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(
                    |ctx| matches!(&ctx.event, crate::LiveEvent::WouldDigivolve { iid, .. } if Some(iid.clone()) == ctx.self_iid.clone()),
                )),
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        }],
                        |ctx, _| {
                            Ok(if ctx.pick_yesno_prompt(&BURST43_GATE)? {
                                crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                    cost_sequence: vec![crate::OpData::TrashFromHand {
                                        player: ctx.controller,
                                        indices: vec![0],
                                    }],
                                    replace: crate::ReplaceData::ReduceDigivolveCost(1),
                                })
                            } else {
                                crate::OutcomeData::Nothing
                            })
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static BURST43_VANISH: CardDef = CardDef {
        number: "T-BURST43-VANISH",
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(
                    |ctx| matches!(&ctx.event, crate::LiveEvent::WouldDigivolve { iid, .. } if Some(iid.clone()) == ctx.self_iid.clone()),
                )),
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 2,
                        },
                        crate::OpData::Delete {
                            iid: ctx.self_iid.clone().unwrap(),
                        },
                    ]))
                },
            },
        )],
        ..BURST43_BASE
    };
    static BURST43_INTO: CardDef = CardDef {
        number: "T-BURST43-INTO",
        name: "Burst result",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        burst: Some(BurstReq {
            return_tamer: "Burst Tamer",
            from_name: "Burst base",
            cost: 2,
        }),
        ..CardDef::EMPTY
    };
    static BURST43_TAMER: CardDef = CardDef {
        number: "T-BURST43-TAMER",
        name: "Burst Tamer",
        card_type: CardType::Tamer,
        ..CardDef::EMPTY
    };
    fn burst43_game(base: &CardDef) -> Game {
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.turn_count = 1;
        game.memory = 4;
        game.next_iid = 3;
        game.players[0].battle = vec![
            Instance::new(1, vec![base.number.into()]),
            Instance::new(2, vec![BURST43_TAMER.number.into()]),
        ];
        game.players[0].hand = vec![BURST43_INTO.number.into(), RED3.number.into()];
        game.players[0].deck = vec![RED3.number.into(); 2];
        game.players[1].deck = vec![RED3.number.into(); 2];
        game
    }
    fn burst43_action() -> Action {
        Action::BurstDigivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
            tamer: 2,
        }
    }
    #[test]
    fn printed_line_reader_accepts_real_ex12_sources_in_breeding() {
        static INTO: CardDef = CardDef {
            number: "T-FIELD-LINE",
            name: "Into",
            card_type: CardType::Digimon,
            dp: CardNumber::new(12000),
            level: CardNumber::new(6),
            digivolve: &[DigivolveReq {
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let mut cards = crate::cards::all_cards();
        cards.push(&INTO);
        let reg = Registry::new(cards);
        for number in ["EX12-044", "EX12-055", "EX12-068", "EX12-071", "EX12-074"] {
            let mut game = Game::new();
            game.players[0]
                .breeding
                .push(Instance::new(1, vec![number.to_string()]));
            assert!(
                crate::sim::digivolve_line_accepts(
                    crate::state::Board::full(&game, 0),
                    &reg,
                    1,
                    INTO.number
                ),
                "{number}"
            );
            assert!(!crate::sim::digivolve_line_accepts(
                crate::state::Board::full(&game, 0),
                &reg,
                99,
                INTO.number
            ));
        }
    }

    #[test]
    fn burst_would_precedes_tamer_return_and_cost_is_paid_once_after_restore() {
        let registry = Registry::new(vec![&BURST43_BASE, &BURST43_INTO, &BURST43_TAMER, &RED3]);
        for pay in [false, true] {
            let game = burst43_game(&BURST43_BASE);
            assert!(
                crate::legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&burst43_action())
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(burst43_action()), StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
                BURST43_GATE.en
            );
            assert_eq!(engine.game().memory, 6);
            assert_eq!(engine.game().players[0].battle.len(), 2);
            assert_eq!(
                engine.game().players[0].battle[0].stack(),
                &[BURST43_BASE.number.to_string()]
            );
            assert_eq!(engine.game().players[0].hand, vec![RED3.number.to_string()]);
            assert_eq!(engine.game().players[0].deck.len(), 2);
            let serialized = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut engine = Engine::restore(serde_json::from_str(&serialized).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(pay)), StepResult::Idle);
            let game = engine.committed();
            assert_eq!(game.memory, if pay { 5 } else { 4 });
            assert_eq!(game.players[0].battle.len(), 1);
            assert_eq!(
                game.players[0].battle[0].stack(),
                &[
                    BURST43_BASE.number.to_string(),
                    BURST43_INTO.number.to_string()
                ]
            );
            assert_eq!(
                game.players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == BURST43_TAMER.number)
                    .count(),
                1
            );
            assert_eq!(
                game.players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == RED3.number)
                    .count(),
                if pay { 1 } else { 2 }
            );
            assert_eq!(
                game.players[0]
                    .trash
                    .iter()
                    .filter(|c| c.as_str() == RED3.number)
                    .count(),
                usize::from(pay)
            );
            assert_eq!(game.players[0].deck.len(), 1);
            assert_eq!(
                game.used_counts
                    .iter()
                    .find(|((_, card, index), _)| card == BURST43_BASE.number && *index == 0)
                    .map(|(_, count)| count),
                Some(&1)
            );
        }
    }
    // A legal Would choice may abort the declaration despite another choice completing it.
    // Exercise Engine's answer-prefix proof, not just the direct preparation executor.
    #[test]
    fn dna_and_burst_accept_source_loss_choice_without_confusing_it_with_payment_failure() {
        static BASE: CardDef = CardDef {
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: Some(EffectCondition::AtActivation(
                        |ctx| matches!(&ctx.event, crate::LiveEvent::WouldDigivolve { iid, .. } if Some(iid.clone()) == ctx.self_iid.clone()),
                    )),
                    run: |ctx| {
                        Ok(if ctx.pick_yesno_prompt(&BURST43_GATE)? {
                            crate::OutcomeData::Prevent(crate::PendingReplacementData {
                                cost_sequence: vec![crate::OpData::Delete {
                                    iid: ctx.self_iid.clone().unwrap(),
                                }],
                                replace: crate::ReplaceData::ReduceDigivolveCost(1),
                            })
                        } else {
                            crate::OutcomeData::Nothing
                        })
                    },
                },
            )],
            ..BURST43_BASE
        };
        static DNA: CardDef = CardDef {
            number: "T-PAY48-DNA-ABORT",
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(6),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(3),
                },
                cost: 2,
            }],
            name: "DNA abort control",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BASE, &DNA, &BURST43_INTO, &BURST43_TAMER, &RED3]);
        for dna in [false, true] {
            for abort in [false, true] {
                let mut game = burst43_game(&BASE);
                let into = if dna { DNA.number } else { BURST43_INTO.number };
                game.players[0].hand[0] = into.into();
                game.players[0]
                    .battle
                    .push(Instance::new(3, vec![RED3.number.into()]));
                game.next_iid = 4;
                let action = if dna {
                    Action::DnaDigivolve {
                        player: 0,
                        hand_idx: 0,
                        sources: [1, 3],
                    }
                } else {
                    burst43_action()
                };
                assert!(
                    crate::legal_actions(&game, &registry)
                        .expect("board query settles")
                        .contains(&action)
                );
                let mut engine = Engine::new(game, &registry);
                assert_eq!(engine.act(action), StepResult::AwaitDecision);
                assert!(matches!(
                    engine.decision().unwrap().kind,
                    DecisionKind::YesNo
                ));
                let serialized = serde_json::to_string(&engine.snapshot()).unwrap();
                let mut engine =
                    Engine::restore(serde_json::from_str(&serialized).unwrap(), &registry);
                assert_eq!(engine.answer_choice(Answer::Bool(abort)), StepResult::Idle);
                let game = engine.committed();
                assert_eq!(game.memory, if abort { 4 } else { 2 });
                assert_eq!(game.players[0].deck.len(), if abort { 2 } else { 1 });
                assert_eq!(
                    game.players[0]
                        .hand
                        .iter()
                        .filter(|c| c.as_str() == into)
                        .count(),
                    usize::from(abort)
                );
                assert_eq!(
                    game.players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == BASE.number),
                    abort
                );
                assert_eq!(
                    game.players[0]
                        .battle
                        .iter()
                        .filter(|i| i.stack_top().is_some_and(|c| c == into))
                        .count(),
                    usize::from(!abort)
                );
                if abort {
                    assert!(game.players[0].battle.iter().any(|i| i.iid == 2));
                    assert!(game.players[0].battle.iter().any(|i| i.iid == 3));
                }
            }
        }
    }

    #[test]
    fn burst_would_source_loss_keeps_tamer_and_returns_declared_card() {
        let registry = Registry::new(vec![&BURST43_VANISH, &BURST43_INTO, &BURST43_TAMER, &RED3]);
        let game = burst43_game(&BURST43_VANISH);
        assert!(
            crate::legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&burst43_action())
        );
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(burst43_action()), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(
            game.memory, 6,
            "keep actual Would, with no failed digivolution payment"
        );
        assert_eq!(game.players[0].battle.len(), 1);
        assert_eq!(game.players[0].battle[0].iid, 2);
        assert_eq!(
            game.players[0].hand,
            vec![BURST43_INTO.number.to_string(), RED3.number.to_string()]
        );
        assert_eq!(
            game.players[0].trash,
            vec![BURST43_VANISH.number.to_string()]
        );
        assert_eq!(game.players[0].deck.len(), 2);
        assert!(game.burst_pending.is_empty());
    }

    #[test]
    fn burst_would_return_is_procedural_and_surcharge_reads_the_source() {
        static PLAIN: CardDef = CardDef {
            effects: &[],
            ..BURST43_BASE
        };
        static TAX: CardDef = CardDef {
            number: "T-BURST43-TAX",
            card_type: CardType::Digimon,
            opponent_digivolve_surcharge: 1,
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-BURST43-OBSERVER",
            name: "Burst Tamer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldLeaveSelf,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        assert!(matches!(
                            ctx.event,
                            crate::LiveEvent::WouldLeave {
                                by_player: None,
                                battle: false,
                                kind: LeaveKind::ReturnedToHandOrDeck,
                                ..
                            }
                        ));
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GainMemory {
                                player: ctx.controller,
                                delta: 1,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&PLAIN, &BURST43_INTO, &TAMER, &TAX, &RED3]);
        for under in [false, true] {
            let mut game = burst43_game(&PLAIN);
            *game.players[0].battle[1].stack_mut() = vec![RED3.number.into(), TAMER.number.into()];
            if under {
                game.players[0].battle[0]
                    .stack_mut()
                    .insert(0, RED3.number.into());
            }
            game.players[1].battle.push(Instance::new(
                3,
                vec![TAX.number.into(), RED3.number.into()],
            ));
            game.next_iid = 4;
            assert!(
                crate::legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&burst43_action())
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(burst43_action()), StepResult::Idle);
            let game = engine.committed();
            assert_eq!(game.memory, if under { 3 } else { 2 });
            assert_eq!(game.players[0].battle.len(), 1);
            assert_eq!(
                game.players[0]
                    .hand
                    .iter()
                    .filter(|c| c.as_str() == TAMER.number)
                    .count(),
                1
            );
            assert_eq!(game.players[0].trash, vec![RED3.number.to_string()]);
            assert_eq!(
                game.burst_pending
                    .iter()
                    .map(|pending| pending.iid)
                    .collect::<Vec<_>>(),
                vec![1]
            );
            let view = crate::player_view(game, 0, &registry).unwrap();
            let reservation = view.players[0].battle[0]
                .lasting_effects
                .iter()
                .find(|row| matches!(row.kind, crate::InstanceEffectKind::Processing(_)))
                .unwrap();
            assert_eq!(
                reservation.origin.as_ref().unwrap().card,
                BURST43_INTO.number
            );
            assert_eq!(reservation.origin.as_ref().unwrap().actor, Some(1));
        }
    }

    #[test]
    fn burst_would_prevented_return_does_not_pay_or_stack() {
        static PLAIN: CardDef = CardDef {
            effects: &[],
            ..BURST43_BASE
        };
        static TAMER: CardDef = CardDef {
            number: "T-BURST43-PREVENT",
            name: "Burst Tamer",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldLeave,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        assert!(matches!(
                            ctx.event,
                            crate::LiveEvent::WouldLeave {
                                by_player: None,
                                ..
                            }
                        ));
                        Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                            cost_sequence: vec![],
                            replace: crate::ReplaceData::PreventLeave,
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&PLAIN, &BURST43_INTO, &TAMER, &RED3]);
        let mut game = burst43_game(&PLAIN);
        *game.players[0].battle[1].stack_mut() = vec![TAMER.number.into()];
        assert!(
            crate::legal_actions(&game, &registry)
                .expect("board query settles")
                .contains(&burst43_action())
        );
        let mut engine = Engine::new(game, &registry);
        assert_eq!(engine.act(burst43_action()), StepResult::Idle);
        let game = engine.committed();
        assert_eq!(game.memory, 4);
        assert_eq!(game.players[0].battle.len(), 2);
        assert_eq!(
            game.players[0].hand,
            vec![BURST43_INTO.number.to_string(), RED3.number.to_string()]
        );
        assert_eq!(game.players[0].deck.len(), 2);
        assert!(game.burst_pending.is_empty());
    }

    static PAYMENT44_TAIL: PromptRef = PromptRef::new(
        "Continue the parent effect?",
        "元の効果を続ける？",
        "繼續原效果？",
        "继续原效果？",
    );
    const PAYMENT44_PARENT: CardDef = CardDef {
        number: "T-PAY44-HAND",
        name: "Payment parent",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::EffectDigivolveFromHand {
                            target: ctx.game.test_reference(1),
                            hand_index: 0,
                            payment: Payment::Specified(13),
                            controller: 0,
                            requirements: RequirementMode::IGNORE_ALL,
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }],
                        |ctx, done| {
                            assert!(done.took_effect(0));
                            let _answer = ctx.pick_yesno_prompt(&PAYMENT44_TAIL)?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static PAYMENT44_TRASH_PARENT: CardDef = CardDef {
        number: "T-PAY44-TRASH",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::EffectDigivolveFromTrash {
                            target: ctx.game.test_reference(1),
                            trash_index: 0,
                            payment: Payment::Specified(13),
                            controller: 0,
                            requirements: RequirementMode::IGNORE_ALL,
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }],
                        |ctx, done| {
                            assert!(done.took_effect(0));
                            let _answer = ctx.pick_yesno_prompt(&PAYMENT44_TAIL)?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            },
        )],
        ..PAYMENT44_PARENT
    };
    #[test]
    fn payment44_fixed_origin_cost_is_required_but_parent_tail_is_optional() {
        for from_trash in [false, true] {
            let parent = if from_trash {
                &PAYMENT44_TRASH_PARENT
            } else {
                &PAYMENT44_PARENT
            };
            let registry = Registry::new(vec![&BURST43_BASE, &BURST43_INTO, parent, &RED3]);
            let mut game = burst43_game(&BURST43_BASE);
            game.memory = 0;
            *game.players[0].battle[1].stack_mut() = vec![parent.number.into()];
            if from_trash {
                game.players[0].trash = vec![game.players[0].hand.remove(0)];
            }
            let action = Action::ActivateMain { iid: 2 };
            assert!(
                crate::legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
                PAYMENT44_TAIL.en
            );
            assert_eq!(engine.game().memory, -10);
            assert_eq!(
                engine.game().players[0].battle[0].stack_top().unwrap(),
                BURST43_INTO.number
            );
            assert_eq!(
                engine.game().players[0].trash,
                vec![RED3.number.to_string()]
            );
            assert_eq!(engine.game().players[0].deck.len(), 1);
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(engine.committed().memory, -10);
        }
    }

    #[test]
    fn payment48_printed_origins_require_cost_only_until_payment_finishes() {
        static INTO: CardDef = CardDef {
            number: "T-PAY48-INTO",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(6),
                cost: 13,
                ..DigivolveReq::EMPTY
            }],
            ..CardDef::EMPTY
        };
        static PARENT: CardDef = CardDef {
            number: "T-PAY48-PARENT",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let op = if ctx.game.trash(ctx.controller).is_empty() {
                            crate::OpData::BlastDigivolve {
                                target: ctx.game.test_reference(1),
                                hand_index: 0,
                                payment: Payment::FULL,
                            }
                        } else {
                            crate::OpData::EffectDigivolveFromTrash {
                                controller: ctx.controller,
                                target: ctx.game.test_reference(1),
                                trash_index: 0,
                                payment: Payment::PrintedCost { discount: 0 },
                                requirements: RequirementMode::RESPECT,
                                lines: LineScope::PrintedRequirements,
                                line_cost_cap: None,
                            }
                        };
                        Ok(crate::OutcomeData::then_sequence(vec![op], |ctx, done| {
                            assert!(done.took_effect(0));
                            let _ = ctx.pick_yesno_prompt(&PAYMENT44_TAIL)?;
                            Ok(crate::OutcomeData::Nothing)
                        }))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&BURST43_BASE, &INTO, &PARENT, &RED3]);
        for from_trash in [false, true] {
            let mut game = burst43_game(&BURST43_BASE);
            game.memory = 0;
            *game.players[0].battle[1].stack_mut() = vec![PARENT.number.into()];
            game.players[0].hand[0] = INTO.number.into();
            if from_trash {
                game.players[0].trash = vec![game.players[0].hand.remove(0)];
            }
            let action = Action::ActivateMain { iid: 2 };
            assert!(
                crate::legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(action), StepResult::AwaitDecision);
            assert_eq!(
                engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
                PAYMENT44_TAIL.en
            );
            assert_eq!(engine.game().memory, -10);
            assert_eq!(
                engine.game().players[0].battle[0].stack_top().unwrap(),
                INTO.number
            );
            assert_eq!(
                engine.game().players[0].trash,
                vec![RED3.number.to_string()]
            );
            assert_eq!(engine.game().players[0].deck.len(), 1);
            let saved = serde_json::to_string(&engine.snapshot()).unwrap();
            let mut engine = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
            assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(engine.committed().memory, -10);
        }
    }

    #[test]
    fn payment48_fresh_printed_condition_preserves_or_but_does_not_switch_groups() {
        static SOURCE: CardDef = CardDef {
            number: "T-PAY48-SOURCE",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            traits: &[crate::TypeTrait::TEST_TEST],
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::OverrideCardInfo {
                                targets: vec![ctx.game.test_reference(1)],
                                name: None,
                                colors: vec![Color::Blue],
                                base_dp: None,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        const OR: CardDef = CardDef {
            number: "T-PAY48-OR",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(3),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(3),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        static DISTINCT: CardDef = CardDef {
            number: "T-PAY48-DISTINCT",
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(3),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(3),
                    cost: 3,
                    traits: &["Test"],
                    ..DigivolveReq::EMPTY
                },
            ],
            ..OR
        };
        let registry = Registry::new(vec![&SOURCE, &OR, &DISTINCT, &FILLER]);
        for from_trash in [false, true] {
            for same_group in [false, true] {
                let into = if same_group { &OR } else { &DISTINCT };
                let mut game = base_game();
                game.players[0].battle = vec![Instance::new(1, vec![SOURCE.number.into()])];
                game.players[0].deck = vec![FILLER.number.into(); 2];
                game.next_digivolve_discount = 1;
                let op = if from_trash {
                    game.players[0].trash = vec![into.number.into()];
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: 1,
                        trash_index: 0,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else {
                    game.players[0].hand = vec![into.number.into()];
                    crate::OpData::BlastDigivolve {
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                    }
                };
                let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
                let done = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
                assert_eq!(done.took_effect(0), same_group);
                drop(sim);
                assert_eq!(game.memory, if same_group { 8 } else { 10 });
                assert_eq!(game.next_digivolve_discount, i32::from(!same_group));
                assert_eq!(game.players[0].deck.len(), if same_group { 1 } else { 2 });
                assert_eq!(
                    game.players[0].battle[0].stack().len(),
                    if same_group { 2 } else { 1 }
                );
                if !same_group {
                    let origin = if from_trash {
                        &game.players[0].trash
                    } else {
                        &game.players[0].hand
                    };
                    assert_eq!(origin, &vec![into.number.to_string()]);
                    assert_eq!(
                        crate::effective_colors(&game, &registry, 1),
                        vec![Color::Blue]
                    );
                }
            }
        }
    }

    #[test]
    fn payment48_hand_dynamic_price_does_not_apply_to_trash() {
        static INTO: CardDef = CardDef {
            number: "T-PAY48-DYNAMIC",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                ..DigivolveReq::EMPTY
            }],
            dynamic_digivolve_cost: Some(|_| 7),
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&INTO, &RED3, &FILLER]);
        for from_trash in [false, true] {
            let mut game = base_game();
            game.players[0].battle = vec![Instance::new(1, vec![RED3.number.into()])];
            game.players[0].deck = vec![FILLER.number.into(); 2];
            let op = if from_trash {
                game.players[0].trash = vec![INTO.number.into()];
                crate::OpData::EffectDigivolveFromTrash {
                    controller: 0,
                    target: 1,
                    trash_index: 0,
                    payment: Payment::PrintedCost { discount: 0 },
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }
            } else {
                game.players[0].hand = vec![INTO.number.into()];
                crate::OpData::BlastDigivolve {
                    target: 1,
                    hand_index: 0,
                    payment: Payment::FULL,
                }
            };
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            assert!(
                sim.apply_sequence(vec![op], None, 0, 0)
                    .unwrap()
                    .took_effect(0)
            );
            assert_eq!(sim.game.memory, if from_trash { 7 } else { 3 });
        }
    }

    // Run with DTCG_TRACE to verify FLD records between CASE markers. Initial Blast
    // refuses before reading Hand, so it deliberately receives no coverage credit.
    #[test]
    fn payment48_lock_trace_rejects_unmatched_and_missing_incoming() {
        static DENY: CardDef = CardDef {
            number: "T-PAY48-DENY-INTO",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            digivolve_into: Some(DigivolveIntoRestriction {
                turn: TurnScope::Always,
                accept: |_| false,
            }),
            ..CardDef::EMPTY
        };
        static ACCEPT: CardDef = CardDef {
            number: "T-PAY48-ACCEPT-INTO",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            digivolve_into: Some(DigivolveIntoRestriction {
                turn: TurnScope::Always,
                accept: |_| true,
            }),
            ..CardDef::EMPTY
        };
        let lock = crate::cards::card("BT13-007").unwrap();
        let registry = Registry::new(vec![lock, &RED3, &BLUE3, &UP4, &DENY, &ACCEPT]);
        for from_trash in [false, true] {
            for case in 0..5 {
                let mut game = base_game();
                game.players[0].breeding = vec![Instance::new(2, vec![lock.number.into()])];
                game.players[0].battle = vec![Instance::new(
                    1,
                    vec![
                        match case {
                            1 => BLUE3.number,
                            3 => DENY.number,
                            4 => ACCEPT.number,
                            _ => RED3.number,
                        }
                        .into(),
                    ],
                )];
                if case != 0 {
                    if from_trash {
                        game.players[0].trash.push(UP4.number.into());
                    } else {
                        game.players[0].hand.push(UP4.number.into());
                    }
                }
                crate::trace::record("CASE", None, &(from_trash, case));
                let op = if from_trash {
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: 1,
                        trash_index: 0,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else {
                    crate::OpData::BlastDigivolve {
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                    }
                };
                let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
                assert!(
                    !sim.apply_sequence(vec![op], None, 0, 0)
                        .unwrap()
                        .took_effect(0)
                );
                assert_eq!(sim.game.memory, 10);
                assert_eq!(sim.game.players[0].battle[0].stack().len(), 1);
                crate::trace::record("ENDCASE", None, &(from_trash, case));
            }
        }
    }

    #[test]
    fn payment48_breeding_lock_preserves_only_the_printed_tamer_source_exception() {
        static LOCK: CardDef = CardDef {
            number: "T-PAY48-BREEDING",
            card_type: CardType::DigiEgg,
            rules: &[RuleEffect {
                active_at: ActiveAt::BreedingTop,
                turn: TurnScope::YourTurn,
                lock: RuleLock::OwnDigivolveWhileBreeding,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-PAY48-TAMER-LINE",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            digivolve: &[
                DigivolveReq {
                    name_exact: Some("Storetamer"),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(3),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&LOCK, &INTO, &RED3, &WDTAM, &FILLER]);
        for from_trash in [false, true] {
            for tamer in [false, true] {
                let mut game = base_game();
                game.players[0].breeding = vec![Instance::new(2, vec![LOCK.number.into()])];
                game.players[0].battle = vec![Instance::new(
                    1,
                    vec![if tamer { WDTAM.number } else { RED3.number }.into()],
                )];
                game.players[0].deck = vec![FILLER.number.into(); 2];
                let op = if from_trash {
                    game.players[0].trash = vec![INTO.number.into()];
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: 1,
                        trash_index: 0,
                        payment: Payment::PrintedCost { discount: 0 },
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else {
                    game.players[0].hand = vec![INTO.number.into()];
                    crate::OpData::BlastDigivolve {
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                    }
                };
                let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
                assert_eq!(
                    sim.apply_sequence(vec![op], None, 0, 0)
                        .unwrap()
                        .took_effect(0),
                    tamer
                );
                assert_eq!(sim.game.memory, if tamer { 8 } else { 10 });
                assert_eq!(
                    sim.game.players[0].battle[0].stack().len(),
                    if tamer { 2 } else { 1 }
                );
            }
        }
    }

    #[test]
    fn payment44_fixed_origin_failure_does_not_clamp_or_consume_the_card() {
        static PLAIN: CardDef = CardDef {
            effects: &[],
            ..BURST43_BASE
        };
        let registry = Registry::new(vec![&PLAIN, &BURST43_INTO, &RED3]);
        for from_trash in [false, true] {
            let mut game = burst43_game(&PLAIN);
            game.memory = 0;
            game.next_digivolve_discount = 1;
            game.players[0].battle.truncate(1);
            let op = if from_trash {
                game.players[0].trash = vec![game.players[0].hand.remove(0)];
                crate::OpData::EffectDigivolveFromTrash {
                    target: 1,
                    trash_index: 0,
                    payment: Payment::Specified(13),
                    controller: 0,
                    requirements: RequirementMode::IGNORE_ALL,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }
            } else {
                crate::OpData::EffectDigivolveFromHand {
                    target: 1,
                    hand_index: 0,
                    payment: Payment::Specified(13),
                    controller: 0,
                    requirements: RequirementMode::IGNORE_ALL,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }
            };
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            let applied = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
            assert!(!applied.took_effect(0));
            assert_eq!(sim.game.memory, 0);
            assert_eq!(
                sim.game.next_digivolve_discount, 1,
                "failed payment keeps its one-shot"
            );
            assert_eq!(
                sim.game.players[0].battle[0].stack(),
                &[PLAIN.number.to_string()]
            );
            let origin = if from_trash {
                &sim.game.players[0].trash
            } else {
                &sim.game.players[0].hand
            };
            assert_eq!(
                origin
                    .iter()
                    .filter(|c| c.as_str() == BURST43_INTO.number)
                    .count(),
                1
            );
            assert_eq!(sim.game.players[0].deck.len(), 2);
        }
    }
    static PAYMENT44_DNA: CardDef = CardDef {
        number: "T-PAY44-DNA",
        name: "DNA payment",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        dna: &[DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(6),
            },
            right: DnaSourceSpec {
                color: Some(Color::Red),
                level: Some(3),
            },
            cost: 13,
        }],
        ..CardDef::EMPTY
    };
    static PAYMENT44_DNA_PARENT: CardDef = CardDef {
        number: "T-PAY44-DNA-PARENT",
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::then_sequence(
                        vec![crate::OpData::DnaDigivolveFromTrash {
                            trash_idx: 0,
                            sources: [ctx.game.test_reference(1), ctx.game.test_reference(3)],
                        }],
                        |ctx, done| {
                            assert!(done.took_effect(0));
                            let _answer = ctx.pick_yesno_prompt(&PAYMENT44_TAIL)?;
                            Ok(crate::OutcomeData::Nothing)
                        },
                    ))
                },
            },
        )],
        ..PAYMENT44_PARENT
    };
    #[test]
    fn payment44_dna_hand_and_trash_enforce_only_their_pending_payment() {
        let registry = Registry::new(vec![
            &BURST43_BASE,
            &PAYMENT44_DNA,
            &PAYMENT44_DNA_PARENT,
            &RED3,
        ]);
        for from_trash in [false, true] {
            let mut game = burst43_game(&BURST43_BASE);
            game.memory = 0;
            game.next_iid = 4;
            *game.players[0].battle[1].stack_mut() = vec![PAYMENT44_DNA_PARENT.number.into()];
            game.players[0]
                .battle
                .push(Instance::new(3, vec![RED3.number.into()]));
            game.players[0].hand[0] = PAYMENT44_DNA.number.into();
            let action = if from_trash {
                game.players[0].trash = vec![game.players[0].hand.remove(0)];
                Action::ActivateMain { iid: 2 }
            } else {
                Action::DnaDigivolve {
                    player: 0,
                    hand_idx: 0,
                    sources: [1, 3],
                }
            };
            assert!(
                crate::legal_actions(&game, &registry)
                    .expect("board query settles")
                    .contains(&action)
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(action),
                if from_trash {
                    StepResult::AwaitDecision
                } else {
                    StepResult::Idle
                }
            );
            if from_trash {
                assert_eq!(
                    engine.decision().unwrap().prompt.label.as_ref().unwrap().en,
                    PAYMENT44_TAIL.en
                );
                assert_eq!(engine.answer_choice(Answer::Bool(false)), StepResult::Idle);
            }
            let game = engine.committed();
            assert_eq!(game.memory, -10);
            assert_eq!(game.players[0].battle.len(), 2);
            let merged = game.players[0]
                .battle
                .iter()
                .find(|i| i.stack_top().is_some_and(|c| c == PAYMENT44_DNA.number))
                .unwrap();
            assert_eq!(
                merged.stack(),
                &[
                    RED3.number.to_string(),
                    BURST43_BASE.number.to_string(),
                    PAYMENT44_DNA.number.to_string()
                ]
            );
            assert_eq!(game.players[0].trash, vec![RED3.number.to_string()]);
            assert_eq!(game.players[0].deck.len(), 1);
        }
    }

    // A Lv.3 red base with the [Test] trait — satisfies BOTH of TWOLINE's requirement lines.
    static RED3: CardDef = CardDef {
        number: "T-RED3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TEST_TEST],
        ..CardDef::EMPTY
    };
    // M1: two requirement lines (colour line + trait line) at the SAME cost — the ST20 shape.
    static TWOLINE: CardDef = CardDef {
        number: "T-TWOLINE",
        name: "TwoLinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 2,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
            DigivolveReq {
                colors: &[],
                level: Some(3),
                cost: 2,
                traits: &["Test"],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
        ],
        ..CardDef::EMPTY
    };
    // M1: three lines at TWO distinct costs (3 / 1 / 3) — must prompt over exactly {1, 3}.
    static MIXLINE: CardDef = CardDef {
        number: "T-MIXLINE",
        name: "MixLinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
            DigivolveReq {
                colors: &[],
                level: Some(3),
                cost: 1,
                traits: &["Test"],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
            DigivolveReq {
                colors: &[],
                level: Some(3),
                cost: 3,
                traits: &["Test"],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
        ],
        ..CardDef::EMPTY
    };
    // M5: a Lv.4 with one printed line (cost 3) — digivolved INTO under a cost mod / lock.
    static UP4: CardDef = CardDef {
        number: "T-UP4",
        name: "Up4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // M5: a Lv.4 with a printed cost-3 line AND a free (cost-0) trait line — the cheap
    // alternative LINE must survive a reduction lock (§1-3-9 boundary: not a reduction).
    static FREELINE: CardDef = CardDef {
        number: "T-FREELINE",
        name: "FreeLinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[
            DigivolveReq {
                colors: &[Color::Red],
                level: Some(3),
                cost: 3,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
            DigivolveReq {
                colors: &[],
                level: Some(3),
                cost: 0,
                traits: &["Test"],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            },
        ],
        ..CardDef::EMPTY
    };
    // M5: a red Lv.3 base that discounts every digivolution out of it by 2 ([Your Turn]).
    static DISC3: CardDef = CardDef {
        number: "T-DISC3",
        name: "Discount3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        digivolve_cost_mods: &[DigivolveCostMod {
            subject: DigivolveCostSubject::Digimon,
            origin: None,
            active_at: ActiveAt::Top,
            turn: TurnScope::YourTurn,
            delta: 2,
            applies: |_| true,
        }],
        ..CardDef::EMPTY
    };
    // M5 (ST20-07 shape): "[Opponent's Turn] your opponent can't reduce digivolution costs".
    static LOCK: CardDef = CardDef {
        number: "T-LOCK",
        name: "Lockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::OpponentTurn,
            lock: RuleLock::OpponentDigivolveCostReduction,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };
    // M5: a lock gated to the LOCKING controller's own turn — dormant while the opponent acts.
    static LOCK_OWN_TURN: CardDef = CardDef {
        number: "T-LOCKOWN",
        name: "OwnTurnLockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        rules: &[RuleEffect {
            active_at: ActiveAt::Top,
            turn: TurnScope::YourTurn,
            lock: RuleLock::OpponentDigivolveCostReduction,
            condition: RuleEffect::UNCONDITIONAL,
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: Iid, cards: &[&str]) -> Instance {
        Instance {
            iid,
            stack: cards
                .iter()
                .map(|c| StackCard::up((c.to_string()).into()))
                .collect(),
            links: Vec::new(),
            suspended: false,
            installed: Vec::new(),
            buffs: Vec::new(),
            played_this_turn: false,
            entered_turn: 0,
            entered_by_effect: false,
            digivolved_by_effect: false,
        }
    }

    fn registry() -> Registry {
        Registry::new(vec![
            &RED3,
            &TWOLINE,
            &MIXLINE,
            &UP4,
            &FREELINE,
            &DISC3,
            &LOCK,
            &LOCK_OWN_TURN,
            &FILLER,
        ])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g
    }

    // Equal prices do not merge a colour requirement with a different trait requirement.
    #[test]
    fn same_price_different_requirements_still_offer_a_choice() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].hand = vec!["T-TWOLINE".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
        );
        let DecisionKind::ChooseMode { labels, .. } = &e.decision().unwrap().kind else {
            panic!("requirements");
        };
        assert_eq!(labels.len(), 2);
        assert_ne!(labels[0], labels[1]);
        assert!(labels[0].en.contains("🔴") && labels[1].en.contains("[Test]"));
        assert_ne!(labels[0].en, labels[0].zh_hant);
        assert_eq!(e.answer_choice(Answer::Number(1)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 8); // paid the one distinct cost (2)
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-TWOLINE")
        );
    }

    #[test]
    fn requirement_labels_preserve_text_family_and_name_only_matchers() {
        // Synthetic carriers use known text-family numbers, but deliberately unrelated names.
        // This tests the existing matcher/display contract, not a real-card game history.
        static REQUIREMENTS: [DigivolveReq; 6] = [
            DigivolveReq {
                level: Some(4),
                in_text: Some(TextToken::Pulsemon),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                level: Some(4),
                in_text: Some(TextToken::Gammamon),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                level: Some(4),
                in_text: Some(TextToken::ThreeMusketeers),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                level: Some(4),
                in_text: Some(TextToken::Maquinamon),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                level: Some(4),
                name: Some("グレイモン"),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
            DigivolveReq {
                level: Some(4),
                name_exact: Some("グレイモン"),
                cost: 3,
                ..DigivolveReq::EMPTY
            },
        ];
        let reg = Registry::new(vec![]);
        let into = CardDef {
            digivolve: &REQUIREMENTS,
            ..CardDef::EMPTY
        };
        for (index, number) in ["BT16-034", "BT10-011", "BT6-060", "EX11-029"]
            .into_iter()
            .enumerate()
        {
            let from = CardDef {
                number,
                name: "Unrelated",
                level: CardNumber::new(4),
                ..CardDef::EMPTY
            };
            let req = &REQUIREMENTS[index];
            // The point of the text slot: the name says nothing, the print still qualifies.
            assert!(!from.matches_name(&crate::NameRef::test_contains(
                req.in_text.expect("text requirement").as_str()
            )));
            assert!(digivolve_line_ok(req, &crate::LiveCard::loose(&from)));
            let label = digivolve_requirement_label(
                &into,
                DigivolveLine::printed(index, 3),
                &reg,
                Payment::FULL,
                false,
            );
            for (text, expected) in [
                (label.en.as_ref(), "] in text"),
                (label.ja.as_ref(), "」の記述がある"),
                (label.zh_hant.as_ref(), "有記載「"),
                (label.zh_hans.as_ref(), "记述有“"),
            ] {
                assert!(text.contains(expected), "{text}");
            }
        }
        let named = CardDef {
            name: "メタルグレイモン",
            level: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        assert!(digivolve_line_ok(
            &REQUIREMENTS[4],
            &crate::LiveCard::loose(&named)
        ));
        assert!(!digivolve_line_ok(
            &REQUIREMENTS[5],
            &crate::LiveCard::loose(&named)
        ));
        let contains = digivolve_requirement_label(
            &into,
            DigivolveLine::printed(4, 3),
            &reg,
            Payment::FULL,
            false,
        );
        let exact = digivolve_requirement_label(
            &into,
            DigivolveLine::printed(5, 3),
            &reg,
            Payment::FULL,
            false,
        );
        for (contains, exact, kind, exact_kind) in [
            (
                contains.en.as_ref(),
                exact.en.as_ref(),
                "[Greymon] in name",
                "· [Greymon] →",
            ),
            (
                contains.ja.as_ref(),
                exact.ja.as_ref(),
                "名称に「グレイモン」を含む",
                "· 「グレイモン」 →",
            ),
            (
                contains.zh_hant.as_ref(),
                exact.zh_hant.as_ref(),
                "名稱包含「暴龍獸」",
                "· 「暴龍獸」 →",
            ),
            (
                contains.zh_hans.as_ref(),
                exact.zh_hans.as_ref(),
                "名称中包含“暴龙兽”",
                "· “暴龙兽” →",
            ),
        ] {
            assert!(contains.contains(kind), "{contains}");
            assert!(exact.contains(exact_kind), "{exact}");
        }
    }

    /// BT15-026's `[Special Digivolution Condition]` names 「ガルルモン」, which is the string the
    /// §2-3-1-3 comparison holds. Each language's label has to read the name THAT language's cards
    /// are printed with, not the comparison string.
    #[test]
    fn a_requirement_label_names_the_card_in_the_players_own_language() {
        let into = crate::cards::card("BT15-026").expect("BT15-026 is in the registry");
        let line = into
            .digivolve
            .iter()
            .position(|req| req.name == Some("ガルルモン"))
            .expect("the printed w/[Garurumon] in name line");
        let reg = Registry::new(vec![]);
        let label = digivolve_requirement_label(
            into,
            DigivolveLine::printed(line, 3),
            &reg,
            Payment::FULL,
            false,
        );
        assert_eq!(
            [
                label.en.as_ref(),
                label.ja.as_ref(),
                label.zh_hant.as_ref(),
                label.zh_hans.as_ref()
            ],
            [
                "Requirement: Lv.4 · [Garurumon] in name → Cost 3",
                "進化条件: Lv.4 · 名称に「ガルルモン」を含む → コスト3",
                "進化條件: Lv.4 · 名稱包含「加魯魯獸」 → 消耗值3",
                "进化条件: Lv.4 · 名称中包含“加鲁鲁兽” → 费用3",
            ]
        );
    }

    /// A granted or alternate line names its author — and the card an alternate line is from —
    /// in that language's own quotes, the way every other label quotes a name: 「X」 in ja and
    /// zh-Hant, “X” in zh-Hans, [X] in English.
    #[test]
    fn an_authored_line_quotes_its_author_the_way_the_language_does() {
        static SOURCE: CardDef = CardDef {
            number: "T-QUOTE-SRC",
            name: "ガルルモン",
            digivolve_grants: &[DigivolveGrant {
                active_at: ActiveAt::Top,
                turn: TurnScope::YourTurn,
                into_name: "",
                into_pred: Some(|_| true),
                cost: 3,
                condition: |_| true,
            }],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-QUOTE-INTO",
            name: "グレイモン",
            conditional_digivolve_from: &[ConditionalDigivolveFrom {
                from_name: Some("アグモン"),
                ..ConditionalDigivolveFrom::CONDITION
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&SOURCE, &INTO]);
        let line = |requirement| DigivolveLine {
            cost: 3,
            base: 3,
            requirement,
            granted_by: None,
        };
        let granted = digivolve_requirement_label(
            &INTO,
            line(super::DigivolveRequirement::Granted {
                source: SOURCE.number,
                index: 0,
            }),
            &reg,
            Payment::FULL,
            false,
        );
        assert_eq!(
            granted.ja.as_ref(),
            "効果による条件: 「ガルルモン」（T-QUOTE-SRC） — カードのテキストを参照 → コスト3"
        );
        assert_eq!(
            granted.zh_hant.as_ref(),
            "效果授予條件: 「加魯魯獸」（T-QUOTE-SRC）：參閱卡文 → 消耗值3"
        );
        assert_eq!(
            granted.zh_hans.as_ref(),
            "效果授予条件: “加鲁鲁兽”（T-QUOTE-SRC）：参阅卡文 → 费用3"
        );
        assert_eq!(
            granted.en.as_ref(),
            "Granted condition: [Garurumon] (T-QUOTE-SRC) — See card text → Cost 3"
        );
        let alternate = digivolve_requirement_label(
            &INTO,
            line(super::DigivolveRequirement::Conditional(0)),
            &reg,
            Payment::FULL,
            false,
        );
        assert_eq!(
            alternate.ja.as_ref(),
            "別の進化条件: 「アグモン」 · 「グレイモン」（T-QUOTE-INTO） — カードのテキストを参照 → コスト3"
        );
        assert_eq!(
            alternate.zh_hans.as_ref(),
            "替代进化条件: “亚古兽” · “暴龙兽”（T-QUOTE-INTO）：参阅卡文 → 费用3"
        );
        assert_eq!(
            alternate.en.as_ref(),
            "Alternate condition: [Agumon] · [Greymon] (T-QUOTE-INTO) — See card text → Cost 3"
        );
    }

    /// A key no table carries prints as itself, inside each language's own sentence. The guards
    /// keep every shipped card off this path, so what lands here is a synthetic card — and it
    /// must still read as the printed Japanese, never as a blank or a panic.
    #[test]
    fn a_name_the_display_tables_do_not_carry_is_printed_as_the_comparison_string() {
        static REQUIREMENTS: [DigivolveReq; 1] = [DigivolveReq {
            level: Some(4),
            name: Some("ノーサッチモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        }];
        static INTO: CardDef = CardDef {
            number: "T-NOSUCH",
            digivolve: &REQUIREMENTS,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![]);
        let label = digivolve_requirement_label(
            &INTO,
            DigivolveLine::printed(0, 3),
            &reg,
            Payment::FULL,
            false,
        );
        for text in [
            label.en.as_ref(),
            label.ja.as_ref(),
            label.zh_hant.as_ref(),
            label.zh_hans.as_ref(),
        ] {
            assert!(text.contains("ノーサッチモン"), "{text}");
        }
        assert_eq!(
            label.en.as_ref(),
            "Requirement: Lv.4 · [ノーサッチモン] in name → Cost 3"
        );
        assert_eq!(
            label.ja.as_ref(),
            "進化条件: Lv.4 · 名称に「ノーサッチモン」を含む → コスト3"
        );
    }

    #[test]
    fn authored_labels_use_the_requirement_owner_and_do_not_execute_predicates() {
        static SOURCE: CardDef = CardDef {
            number: "T-LABEL-SOURCE",
            digivolve_grants: &[
                DigivolveGrant {
                    active_at: ActiveAt::Top,
                    turn: TurnScope::YourTurn,
                    into_name: "",
                    into_pred: Some(|_| panic!("display must not inspect a predicate")),
                    cost: 3,
                    condition: |_| panic!("display must not inspect the board"),
                },
                DigivolveGrant {
                    active_at: ActiveAt::Top,
                    turn: TurnScope::YourTurn,
                    into_name: "",
                    into_pred: Some(|_| panic!("display must not inspect a predicate")),
                    cost: 3,
                    condition: |_| panic!("display must not inspect the board"),
                },
            ],
            digivolve_labels: &[
                (
                    DigivolveLabel::Granted(0),
                    PromptText::new(
                        "Opponent has Lv.6",
                        "相手にLv.6がいる",
                        "對方有Lv.6",
                        "对方有Lv.6",
                    ),
                ),
                (
                    DigivolveLabel::Granted(1),
                    PromptText::new(
                        "Opponent has 3 Digimon",
                        "相手にデジモンが3体いる",
                        "對方有3隻數碼寶貝",
                        "对方有3只数码宝贝",
                    ),
                ),
            ],
            ..CardDef::EMPTY
        };
        static INTO: CardDef = CardDef {
            number: "T-LABEL-INTO",
            conditional_digivolve_from: &[
                ConditionalDigivolveFrom {
                    condition: |_| panic!("display must not inspect the board"),
                    ..ConditionalDigivolveFrom::CONDITION
                },
                ConditionalDigivolveFrom {
                    condition: |_| panic!("display must not inspect the board"),
                    ..ConditionalDigivolveFrom::CONDITION
                },
            ],
            digivolve_labels: &[
                (
                    DigivolveLabel::Conditional(0),
                    PromptText::new(
                        "You have 3 cards",
                        "自分のカードが3枚",
                        "我方有3張卡",
                        "我方有3张卡牌",
                    ),
                ),
                (
                    DigivolveLabel::Conditional(1),
                    PromptText::new(
                        "You have 5 cards",
                        "自分のカードが5枚",
                        "我方有5張卡",
                        "我方有5张卡牌",
                    ),
                ),
            ],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&SOURCE, &INTO]);
        for granted in [false, true] {
            let labels: Vec<_> = (0..2)
                .map(|index| {
                    let requirement = if granted {
                        super::DigivolveRequirement::Granted {
                            source: SOURCE.number,
                            index,
                        }
                    } else {
                        super::DigivolveRequirement::Conditional(index)
                    };
                    digivolve_requirement_label(
                        &INTO,
                        DigivolveLine {
                            cost: 2,
                            base: 3,
                            requirement,
                            granted_by: None,
                        },
                        &reg,
                        Payment::FULL,
                        false,
                    )
                })
                .collect();
            assert_ne!(labels[0].en, labels[1].en);
            assert_ne!(labels[0].ja, labels[1].ja);
            assert_ne!(labels[0].zh_hant, labels[1].zh_hant);
            assert_ne!(labels[0].zh_hans, labels[1].zh_hans);
            assert!(labels.iter().all(|label| label.en.ends_with("→ Cost 2")));
            assert_eq!(labels[0].en.contains("Opponent"), granted);
        }
    }

    #[test]
    fn authored_or_description_follows_the_whole_existing_group() {
        static INTO: CardDef = CardDef {
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(3),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(3),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
            ],
            digivolve_labels: &[(
                DigivolveLabel::Printed(0),
                PromptText::new(
                    "Red or blue Lv.3",
                    "赤か青のLv.3",
                    "紅或藍色Lv.3",
                    "红或蓝色Lv.3",
                ),
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&INTO]);
        let red = DigivolveLine::printed(0, 1);
        let blue = DigivolveLine::printed(1, 1);
        assert!(super::same_digivolve_requirement(
            &INTO,
            red.requirement,
            blue.requirement
        ));
        assert_eq!(
            digivolve_requirement_label(&INTO, red, &reg, Payment::FULL, false),
            digivolve_requirement_label(&INTO, blue, &reg, Payment::FULL, false)
        );
        let mut game = base_game();
        let mut sim = super::Sim::new(&mut game, &reg, &[]);
        assert_eq!(
            sim.choose_digivolve_requirement(0, &INTO, vec![red, blue], 0, Payment::FULL)
                .unwrap()
                .unwrap()
                .requirement,
            red.requirement
        );
        assert_eq!(sim.answers_consumed(), 0);
    }

    // Three distinct conditions remain three choices; the lowest-priced one still pays one.
    #[test]
    fn distinct_requirements_keep_their_own_price_labels() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].hand = vec!["T-MIXLINE".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        let labels = match e.decision().map(|d| &d.kind) {
            Some(DecisionKind::ChooseMode { labels, .. }) => labels.clone(),
            other => panic!("expected a ChooseMode over distinct costs, got {other:?}"),
        };
        assert_eq!(e.decision().unwrap().prompt.minimum_cost_option, Some(0));
        let slugs: Vec<&str> = labels.iter().map(|l| l.en.as_ref()).collect();
        assert_eq!(slugs.len(), 3);
        assert!(slugs[0].ends_with("→ Cost 1"));
        assert!(slugs[1].ends_with("→ Cost 3") && slugs[2].ends_with("→ Cost 3"));
        assert_ne!(slugs[1], slugs[2]);
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 9); // the chosen (cheapest) cost 1 was paid
    }

    // M5: while the opponent's "[Opponent's Turn]" lock is live, the source's
    // `digivolve_cost_mods` discount is suppressed — the printed cost is paid in full.
    #[test]
    fn reduction_lock_suppresses_digivolve_cost_mods() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DISC3"]));
        g.players[1].battle.push(inst(10, &["T-LOCK"])); // live: p1's lock, p0's turn
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 7); // full printed 3 (10 → 7), discount locked
    }

    // M5 control: with no lock in play the same setup pays the discounted cost.
    #[test]
    fn cost_mod_applies_without_lock() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DISC3"]));
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 9); // 3 − 2 = 1 paid
    }

    // M5: a lock gated `[Your Turn]` (the LOCKING side's own turn) is dormant while the
    // OPPONENT digivolves — the reduction goes through.
    #[test]
    fn reduction_lock_inactive_outside_its_turn_window() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DISC3"]));
        g.players[1].battle.push(inst(10, &["T-LOCKOWN"])); // p1's [Your Turn] lock, p0 acting
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 9); // discount applied — the lock is turn-gated off
    }

    // M5: a rule lock is sourced by battle-area TOP cards only — buried as a digivolution
    // card (stack[0]) under a rules-free top, the lock lapses and the discount applies.
    // Anchors the top-card / `ActiveAt::Top` gate in `rule_lock_active`: a scan over the
    // whole stack would wrongly keep the buried lock alive and fail this test.
    #[test]
    fn reduction_lock_lapses_when_carrier_becomes_digivolution_card() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-DISC3"]));
        g.players[1].battle.push(inst(10, &["T-LOCK", "T-FILL"])); // lock buried under a plain top
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 9); // 3 − 2 = 1 paid — the buried lock is no source
    }

    // M5: the ＜Delay＞ one-shot `next_digivolve_discount` is a reduction too — locked, the
    // full cost is paid AND the one-shot is still consumed (its digivolution happened).
    #[test]
    fn reduction_lock_suppresses_delay_one_shot_but_still_consumes_it() {
        let reg = registry();
        let mut g = base_game();
        g.next_digivolve_discount = 2;
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[1].battle.push(inst(10, &["T-LOCK"]));
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 7); // full printed 3 — the one-shot could not reduce
        assert_eq!(c.next_digivolve_discount, 0); // …but it is consumed regardless
    }

    // M5 §1-3-9 boundary: a cheaper alternative requirement LINE is NOT a reduction — the
    // free (cost-0) trait line is still offered and payable under a live lock.
    #[test]
    fn reduction_lock_does_not_block_free_line() {
        let reg = registry();
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[1].battle.push(inst(10, &["T-LOCK"]));
        g.players[0].hand = vec!["T-FREELINE".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision // {0, 3} — two distinct line costs, both intact
        );
        assert_eq!(e.answer_choice(Answer::Number(0)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10); // the free line paid 0 — a waiver-like line, not a reduction
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-FREELINE")
        );
    }

    // ── N6: `DigivolveReq.name_exact` — §2-3-1-2 bare `[X]` = EXACT name ──

    static MAID: CardDef = CardDef {
        number: "T-MAID",
        name: "サクヤモン：巫女モード",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static PLAIN_SAKU: CardDef = CardDef {
        number: "T-SAKU",
        name: "サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // §2-3-1-4: "ACE" is not part of the name — modelled via `also_named`.
    static ACE_SAKU: CardDef = CardDef {
        number: "T-SAKUACE",
        name: "サクヤモンACE",
        also_named: &["サクヤモン"],
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A Lv.7 with ONE bare-bracket line: "from [Sakuyamon]: cost 1" (§2-3-1-2 exact).
    static NEXT_FORM: CardDef = CardDef {
        number: "T-NEXT",
        name: "Nextmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(7),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(14),
        digivolve: &[DigivolveReq {
            colors: &[],
            level: None,
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("サクヤモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    // THE rule trap (規則錨點): a bare `[Sakuyamon]` line must NOT accept
    // "Sakuyamon: Maid Mode" (a CONTAINS match would — revert `name_exact` to
    // `name_contains` in `digivolve_line_ok` and the first assertion fails), while
    // "Sakuyamon ACE" with `also_named: ["サクヤモン"]` MUST be accepted (alias-aware
    // `name_is`), as is the plain "Sakuyamon".
    #[test]
    fn name_exact_line_is_exact_and_alias_aware() {
        let req = &NEXT_FORM.digivolve[0];
        assert!(
            !crate::sim::digivolve_line_ok(req, &crate::LiveCard::loose(&MAID)),
            "§2-3-1-2: [Sakuyamon] is an exact name — Maid Mode must not satisfy it"
        );
        assert!(crate::sim::digivolve_line_ok(
            req,
            &crate::LiveCard::loose(&PLAIN_SAKU)
        ));
        assert!(
            crate::sim::digivolve_line_ok(req, &crate::LiveCard::loose(&ACE_SAKU)),
            "alias-aware: ACE is also named サクヤモン"
        );
    }

    // The same trap at the action level: digivolving NEXT_FORM onto a Maid-Mode top is
    // illegal (no line matches → no-op), onto the ACE it succeeds.
    #[test]
    fn name_exact_gates_the_digivolve_action() {
        let reg = Registry::new(vec![&MAID, &ACE_SAKU, &NEXT_FORM]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].hand = vec!["T-NEXT".into()];
        g.players[0].battle.push(inst(1, &["T-MAID"]));
        g.players[0].battle.push(inst(2, &["T-SAKUACE"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[0].stack().len(),
            1,
            "the Maid-Mode top satisfies no line → no-op"
        );
        assert_eq!(c.players[0].hand.len(), 1, "the hand card stays");
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 2,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].battle[1].stack().len(),
            2,
            "the ACE top satisfies the [サクヤモン] line via its alias"
        );
    }

    // ── N11a: `Op::BlastDigivolve.discount` ──

    // A Lv.4 with one printed line "red Lv.3: cost 5" — the discount test target.
    static UP5: CardDef = CardDef {
        number: "T-UP5",
        name: "Up5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(6),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 5,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-BLUE3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // `discount: Some(3)` pays the printed line cost − 3 = 2 (NOT 0, NOT 5); the stack /
    // §8-1-3 bonus draw behave like any digivolve. Revert the discount handling (always
    // free) and the memory assertion fails.
    #[test]
    fn blast_digivolve_discount_pays_reduced_cost() {
        let reg = Registry::new(vec![&RED3, &UP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].hand = vec!["T-UP5".into()];
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::BlastDigivolve {
                target: 1,
                hand_index: 0,
                payment: Payment::PrintedCost { discount: 3 },
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].battle[0].stack().len(), 2, "digivolved");
        assert_eq!(g.memory, -2, "paid printed 5 − discount 3 = 2");
        assert_eq!(g.players[0].deck.len(), 1, "§8-1-3 bonus draw");
    }

    // The §1-3-9 floor: a discount exceeding the printed cost pays 0 — and `None` keeps the
    // original §16-26 full waiver.
    #[test]
    fn blast_digivolve_discount_floors_at_zero_and_none_is_free() {
        for payment in [
            Payment::PrintedCost { discount: 99 },
            Payment::WithoutPaying,
        ] {
            let reg = Registry::new(vec![&RED3, &UP5]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 1;
            g.memory = 0;
            g.players[0].deck = vec!["T-FILL".into(); 2];
            g.players[0].hand = vec!["T-UP5".into()];
            g.players[0].battle.push(inst(1, &["T-RED3"]));
            let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::BlastDigivolve {
                    target: 1,
                    hand_index: 0,
                    payment,
                },
                None,
                0,
                0,
            )
            .expect("no pause");
            drop(sim);
            assert_eq!(g.players[0].battle[0].stack().len(), 2, "digivolved");
            assert_eq!(g.memory, 0, "nothing paid ({payment:?})");
        }
    }

    // ── A3: the `When::WouldDigivolve` cost-reduction window ──

    static WD_GATE: PromptRef = PromptRef::new(
        "Trash the bottom stored card under your Tamer to reduce the digivolve cost?",
        "テイマーの下の一番下の裏向きカードをトラッシュして進化コストを減らす？",
        "廢除馴獸師下面最底的背面朝上卡以減少進化費用？",
        "丢弃驯兽师下方最底的面朝下卡以减少进化费用？",
    );

    // The ST23-03/11 card-side contract: `[Your Turn]` + the digivolve-into card has the
    // trait → the wave-1 `trash_facedown_under_tamer_gated` cost → `ReduceDigivolveCost(n)`.
    fn wd_discount_eligible(ctx: &Ctx) -> bool {
        let crate::LiveEvent::WouldDigivolve { into, .. } = &ctx.event else {
            return false;
        };
        if ctx.game.turn() != ctx.controller {
            return false;
        }
        if !ctx
            .registry
            .get(into)
            .is_some_and(|d| crate::card_def::base_traits(d.definition()).any(|t| t == "GD"))
        {
            return false;
        }
        true
    }

    // The digivolution SOURCE carrying the window box on its top (−2).
    static WDTOP: CardDef = CardDef {
        number: "T-WDTOP",
        name: "Windowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TEST_TEST],
        effects: &[Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| wd_discount_eligible(ctx),
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&WD_GATE),
                        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
                        benefit: &EffectStage::Replace(|_, _| {
                            crate::ReplaceData::ReduceDigivolveCost(2)
                        }),
                    }),
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // A second responder as an INHERITED box (−1) — proves the subject sweep scans the whole
    // stack and the reductions SUM (§16-10 "multiple instances overlap", not first-wins).
    static WDINH: CardDef = CardDef {
        number: "T-WDINH",
        name: "Underwindowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        effects: &[Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| wd_discount_eligible(ctx),
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(&WD_GATE),
                        payment: CostPlan::One(CostPart::TrashOwnTamerStored { count: 1 }),
                        benefit: &EffectStage::Replace(|_, _| {
                            crate::ReplaceData::ReduceDigivolveCost(1)
                        }),
                    }),
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The [GD]-trait Lv.4 digivolved INTO (printed line: red Lv.3, cost 3).
    static GDUP: CardDef = CardDef {
        number: "T-GDUP",
        name: "GDUpmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TEST_GD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A cheap [GD] line (cost 1) for the §1-3-9 floor test.
    static GDCHEAP: CardDef = CardDef {
        number: "T-GDCHEAP",
        name: "GDCheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TEST_GD],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 1,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // The storing Tamer paying the window cost.
    static WDTAM: CardDef = CardDef {
        number: "T-WDTAM",
        name: "Storetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // C-2: the storing Tamer ALSO carries the ST23-13/14-shape `UnderTamerTrashed` reactor.
    // The draw is gated on the digivolved [GD] top ALREADY being on the field — true iff the
    // pending reactor resolved AFTER the digivolve completed (§15-8-3 enqueue-as-pending).
    static RTAM: CardDef = CardDef {
        number: "T-RTAM",
        name: "Reactamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::UnderTamerTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    if !ctx
                        .event
                        .tamer_stored_trashes()
                        .any(|(tamer, _)| ctx.self_iid.clone() == Some(tamer))
                    {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    let digivolve_done = ctx.game.battle(ctx.controller).any(|i| {
                        ctx.game
                            .live_top(ctx.registry.raw(), &i.iid())
                            .is_some_and(|d| crate::test_printed_number_is_any(&d, &["T-GDUP"]))
                    });
                    if digivolve_done {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 1,
                        }]))
                    } else {
                        Ok(crate::OutcomeData::Nothing)
                    }
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn a3_registry() -> Registry {
        Registry::new(vec![
            &WDTOP, &WDINH, &GDUP, &GDCHEAP, &WDTAM, &RTAM, &UP4, &LOCK, &FILLER,
        ])
    }

    /// p0 main phase, memory 10, the windowed source (iid 1) + a Tamer (iid 5) storing
    /// `stored` face-down cards, `hand_card` in hand, deck stocked for the draws.
    fn a3_game(source: &[&str], stored: usize, hand_card: &str, tamer: &str) -> Game {
        let mut g = base_game();
        g.players[0].battle.push(inst(1, source));
        let mut t = inst(5, &[tamer]);
        t.set_stored_facedown(vec!["T-FILL".into(); stored]);
        g.players[0].battle.push(t);
        g.players[0].hand = vec![hand_card.into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        g
    }

    // A3: yes → the stored card is trashed (the §16-10-shape "by X" cost) and the digivolve
    // pays 3 − 2 = 1. The gate yes/no PAUSES the engine — the answer arriving later proves
    // the replay model works inside the window. Revert the `poll_would_digivolve` call in
    // `Sim::digivolve` → no decision, full cost → fails.
    #[test]
    fn would_digivolve_window_reduces_cost_and_pays_the_trash() {
        let reg = a3_registry();
        let g = a3_game(&["T-WDTOP"], 1, "T-GDUP", "T-WDTAM");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "paid 3 − 2 = 1");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-GDUP")
        );
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
        assert!(
            tamer.stored_facedown().is_empty(),
            "the stored card was paid"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string())
        );
    }

    // A3 §15-7-2: declining the optional "by X" pays nothing and reduces nothing.
    #[test]
    fn would_digivolve_decline_pays_full_cost() {
        let reg = a3_registry();
        let g = a3_game(&["T-WDTOP"], 1, "T-GDUP", "T-WDTAM");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "full printed line cost");
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
        assert_eq!(tamer.stored_facedown().len(), 1, "no cost paid on decline");
    }

    // A3 §16-10 "multiple instances overlap": the top box (−2) AND the inherited box (−1)
    // both pay and STACK to −3 (cost 3 → 0) — the poll keeps going, never first-wins. Two
    // separate pauses replay correctly with accumulating answers.
    #[test]
    fn would_digivolve_overlapping_responders_stack() {
        let reg = a3_registry();
        let g = a3_game(&["T-WDINH", "T-WDTOP"], 2, "T-GDUP", "T-WDTAM");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Number(0)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "paid 3 − (2 + 1) = 0");
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
        assert!(
            tamer.stored_facedown().is_empty(),
            "both costs paid (2 pops)"
        );
    }

    // A3 §1-3-9: the reduction can't push the cost below 0 — a −2 on a cost-1 line pays 0
    // (the cost is still paid; §16-10 the executed reduction is mandatory).
    #[test]
    fn would_digivolve_reduction_floors_at_zero() {
        let reg = a3_registry();
        let g = a3_game(&["T-WDTOP"], 1, "T-GDCHEAP", "T-WDTAM");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10, "cost 1 − 2 floors at 0");
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
        assert!(
            tamer.stored_facedown().is_empty(),
            "the cost was still paid"
        );
    }

    // Q1285 / §15-7-5: the reduction lock leaves the optional cost available; paying it
    // still grants no reduction while the lock remains.
    #[test]
    fn would_digivolve_lock_keeps_the_cost_window_but_denies_the_reduction() {
        let reg = a3_registry();
        let mut g = a3_game(&["T-WDTOP"], 1, "T-GDUP", "T-WDTAM");
        g.players[1].battle.push(inst(10, &["T-LOCK"])); // p1's [Opponent's Turn] lock, p0 acting
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision,
            "the optional processing condition remains available under the lock"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "full cost paid");
        let tamer = c.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
        assert!(
            tamer.stored_facedown().is_empty(),
            "the selected cost was paid"
        );
    }

    // ── : pool-3 (the in-hand `into` card) is DISJOINT from the on-field pools ──

    // The card an author would get wrong: an "into THIS card in your hand" flat reducer with NO
    // `Ctx::digivolving_into_this_card()` gate at all — its `run` says yes to any would-digivolve
    // window it is handed. Keyed `ActiveAt::Hand`, so only `would_digivolve_on_card_responders`
    // can hand it one; the on-field sweeps (pools 1-2) match Top/Inherited/Link and never reach it.
    static UNGUARDED_DSORB: CardDef = CardDef {
        number: "T-DSORB",
        name: "Unguardedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 3,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| {
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: Vec::new(),
                    replace: crate::ReplaceData::ReduceDigivolveCost(2),
                }))
            },
        })],
        ..CardDef::EMPTY
    };

    // A copy of the reducer sits on the board while another copy is digivolved into from the hand.
    // Only the hand copy qualifies for this window, so the price is 3 − 2 = 1.
    //
    // Using `ActiveAt::Top` would also select the field copy, making the cost zero.
    #[test]
    fn on_field_copy_does_not_answer_the_in_hand_window() {
        let reg = Registry::new(vec![&UNGUARDED_DSORB, &RED3, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RED3"])); // the digivolving source
        g.players[0].battle.push(inst(2, &["T-DSORB"])); // the second copy, already on the board
        g.players[0].hand = vec!["T-DSORB".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "3 − 2, reduced ONCE (not 3 − 2 − 2)");
        assert_eq!(
            c.players[0].battle[0].stack_top().map(String::as_str),
            Some("T-DSORB"),
            "the digivolution went through"
        );
    }

    // The other half, and the one that pins WHICH pool answered: the same unguarded copy sits on
    // the board, but the card being digivolved into is a plain Lv.4 — so pool-3 collects nothing
    // and the board copy is the only responder that could speak. It must not: an `ActiveAt::Hand`
    // box is unreachable from the field. Full cost 3.
    //
    // Without this the sibling test alone would still read 3 − 2 = 1 if ONLY the fixture were
    // mis-keyed back to `Top` (the board copy answering in pool-3's place, right number, wrong
    // pool). Here that mutation pays 1 instead of 3 and fails.
    #[test]
    fn a_hand_keyed_box_never_fires_from_the_board() {
        let reg = Registry::new(vec![&UNGUARDED_DSORB, &RED3, &UP4, &FILLER]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-RED3"]));
        g.players[0].battle.push(inst(2, &["T-DSORB"])); // the board copy, alone this time
        g.players[0].hand = vec!["T-UP4".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            10 - 3,
            "the board copy reduced nothing"
        );
    }

    // A3 card-side gate: digivolving into a card WITHOUT the trait never reaches the yes/no.
    #[test]
    fn would_digivolve_traitless_into_does_not_ask() {
        let reg = a3_registry();
        let g = a3_game(&["T-WDTOP"], 1, "T-UP4", "T-WDTAM");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 3, "full cost paid");
    }

    // A waived payment still opens WouldDigivolve and preserves the optional cost.
    // The cost is real even though its reduction cannot change a waived payment.
    #[test]
    fn blast_digivolve_opens_the_window_without_charging_memory() {
        let reg = a3_registry();
        for origin in 0..3 {
            let mut original = a3_game(&["T-WDTOP"], 1, "T-GDUP", "T-WDTAM");
            original.next_digivolve_discount = 2;
            if origin == 1 {
                original.players[0].trash = std::mem::take(&mut original.players[0].hand);
            }
            let op = || {
                if origin == 1 {
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: 1,
                        trash_index: 0,
                        payment: Payment::WithoutPaying,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else if origin == 2 {
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        target: 1,
                        hand_index: 0,
                        payment: Payment::WithoutPaying,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::StandardActionRoutes,
                        line_cost_cap: None,
                    }
                } else {
                    crate::OpData::BlastDigivolve {
                        target: 1,
                        hand_index: 0,
                        payment: Payment::WithoutPaying,
                    }
                }
            };
            let mut paused = original.clone();
            let mut sim = crate::sim::Sim::new(&mut paused, &reg, &[]);
            assert!(sim.apply_op(op(), None, 0, 0).is_err());
            drop(sim);
            assert_eq!(paused.players[0].battle[0].stack(), vec!["T-WDTOP"]);
            assert_eq!(
                paused.players[0].deck.len(),
                4,
                "no bonus draw before the cost"
            );
            for accept in [false, true] {
                let mut g = original.clone();
                let answers = [if accept {
                    Answer::Optional(Some(Box::new(Answer::Iids(vec![5]))))
                } else {
                    Answer::Optional(None)
                }];
                let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
                sim.apply_op(op(), None, 0, 0).expect("answered Would cost");
                drop(sim);
                assert_eq!(g.players[0].battle[0].stack(), vec!["T-WDTOP", "T-GDUP"]);
                assert_eq!(
                    g.memory, 10,
                    "waived payment stays waived after either answer"
                );
                assert_eq!(g.players[0].deck.len(), 3);
                assert_eq!(
                    g.next_digivolve_discount, 2,
                    "waiver keeps the future discount"
                );
                let tamer = g.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
                assert_eq!(tamer.stored_facedown().len(), usize::from(!accept));
                assert_eq!(g.players[0].trash.len(), usize::from(accept));
            }
        }
    }

    #[test]
    fn hand_payment_discount_is_scoped_and_obeys_the_live_lock() {
        let reg = Registry::new(vec![&RED3, &UP4, &LOCK, &FILLER]);
        for locked in [false, true] {
            let mut g = base_game();
            g.players[0].battle.push(inst(1, &["T-RED3"]));
            g.players[0].battle.push(inst(2, &["T-RED3"]));
            if locked {
                g.players[1].battle.push(inst(3, &["T-LOCK"]));
            }
            g.players[0].hand = vec!["T-UP4".into(), "T-UP4".into()];
            g.players[0].deck = vec!["T-FILL".into(); 3];
            let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::EffectDigivolveFromHand {
                    controller: 0,
                    target: 1,
                    hand_index: 0,
                    payment: Payment::PrintedCost { discount: 2 },
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::StandardActionRoutes,
                    line_cost_cap: None,
                },
                None,
                0,
                0,
            )
            .unwrap();
            drop(sim);
            assert_eq!(g.memory, if locked { 7 } else { 9 });
            assert_eq!(g.next_digivolve_discount, 0);
            let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
            sim.apply_op(
                crate::OpData::EffectDigivolveFromHand {
                    controller: 0,
                    target: 2,
                    hand_index: 0,
                    payment: Payment::FULL,
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::StandardActionRoutes,
                    line_cost_cap: None,
                },
                None,
                0,
                0,
            )
            .unwrap();
            drop(sim);
            assert_eq!(g.memory, if locked { 4 } else { 6 });
            assert_eq!(
                g.players[0].battle[1].stack_top().map(String::as_str),
                Some("T-UP4")
            );
        }
    }

    #[test]
    fn normal_trash_digivolve_keeps_actual_cost_but_rejects_insufficient_memory() {
        let reg = a3_registry();
        for accept in [false, true] {
            let mut g = a3_game(&["T-WDTOP"], 1, "T-GDUP", "T-WDTAM");
            g.players[0].trash = std::mem::take(&mut g.players[0].hand);
            g.memory = -10;
            let answers = [if accept {
                Answer::Optional(Some(Box::new(Answer::Iids(vec![5]))))
            } else {
                Answer::Optional(None)
            }];
            let mut sim = crate::sim::Sim::new(&mut g, &reg, &answers);
            sim.apply_op(
                crate::OpData::EffectDigivolveFromTrash {
                    controller: 0,
                    target: 1,
                    trash_index: 0,
                    payment: Payment::PrintedCost { discount: 0 },
                    requirements: RequirementMode::RESPECT,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                },
                None,
                0,
                0,
            )
            .expect("Would finishes even when the resulting price is unaffordable");
            drop(sim);
            assert_eq!(g.players[0].battle[0].stack(), vec!["T-WDTOP"]);
            assert_eq!(g.memory, -10, "never clamp an unaffordable payment");
            assert_eq!(g.players[0].deck.len(), 4);
            assert!(g.players[0].hand.is_empty());
            assert_eq!(
                g.players[0].trash.iter().filter(|c| *c == "T-GDUP").count(),
                1
            );
            let tamer = g.players[0].battle.iter().find(|i| i.iid == 5).unwrap();
            assert_eq!(tamer.stored_facedown().len(), usize::from(!accept));
            assert_eq!(
                g.players[0].trash.iter().filter(|c| *c == "T-FILL").count(),
                usize::from(accept)
            );
        }
    }

    // A3 C-2 timing (the spec's mandated case): the window's cost-trash emits
    // `UnderTamerTrashed`, whose reactor is enqueued as PENDING (§15-8-3) and resolves
    // AFTER the digivolve completes. The reactor's draw is gated on the digivolved [GD] top
    // already being on the field — resolving it synchronously at trash time (mid-digivolve,
    // before the stack push) would find no [GD] top and skip the draw → fails.
    #[test]
    fn under_tamer_reactor_resolves_after_the_digivolve_completes() {
        let reg = a3_registry();
        let g = a3_game(&["T-WDTOP"], 1, "T-GDUP", "T-RTAM");
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![5])), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "the reduction applied (3 − 2)");
        assert_eq!(
            c.players[0].hand.len(),
            2,
            "§8-1-3 bonus draw + the post-digivolve reactor draw"
        );
        assert_eq!(c.players[0].deck.len(), 2);
    }

    // M3 boundary: the discount touches ONLY the cost — the printed line is still validated.
    // A blue Lv.3 top satisfies no line of UP5 → the discounted blast is a no-op.
    #[test]
    fn blast_digivolve_discount_line_still_validated() {
        let reg = Registry::new(vec![&BLUE3, &UP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].deck = vec!["T-FILL".into(); 2];
        g.players[0].hand = vec!["T-UP5".into()];
        g.players[0].battle.push(inst(1, &["T-BLUE3"]));
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.apply_op(
            crate::OpData::BlastDigivolve {
                target: 1,
                hand_index: 0,
                payment: Payment::PrintedCost { discount: 3 },
            },
            None,
            0,
            0,
        )
        .expect("no pause");
        drop(sim);
        assert_eq!(
            g.players[0].battle[0].stack().len(),
            1,
            "line unmet → no-op"
        );
        assert_eq!(g.players[0].hand.len(), 1, "the hand card stays");
        assert_eq!(g.memory, 0, "nothing paid on a no-op");
    }

    // ── G: the conditional one-shot digivolve discount ──

    static G5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        ..CardDef::EMPTY
    };
    static G6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    static R3: CardDef = CardDef {
        number: "T-R3",
        name: "Red3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static R4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };

    // A matching green Lv.5→Lv.6 digivolve costs 4 less (cost 4 − 4 = 0) AND consumes the cond.
    // Revert the conditional block in `digivolve_costs` and the full 4 is paid.
    #[test]
    fn conditional_discount_applies_and_consumes_on_match() {
        let reg = Registry::new(vec![&G5, &G6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].hand = vec!["T-G6".into()];
        g.players[0].battle.push(inst(1, &["T-G5"]));
        g.next_digivolve_discount_cond = Some(DigivolveDiscountCond {
            color: Some(Color::Green),
            from_level: Some(5),
            to_level: Some(6),
            to_traits: Vec::new(),
            delta: 4,
            return_at_eot: false,
        });
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.digivolve(0, 0, 1, false).expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].battle[0].stack().len(), 2, "digivolved");
        assert_eq!(g.memory, 0, "cost 4 − discount 4 = 0 paid");
        assert_eq!(
            g.next_digivolve_discount_cond, None,
            "matching digivolve consumes the cond"
        );
    }

    // A NON-matching digivolve (red 3→4) is not discounted and does NOT consume the green cond.
    #[test]
    fn conditional_discount_skips_and_persists_on_mismatch() {
        let reg = Registry::new(vec![&R3, &R4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[0].hand = vec!["T-R4".into()];
        g.players[0].battle.push(inst(1, &["T-R3"]));
        let cond = DigivolveDiscountCond {
            color: Some(Color::Green),
            from_level: Some(5),
            to_level: Some(6),
            to_traits: Vec::new(),
            delta: 4,
            return_at_eot: false,
        };
        g.next_digivolve_discount_cond = Some(cond.clone());
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        sim.digivolve(0, 0, 1, false).expect("no pause");
        drop(sim);
        assert_eq!(g.players[0].battle[0].stack().len(), 2, "digivolved");
        assert_eq!(g.memory, -2, "full cost 2 paid (red line not discounted)");
        assert_eq!(
            g.next_digivolve_discount_cond,
            Some(cond),
            "non-matching digivolve leaves the cond standing"
        );
    }

    // Attribution × §3-4-7-3, asserted DIRECTLY because nothing else can.
    //
    // The obvious check — "mutate the breeding gate away, watch the coverage gate go red" — does
    // not work, and that is measured rather than argued: with the gate in
    // `for_each_digivolve_cost_mod` disabled, `cargo test` stayed green (the attribution only runs
    // under `DTCG_TRACE`) AND `scripts/engine-coverage.py` stayed green at 3476/3476 + 234/234.
    // It cannot do otherwise: it fails on a card that is NEVER credited, and dropping a gate only
    // ever ADDS credits — T-DISC3's battle-area credit already satisfies it. So the property is
    // pinned here, on the answer itself, and the pair is what makes it revert-proof: without the
    // battle case, a build whose attribution returned nothing at all would also pass.
    #[test]
    fn the_attribution_credits_a_battle_source_and_never_a_breeding_one() {
        let reg = Registry::new(vec![&DISC3, &UP4, &FILLER]);
        let into = reg.get("T-UP4").expect("fixture registered");

        let mut battle = base_game();
        battle.players[0].battle.push(inst(1, &["T-DISC3"]));
        let mut sim = crate::sim::Sim::new(&mut battle, &reg, &[]);
        assert_eq!(
            sim.digivolve_pricing_sources(0, DigivolveOrigin::Hand, &[1], &[], Some(into), true)
                .unwrap(),
            vec!["T-DISC3"],
            "the box that moved the price is the card credited for it"
        );
        drop(sim);

        let mut breeding = base_game();
        breeding.players[0].breeding.push(inst(1, &["T-DISC3"]));
        let mut sim = crate::sim::Sim::new(&mut breeding, &reg, &[]);
        assert!(
            sim.digivolve_pricing_sources(0, DigivolveOrigin::Hand, &[1], &[], Some(into), true)
                .unwrap()
                .is_empty(),
            "§3-4-7-3: a breeding source took nothing, so it is credited with nothing"
        );
    }
    #[test]
    fn spirit_materials_exclude_the_physical_copy_in_both_zones() {
        let registry = Registry::new(vec![&RED3]);
        for moved in 0..3 {
            let mut game = base_game();
            game.players[0].hand = vec![RED3.number.into(); 3];
            game.players[0].trash = vec![RED3.number.into()];
            let answers = [Answer::Indices(vec![0, 1, 2])];
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &answers);
            let incoming = sim.game.players[0].hand[1].identity;
            let mut expected: Vec<_> = sim.game.players[0]
                .hand
                .iter()
                .chain(&sim.game.players[0].trash)
                .filter(|card| card.identity.cid != incoming.cid)
                .map(|card| card.identity.cid)
                .collect();
            if moved == 1 {
                sim.game.players[0].hand.swap(0, 1);
            } else if moved == 2 {
                let card = sim.remove_card(ZoneId::Hand(0), 1).unwrap();
                sim.insert_known_card(ZoneId::Trash(0), 0, card, crate::sim::KnownIdentity::PUBLIC);
                assert_ne!(sim.game.players[0].trash[0].identity, incoming);
            }
            let reader = crate::sim::Reader::new(sim.game, &registry);
            let candidates = reader.spirit_place_candidates(0, |_| true, incoming.cid);
            assert_eq!(candidates.len(), 3);
            for (zone, index, _) in &candidates {
                let card = match zone {
                    Zone::Hand => &sim.game.players[0].hand[*index],
                    Zone::Trash => &sim.game.players[0].trash[*index],
                    _ => unreachable!("material zone"),
                };
                assert_ne!(card.identity.cid, incoming.cid);
            }
            assert!(reader.spirit_place_available(0, 3, |_| true, incoming.cid));
            assert!(!reader.spirit_place_available(0, 4, |_| true, incoming.cid));
            assert!(
                !sim.pay_spirit_place_cost(0, 4, |_| true, incoming.cid)
                    .unwrap()
            );
            assert!(sim.game.players[0].deck.is_empty());
            assert!(
                sim.pay_spirit_place_cost(0, 3, |_| true, incoming.cid)
                    .unwrap()
            );
            let mut paid: Vec<_> = sim.game.players[0]
                .deck
                .iter()
                .map(|card| card.identity.cid)
                .collect();
            paid.sort();
            expected.sort();
            assert_eq!(paid, expected);
            let remaining: Vec<_> = sim.game.players[0]
                .hand
                .iter()
                .chain(&sim.game.players[0].trash)
                .map(|card| card.identity.cid)
                .collect();
            assert_eq!(remaining, vec![incoming.cid]);
        }
    }

    #[test]
    fn self_matching_spirit_keeps_other_copies_and_restores_payment_once() {
        // A mechanism fixture; Susanoomon's real predicate does not accept itself.
        static SELF_MATCHING: CardDef = CardDef {
            number: "T-SPIRIT-SELF-MATCHING",
            name: "Self matching Spirit",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(7),
            dp: CardNumber::new(15000),
            digivolve: &[DigivolveReq {
                level: Some(6),
                cost: 7,
                ..DigivolveReq::EMPTY
            }],
            digivolve_onto_tamer: &[SpiritEvolution {
                method: TamerEvolutionMethod::TreatAsDigimon { level: 6 },
                cost: SpiritCost::PlaceCards {
                    count: 2,
                    pred: |_| true,
                },
                ..SpiritEvolution::EMPTY
            }],
            ..CardDef::EMPTY
        };
        let tamer = &crate::cards::card_bt2_088::CARD;
        let registry = Registry::new(vec![&SELF_MATCHING, &RED3, &FILLER, tamer]);
        let mut game = base_game();
        game.players[0].battle = vec![inst(1, &[tamer.number])];
        game.players[0].hand = vec![
            SELF_MATCHING.number.into(),
            SELF_MATCHING.number.into(),
            RED3.number.into(),
        ];
        game.players[0].trash = vec![RED3.number.into()];
        game.players[0].deck = vec![FILLER.number.into()];
        let mut engine = Engine::new(game, &registry);
        let incoming = engine.committed().players[0].hand[0].identity.cid;
        let other = engine.committed().players[0].hand[1].identity.cid;
        let trash = engine.committed().players[0].trash[0].identity.cid;
        assert!(
            crate::legal_actions(engine.committed(), &registry)
                .expect("board query settles")
                .contains(&Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                })
        );
        assert_eq!(
            engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert!(matches!(&engine.decision().unwrap().kind,
            DecisionKind::ChooseCards { options, zones, min: 2, max: 2, .. }
                if options == &vec![SELF_MATCHING.number.to_string(), RED3.number.to_string(), RED3.number.to_string()]
                    && zones == &vec![CardZone::Hand, CardZone::Hand, CardZone::Trash]));
        let saved = serde_json::to_string(&engine.snapshot()).unwrap();
        let mut restored = Engine::restore(serde_json::from_str(&saved).unwrap(), &registry);
        assert_eq!(restored.decision(), engine.decision());
        for run in [&mut engine, &mut restored] {
            assert_eq!(
                crate::cards::common::resume_with_placement_order(run, Answer::Indices(vec![0, 2])),
                StepResult::Idle
            );
            let result = run.committed();
            assert_eq!(result.memory, 3);
            assert_eq!(
                result.players[0]
                    .deck
                    .iter()
                    .map(|card| card.identity.cid)
                    .collect::<Vec<_>>(),
                vec![trash, other]
            );
            assert_eq!(
                result.players[0].battle[0]
                    .stack
                    .last()
                    .unwrap()
                    .card
                    .identity
                    .cid,
                incoming
            );
            assert_eq!(result.players[0].hand.len(), 2);
            assert!(result.players[0].trash.is_empty());
            assert!(result.declared_cards.is_empty());
        }
        assert!(restored.committed() == engine.committed());
    }

    #[test]
    fn spirit_candidates_obey_the_executor_origin_contract() {
        let registry = crate::card_registry();
        let mut game = base_game();
        game.players[0].battle = vec![Instance::new(1, vec!["BT2-088".into()])];
        game.players[0].hand = vec!["BT7-112".into(), "BT2-088".into()];
        game.players[0].trash = vec!["BT7-112".into()];
        game.players[0].trash.extend(vec!["BT7-011".into(); 9]);
        game.ensure_card_ids();
        let reader = crate::sim::Reader::new(&game, &registry);
        let candidates = |zone, requirements, lines| {
            reader.effect_digivolve_candidates(
                0,
                1,
                zone,
                requirements,
                lines,
                None,
                true,
                &|card| card.definition().number == "BT7-112",
            )
        };
        assert_eq!(
            candidates(
                CardZone::Hand,
                &RequirementMode::RESPECT,
                LineScope::StandardActionRoutes
            ),
            vec![0],
            "ten materials permit the hand declaration"
        );
        assert!(
            candidates(
                CardZone::Trash,
                &RequirementMode::RESPECT,
                LineScope::PrintedRequirements
            )
            .is_empty()
        );
        for requirements in [&RequirementMode::RESPECT, &RequirementMode::IGNORE_ALL] {
            assert!(
                candidates(
                    CardZone::Trash,
                    requirements,
                    LineScope::StandardActionRoutes
                )
                .is_empty(),
                "the executor refuses standard action routes outside hand"
            );
        }
    }

    #[test]
    fn raw_spirit_predicate_never_consumes_hidden_hand() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        let registry = Registry::new(vec![&RED3]);
        for preview in [true, false] {
            CALLS.store(0, Ordering::SeqCst);
            let mut game = base_game();
            game.players[0].hand.push("T-RED3".into());
            game.players[0].deck.push("T-RED3".into());
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            let incoming = sim.game.players[0].deck[0].identity.cid;
            sim.used = 1;
            if preview {
                sim.probe = Some(crate::sim::ProbeRun::new(1, 0));
            }
            let result = sim.pay_spirit_place_cost(
                0,
                1,
                |_| {
                    CALLS.fetch_add(1, Ordering::SeqCst);
                    false
                },
                incoming,
            );
            if preview {
                assert!(result.is_err());
                assert_eq!(CALLS.load(Ordering::SeqCst), 0);
            } else {
                assert!(result.is_ok());
                assert_eq!(CALLS.load(Ordering::SeqCst), 1);
            }
        }
    }

    #[test]
    fn raw_digisorption_hand_scan_does_not_mean_no_candidates() {
        use crate::state::{DigisorptionCost, DigisorptionWindow};
        let registry = Registry::new(vec![&RED3]);
        for mode in 0..3 {
            let mut game = base_game();
            game.players[0].hand.push("T-RED3".into());
            game.next_digisorption_window = Some(DigisorptionWindow {
                color: if mode == 1 { Some(Color::Green) } else { None },
                from_level: None,
                to_level: None,
                reduce: 2,
                source: "T-RED3".into(),
                gate: crate::sim::PROBE_UNKNOWN.text().clone(),
                pick: crate::sim::PROBE_UNKNOWN.text().clone(),
                cost: if mode == 2 {
                    DigisorptionCost::SuspendDigimon
                } else {
                    DigisorptionCost::TrashHandDigimonMatchingColor
                },
            });
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            sim.used = 1;
            sim.probe = Some(crate::sim::ProbeRun::new(1, 0));
            let result = sim.poll_digisorption_window(0, &[Color::Blue], None, &"T-RED3".into(), 0);
            if mode == 0 {
                let pause = result.unwrap_err();
                assert_eq!(
                    pause.0.prompt.label.unwrap().en,
                    crate::sim::PROBE_UNKNOWN.en
                );
            } else {
                assert_eq!(result.unwrap(), 0);
            }
            assert_eq!(sim.game.players[0].hand, ["T-RED3"]);
        }
    }
    // Real Would responder execution; no flattened or fabricated Applied reports.
    const fn r3_effect(run: fn(&crate::ActivationCtx) -> RunResult) -> Effect {
        Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run,
            },
        )
    }
    const R3_BODY: CardDef = CardDef {
        number: "T-WD464",
        name: "Would responder",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static R3_OPS: CardDef = CardDef {
        number: "T-WD464",
        effects: &[r3_effect(|ctx| {
            Ok(crate::OutcomeData::Sequence(vec![
                crate::OpData::GainMemory {
                    player: ctx.controller,
                    delta: 1,
                },
            ]))
        })],
        ..R3_BODY
    };
    static R3_PAID: CardDef = CardDef {
        effects: &[r3_effect(|ctx| {
            let p = ctx.controller;
            Ok(crate::OutcomeData::paid_sequence(
                vec![crate::OpData::Draw { player: p, n: 2 }],
                move |ctx, cost| {
                    assert_eq!(cost.count(0), 2);
                    assert!(cost.cost_paid());
                    assert_eq!(ctx.game.hand_len(p), 2);
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: p,
                            delta: 2,
                        },
                    ]))
                },
            ))
        })],
        ..R3_BODY
    };
    static R3_THEN: CardDef = CardDef {
        effects: &[r3_effect(|ctx| {
            let p = ctx.controller;
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::Draw { player: p, n: 2 }],
                move |ctx, actual| {
                    assert_eq!(ctx.game.hand_len(p), actual.count(0));
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: p,
                            delta: actual.count(0) as i32,
                        },
                    ]))
                },
            ))
        })],
        ..R3_BODY
    };
    static R3_REDUCER: CardDef = CardDef {
        effects: &[r3_effect(|ctx| {
            let p = ctx.controller;
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::GainMemory {
                    player: p,
                    delta: 1,
                }],
                move |_, _| {
                    Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                        cost_sequence: vec![crate::OpData::Draw { player: p, n: 2 }],
                        replace: crate::ReplaceData::ReduceDigivolveCost(2),
                    }))
                },
            ))
        })],
        ..R3_BODY
    };

    fn r3_board(responder: &CardDef, locked: bool) -> Game {
        let mut g = base_game();
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &[RED3.number]), inst(2, &[responder.number])];
        if locked {
            g.players[1].battle.push(inst(10, &[LOCK.number]));
        }
        g
    }

    #[test]
    fn r3_other_responder_ops_and_real_partial_costs_under_reduction_lock() {
        for card in [&R3_OPS, &R3_PAID, &R3_THEN, &R3_REDUCER] {
            for locked in [false, true] {
                for available in 0..=2 {
                    let reg = Registry::new(vec![card, &RED3, &UP4, &LOCK, &FILLER]);
                    let mut g = r3_board(card, locked);
                    g.players[0].deck = vec![FILLER.number.into(); available];
                    let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
                    let reduction = sim
                        .poll_would_digivolve(
                            0,
                            1,
                            &UP4.number.into(),
                            DigivolveOrigin::Hand,
                            None,
                            0,
                        )
                        .unwrap();
                    let is_reducer = std::ptr::eq(card, &R3_REDUCER);
                    let expected_gain = if std::ptr::eq(card, &R3_PAID) {
                        if available == 2 { 2 } else { 0 }
                    } else if std::ptr::eq(card, &R3_THEN) {
                        available as i32
                    } else {
                        1
                    };
                    assert_eq!(
                        sim.game.memory, expected_gain,
                        "{} locked={locked}, available={available}",
                        card.name
                    );
                    assert_eq!(
                        reduction,
                        if is_reducer && !locked && available == 2 {
                            2
                        } else {
                            0
                        }
                    );
                    let draws = !std::ptr::eq(card, &R3_OPS);
                    assert_eq!(
                        sim.game.players[0].hand.len(),
                        if draws { available } else { 0 }
                    );
                    assert_eq!(
                        sim.game
                            .used_counts
                            .iter()
                            .find(|((_, number, index), _)| number == card.number && *index == 0)
                            .map(|(_, count)| count),
                        Some(&1)
                    );
                    assert_eq!(
                        sim.events
                            .iter()
                            .filter(|e| matches!(e, ClientEvent::EffectActivated { .. }))
                            .count(),
                        1
                    );
                    // A second poll in the same turn cannot run this OPT responder again.
                    assert_eq!(
                        sim.poll_would_digivolve(
                            0,
                            1,
                            &UP4.number.into(),
                            DigivolveOrigin::Hand,
                            None,
                            0
                        )
                        .unwrap(),
                        0
                    );
                    assert_eq!(sim.game.memory, expected_gain);
                }
            }
        }
    }

    static R3_PICK: PromptRef = PromptRef::new(
        "Choose the suspend cost",
        "レストする対象",
        "選擇休息成本",
        "选择休息费用",
    );
    static R3_FINISH: PromptRef =
        PromptRef::new("Grant Rush?", "速攻を与える？", "授予速攻？", "赋予速攻？");
    static R3_NESTED: CardDef = CardDef {
        effects: &[r3_effect(|ctx| {
            let crate::LiveEvent::WouldDigivolve { iid: target, .. } = ctx.event.clone() else {
                return Ok(crate::OutcomeData::Nothing);
            };
            let p = ctx.controller;
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::Draw { player: p, n: 1 }],
                move |ctx, drawn| {
                    assert_eq!(ctx.self_iid.clone(), Some(ctx.game.test_reference(2)));
                    assert_eq!(drawn.count(0), 1);
                    assert_eq!(ctx.game.own_hand(), &["T-FIRST".to_string()]);
                    let chosen = ctx
                        .pick_from_iids_prompt(
                            vec![ctx.game.test_reference(3), ctx.game.test_reference(4)],
                            1,
                            1,
                            &R3_PICK,
                        )?
                        .first()
                        .cloned()
                        .expect("fixture target");
                    Ok(crate::OutcomeData::paid_sequence(
                        vec![crate::OpData::Suspend {
                            iid: chosen.clone(),
                        }],
                        move |ctx, cost| {
                            assert!(cost.cost_paid());
                            assert!(
                                ctx.game
                                    .battle(p)
                                    .any(|i| i.iid() == chosen && i.suspended())
                            );
                            Ok(crate::OutcomeData::then_sequence(
                                vec![crate::OpData::Draw { player: p, n: 1 }],
                                move |ctx, drawn| {
                                    assert_eq!(drawn.count(0), 1);
                                    assert_eq!(ctx.game.hand_len(p), 3);
                                    assert_eq!(ctx.game.own_hand().len(), 2);
                                    Ok(if ctx.pick_yesno_prompt(&R3_FINISH)? {
                                        crate::OutcomeData::Sequence(vec![
                                            crate::OpData::GrantKeyword {
                                                targets: vec![target],
                                                keyword: Kw::Rush,
                                                duration: crate::DurationData::ThisTurn,
                                            },
                                        ])
                                    } else {
                                        crate::OutcomeData::Nothing
                                    })
                                },
                            ))
                        },
                    ))
                },
            ))
        })],
        ..R3_BODY
    };

    #[test]
    fn r3_other_responder_nested_questions_restore_and_reject_invalid_answers() {
        let reg = Registry::new(vec![&R3_NESTED, &RED3, &UP4, &FILLER]);
        let mut initial = r3_board(&R3_NESTED, false);
        initial.memory = 5;
        initial.players[0]
            .battle
            .extend([inst(3, &[RED3.number]), inst(4, &[RED3.number])]);
        initial.players[0].hand = vec![UP4.number.into()];
        initial.players[0].deck = vec!["T-BONUS".into(), "T-SECOND".into(), "T-FIRST".into()];
        for finish in [false, true] {
            let mut expected = None;
            for restore in [false, true] {
                let mut e = Engine::new(initial.clone(), &reg);
                assert_eq!(
                    e.act(Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1
                    }),
                    StepResult::AwaitDecision
                );
                for (step, answer) in [Answer::Iids(vec![4]), Answer::Bool(finish)]
                    .into_iter()
                    .enumerate()
                {
                    let decision = serde_json::to_value(e.decision()).unwrap();
                    let board = serde_json::to_value(e.game()).unwrap();
                    let events = serde_json::to_value(e.events()).unwrap();
                    assert_eq!(e.game().players[0].hand.len(), step + 1);
                    assert_eq!(e.game().players[0].deck.len(), 2 - step);
                    assert_eq!(e.game().players[0].battle[3].suspended, step == 1);
                    assert!(!e.game().players[0].battle[2].suspended);
                    assert_eq!(
                        e.decision().unwrap().prompt.label,
                        Some(if step == 0 {
                            R3_PICK.text().clone()
                        } else {
                            R3_FINISH.text().clone()
                        })
                    );
                    if restore {
                        let serialized = serde_json::to_string(&e.snapshot()).unwrap();
                        e = Engine::restore(
                            serde_json::from_str::<Continuation>(&serialized).unwrap(),
                            &reg,
                        );
                        assert_eq!(serde_json::to_value(e.decision()).unwrap(), decision);
                        assert_eq!(serde_json::to_value(e.game()).unwrap(), board);
                        assert_eq!(serde_json::to_value(e.events()).unwrap(), events);
                        let retained = serde_json::to_value(e.snapshot()).unwrap();
                        assert_eq!(
                            e.answer_choice(Answer::Iids(vec![999])),
                            StepResult::AwaitDecision
                        );
                        assert_eq!(serde_json::to_value(e.snapshot()).unwrap(), retained);
                        assert_eq!(serde_json::to_value(e.decision()).unwrap(), decision);
                        assert_eq!(serde_json::to_value(e.game()).unwrap(), board);
                        assert_eq!(serde_json::to_value(e.events()).unwrap(), events);
                    }
                    assert_eq!(
                        e.answer_choice(answer),
                        if step == 0 {
                            StepResult::AwaitDecision
                        } else {
                            StepResult::Idle
                        }
                    );
                }
                let final_state = (
                    serde_json::to_value(e.committed()).unwrap(),
                    serde_json::to_value(e.events()).unwrap(),
                );
                if let Some(expected) = &expected {
                    assert_eq!(&final_state, expected);
                } else {
                    expected = Some(final_state);
                }
                assert_eq!(e.committed().memory, 2);
                assert_eq!(e.committed().players[0].hand.len(), 3);
                assert!(e.committed().players[0].deck.is_empty());
                assert_eq!(
                    crate::has_keyword(e.committed(), &reg, 1, Property::Rush),
                    finish
                );
                assert_eq!(
                    e.committed()
                        .used_counts
                        .iter()
                        .find(|((_, card, index), _)| card == R3_NESTED.number && *index == 0)
                        .map(|(_, count)| count),
                    Some(&1)
                );
            }
        }
    }

    static R3_ABORT: CardDef = CardDef {
        effects: &[
            r3_effect(|ctx| {
                let crate::LiveEvent::WouldDigivolve { iid, .. } = ctx.event.clone() else {
                    return Ok(crate::OutcomeData::Nothing);
                };
                Ok(crate::OutcomeData::then_sequence(
                    vec![crate::OpData::GrantEffect {
                        targets: vec![ctx.game.test_reference(3)],
                        source: "T-WD464".into(),
                        effect_idx: 1,
                        expires: crate::DurationData::ThisTurn,
                    }],
                    move |_, granted| {
                        assert_eq!(granted.granted_to(0), 1);
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: iid.clone(),
                        }]))
                    },
                ))
            }),
            Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Granted,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::GrantKeyword {
                                targets: vec![ctx.self_iid.clone().unwrap()],
                                keyword: Kw::Blitz,
                                duration: crate::DurationData::ThisTurn,
                            },
                        ]))
                    },
                },
            ),
        ],
        ..R3_BODY
    };

    #[test]
    fn r3_failed_parent_reports_no_child_deletion_and_keeps_completed_grant() {
        let reg = Registry::new(vec![&R3_ABORT, &RED3, &UP4]);
        for from_trash in [false, true] {
            let mut g = r3_board(&R3_ABORT, false);
            g.players[0].battle.push(inst(3, &[RED3.number]));
            let op = if from_trash {
                g.players[0].trash = vec![UP4.number.into()];
                crate::OpData::EffectDigivolveFromTrash {
                    target: 1,
                    trash_index: 0,
                    payment: Payment::Specified(3),
                    controller: 0,
                    requirements: RequirementMode::IGNORE_ALL,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }
            } else {
                g.players[0].hand = vec![UP4.number.into()];
                crate::OpData::EffectDigivolveFromHand {
                    target: 1,
                    hand_index: 0,
                    payment: Payment::Specified(3),
                    controller: 0,
                    requirements: RequirementMode::IGNORE_ALL,
                    lines: LineScope::PrintedRequirements,
                    line_cost_cap: None,
                }
            };
            let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
            let parent = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
            assert_eq!(parent.reports().len(), 1);
            assert!(!parent.took_effect(0));
            assert_eq!(parent.count(0), 0);
            assert_eq!(parent.deleted_count(), 0);
            assert_eq!(parent.granted_to(0), 0);
            assert!(!sim.game.players[0].battle.iter().any(|i| i.iid == 1));
            let recipient = sim.game.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 3)
                .unwrap();
            assert_eq!(recipient.installed.len(), 1);
            assert_eq!(recipient.installed[0].source, R3_ABORT.number);
            assert_eq!(recipient.installed[0].effect_idx, 1);
            assert_eq!(recipient.installed[0].granter, Some(0));
            assert_eq!(sim.game.memory, 0);
            if from_trash {
                assert!(
                    sim.game.players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == UP4.number)
                );
            } else {
                assert_eq!(sim.game.players[0].hand, [UP4.number]);
            }
        }
    }

    static R3_LEAVING: CardDef = CardDef {
        effects: &[r3_effect(|ctx| {
            let me = ctx.self_iid.clone().unwrap();
            Ok(crate::OutcomeData::then_sequence(
                vec![crate::OpData::ReturnToHand { iid: me.clone() }],
                move |ctx, returned| {
                    assert!(returned.took_effect(0));
                    assert!(!ctx.game.battle(ctx.controller).any(|i| i.iid() == me));
                    Ok(if ctx.pick_yesno_prompt(&R3_FINISH)? {
                        crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        }])
                    } else {
                        crate::OutcomeData::Nothing
                    })
                },
            ))
        })],
        ..R3_BODY
    };

    #[test]
    fn r3_other_responder_leaving_keeps_printed_prompt_source() {
        let reg = Registry::new(vec![&R3_LEAVING, &RED3, &UP4]);
        let mut g = r3_board(&R3_LEAVING, false);
        g.memory = 5;
        g.players[0].hand = vec![UP4.number.into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.source.as_deref(),
            Some(R3_LEAVING.number)
        );
        assert!(!e.game().players[0].battle.iter().any(|i| i.iid == 2));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(e.committed().memory, 3);
        assert_eq!(e.committed().players[0].hand, [R3_LEAVING.number]);
        assert_eq!(
            e.committed()
                .used_counts
                .iter()
                .find(|((_, card, index), _)| card == R3_LEAVING.number && *index == 0)
                .map(|(_, count)| count),
            Some(&1)
        );
    }

    static R3_REMOVE_LOCK: CardDef = CardDef {
        effects: &[r3_effect(|ctx| {
            Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                cost_sequence: vec![crate::OpData::ReturnToHand {
                    iid: ctx.game.test_reference(10),
                }],
                replace: crate::ReplaceData::ReduceDigivolveCost(2),
            }))
        })],
        ..R3_BODY
    };

    #[test]
    fn r3_reduction_reads_the_lock_after_its_cost_removes_the_carrier() {
        let reg = Registry::new(vec![&R3_REMOVE_LOCK, &RED3, &UP4, &LOCK]);
        let mut g = r3_board(&R3_REMOVE_LOCK, true);
        let mut sim = crate::sim::Sim::new(&mut g, &reg, &[]);
        assert_eq!(
            sim.poll_would_digivolve(0, 1, &UP4.number.into(), DigivolveOrigin::Hand, None, 0)
                .unwrap(),
            2
        );
        assert!(sim.game.players[1].battle.is_empty());
        assert_eq!(sim.game.players[1].hand, [LOCK.number]);
        assert_eq!(
            sim.game
                .used_counts
                .iter()
                .find(|((_, card, index), _)| card == R3_REMOVE_LOCK.number && *index == 0)
                .map(|(_, count)| count),
            Some(&1)
        );
    }

    #[test]
    fn r3_real_gaossmon_allows_hidden_potential_and_digisorption_costs_without_discount() {
        let reg = Registry::new(
            ["ST4-03", "ST4-07", "BT5-008", "BT3-103", "BT2-045"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        for pool4 in [false, true] {
            for locked in [false, true] {
                for pay in [false, true] {
                    let into = if pool4 { "ST4-07" } else { "BT2-045" };
                    let mut g = base_game();
                    g.memory = 5;
                    g.next_iid = 30;
                    g.players[0].battle = vec![inst(1, &["ST4-03"]), inst(2, &["ST4-03"])];
                    if locked {
                        g.players[1].battle.push(inst(10, &["BT5-008"]));
                    }
                    g.players[0].hand = if pool4 {
                        vec!["BT3-103".into(), into.into()]
                    } else {
                        vec![into.into()]
                    };
                    g.players[0].deck = vec!["ST4-03".into()];
                    let mut e = Engine::new(g, &reg);
                    if pool4 {
                        let action = Action::UseOption {
                            player: 0,
                            hand_idx: 0,
                        };
                        assert!(
                            crate::legal_actions(e.committed(), &reg)
                                .expect("board query settles")
                                .contains(&action)
                        );
                        assert_eq!(e.act(action), StepResult::Idle);
                        assert!(e.committed().next_digisorption_window.is_some());
                    }
                    let action = Action::Digivolve {
                        player: 0,
                        hand_idx: 0,
                        target: 1,
                    };
                    assert!(
                        crate::legal_actions(e.committed(), &reg)
                            .expect("board query settles")
                            .contains(&action)
                    );
                    assert_eq!(e.act(action), StepResult::AwaitDecision);
                    assert!(matches!(e.decision().unwrap().kind, DecisionKind::YesNo));
                    if pay {
                        assert_eq!(
                            e.answer_choice(Answer::Bool(true)),
                            StepResult::AwaitDecision
                        );
                        assert!(matches!(
                            e.decision().unwrap().kind,
                            DecisionKind::ChooseDigimon { .. }
                        ));
                        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);
                    } else {
                        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
                    }
                    assert_eq!(e.committed().players[0].battle[1].suspended, pay);
                    assert_eq!(e.committed().memory, if pay && !locked { 5 } else { 3 });
                    assert_eq!(
                        e.committed().players[0].battle[0].stack_top().unwrap(),
                        into
                    );
                    assert_eq!(e.committed().players[0].hand, ["ST4-03"]);
                    assert!(e.committed().next_digisorption_window.is_none());
                }
            }
        }
    }

    #[test]
    fn r3_hidden_potential_cannot_buy_reduction_with_an_already_suspended_digimon() {
        let reg = Registry::new(
            ["ST4-03", "ST4-07", "BT3-103"]
                .into_iter()
                .map(|n| crate::cards::card(n).unwrap())
                .collect(),
        );
        let mut g = base_game();
        g.memory = 5;
        g.players[0].battle = vec![
            inst(1, &["ST4-03"]),
            inst(2, &["ST4-03"]),
            inst(3, &["ST4-03"]),
        ];
        g.players[0].battle[1].suspended = true;
        g.players[0].hand = vec!["BT3-103".into(), "ST4-07".into()];
        g.players[0].deck = vec!["ST4-03".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        let DecisionKind::ChooseDigimon { options, .. } = &e.decision().unwrap().kind else {
            panic!("expected suspend payment");
        };
        assert!(!options.contains(&2));
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![2])),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        assert_eq!(e.committed().memory, 5);
        assert!(e.committed().next_digisorption_window.is_none());
        assert!(e.committed().players[0].battle[1].suspended);
        assert!(
            !e.events().iter().any(
                |e| matches!(e, ClientEvent::SuspendChanged { card, .. } if card.iid == Some(2))
            )
        );
    }
}

#[cfg(test)]
mod dna_preparation_tests {
    use super::*;

    #[test]
    fn legacy_digivolved_event_does_not_invent_level_facts() {
        let old = r#"{"Digivolved":{"iid":7,"dna":false,"from_trash":false,"by_effect":false,"source_was_digimon":true}}"#;
        let event = crate::state::test_event_from_save(serde_json::from_str(old).unwrap());
        assert!(matches!(
            event,
            crate::LiveEvent::Digivolved { levels: None, .. }
        ));
        let absent = crate::LiveEvent::Digivolved {
            iid: 7,
            dna: true,
            from_trash: false,
            by_effect: false,
            levels: Some(crate::state::DigivolutionLevels {
                before: vec![Some(4), None],
                after: None,
            }),

            source_was_digimon: false,
        };
        let restored = crate::state::test_event_from_save(serde_json::to_value(&absent).unwrap());
        assert_eq!(
            restored, absent,
            "unknown levels remain absent, not zero or a guessed source"
        );
    }

    // A synthetic DNA definition accepts different source levels. This checks the receipt only;
    // it deliberately does not decide any/all for BT11-093's still-unresolved DNA comparison.
    #[test]
    fn dna_receipt_keeps_both_actual_source_levels_in_pending_events() {
        static INTO: CardDef = CardDef {
            number: "T-DNA63-FACTS",
            name: "Receipt control",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(4),
                },
                right: DnaSourceSpec {
                    color: Some(Color::Red),
                    level: Some(3),
                },
                cost: 0,
            }],
            effects: &[Effect::new(
                When::WhenDigivolving,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |_| Ok(crate::OutcomeData::Nothing),
                },
            )],
            ..CardDef::EMPTY
        };
        let printed = crate::card_registry();
        let registry = Registry::new(vec![
            &INTO,
            printed.get("ST1-03").unwrap(),
            printed.get("ST1-07").unwrap(),
        ]);
        for (from_trash, sources) in [false, true]
            .into_iter()
            .flat_map(|trash| [[1, 2], [2, 1]].map(|sources| (trash, sources)))
        {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 5;
            game.next_iid = 3;
            game.players[0].battle = vec![
                Instance::new(1, vec!["ST1-07".into()]),
                Instance::new(2, vec!["ST1-03".into()]),
            ];
            if from_trash {
                game.players[0].trash = vec![INTO.number.into()];
            } else {
                game.players[0].hand = vec![INTO.number.into()];
            }
            game.players[0].deck = vec!["ST1-03".into()];
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            let iid = if from_trash {
                sim.do_dna_digivolve_from_trash(0, 0, sources, 0, 7)
            } else {
                sim.do_dna_digivolve(0, 0, sources, 0, false, None, DecisionScope::default(), 7)
            }
            .unwrap()
            .unwrap();
            assert!(!sim.game.pending.is_empty());
            assert!(
                sim.game
                    .pending
                    .iter()
                    .all(|pending| pending.generation == 7)
            );
            let expected = crate::state::DigivolutionLevels {
                before: vec![Some(4), Some(3)],
                after: Some(5),
            };
            assert!(
                sim.game
                    .pending
                    .iter()
                    .any(|pending| matches!(&pending.event,
                crate::LiveEvent::Digivolved { iid: actual, dna: true, levels: Some(levels), .. }
                    if *actual == iid && *levels == expected))
            );
            assert_eq!(sim.game.players[0].hand, ["ST1-03"]);
            let restored: Game =
                serde_json::from_str(&serde_json::to_string(sim.game).unwrap()).unwrap();
            assert!(
                restored
                    .pending
                    .iter()
                    .all(|pending| pending.generation == 7)
            );
            assert!(
                restored
                    .pending
                    .iter()
                    .any(|pending| matches!(&pending.event,
                crate::LiveEvent::Digivolved { levels: Some(levels), .. } if *levels == expected))
            );
        }
    }

    #[test]
    fn legacy_would_event_without_source_collection_still_deserializes() {
        let event: crate::Event = crate::LiveEvent::WouldDigivolve {
            iid: 7,
            into: "ST9-05".into(),
            digimon_sources: Vec::new(),
            source_treatments: Vec::new(),
            origin: DigivolveOrigin::Hand,
            sources: vec![7],
            dna: false,
        };
        let mut json = serde_json::to_value(event).unwrap();
        let fields = json
            .get_mut("WouldDigivolve")
            .unwrap()
            .as_object_mut()
            .unwrap();
        fields.remove("sources");
        fields.remove("dna");
        let restored = crate::state::test_event_from_save(json);
        assert!(
            matches!(restored, crate::LiveEvent::WouldDigivolve { iid: 7, sources, dna: false, .. } if sources.is_empty())
        );
    }

    #[test]
    fn granted_window_applies_to_hand_and_trash_dna_before_sources_leave() {
        let registry = crate::card_registry();
        for trash in [false, true] {
            for pay in [false, true] {
                let mut game = Game::new();
                game.phase = Phase::Main;
                game.memory = 3;
                game.players[0].battle = vec![
                    Instance::new(1, vec!["BT12-022".into()]),
                    Instance::new(2, vec!["BT12-050".into()]),
                ];
                game.players[0].hand = vec!["ST4-03".into()];
                let zone = if trash {
                    ZoneId::Trash(0)
                } else {
                    ZoneId::Hand(0)
                };
                let index = if trash {
                    game.players[0].trash.push("ST9-05".into());
                    0
                } else {
                    game.players[0].hand.push("ST9-05".into());
                    1
                };
                game.next_digisorption_window = Some(DigisorptionWindow {
                    color: None,
                    from_level: None,
                    to_level: None,
                    reduce: 4,
                    source: "EX1-071".into(),
                    gate: SPIRIT_PLACE_PROMPT.text().clone(),
                    pick: SPIRIT_PLACE_PROMPT.text().clone(),
                    cost: crate::state::DigisorptionCost::TrashHandDigimonMatchingColor,
                });
                let mut pending = game.clone();
                let mut sim = crate::sim::Sim::new(&mut pending, &registry, &[]);
                assert!(sim.prepare_dna_card(0, zone, index, [1, 2], 0, 0).is_err());
                assert_eq!(
                    sim.game.memory, 3,
                    "nothing runs before the ordering choice"
                );
                assert_eq!(sim.game.players[0].battle.len(), 2);
                // Replay the actual preparation, choosing whether to pay this optional window.
                let answers = [Answer::Number(0), Answer::Number(0), Answer::Bool(pay)];
                let mut sim = crate::sim::Sim::new(&mut game, &registry, &answers);
                let prepared = sim.prepare_dna_card(0, zone, index, [1, 2], 0, 0).unwrap();
                assert_eq!(prepared.unwrap().1.cost, 0);
                assert_eq!(sim.game.memory, 5, "preparation has not paid or merged");
                assert_eq!(sim.game.players[0].battle.len(), 2);
                assert!(sim.game.next_digisorption_window.is_none());
                assert_eq!(
                    sim.game.players[0]
                        .hand
                        .iter()
                        .any(|card| card.number() == "ST4-03"),
                    !pay
                );
                assert_eq!(
                    sim.game.players[0]
                        .trash
                        .iter()
                        .any(|card| card.number() == "ST4-03"),
                    pay
                );
            }
        }
    }

    #[test]
    fn would_changed_source_cannot_switch_to_a_different_dna_requirement() {
        static INTO: CardDef = CardDef {
            number: "T-DNA-RECHECK",
            name: "DNA requirement control",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            dna: &[
                DnaReq {
                    left: DnaSourceSpec {
                        color: Some(Color::Red),
                        level: Some(4),
                    },
                    right: DnaSourceSpec {
                        color: Some(Color::Red),
                        level: Some(3),
                    },
                    cost: 3,
                },
                DnaReq {
                    left: DnaSourceSpec {
                        color: Some(Color::Red),
                        level: Some(3),
                    },
                    right: DnaSourceSpec {
                        color: Some(Color::Red),
                        level: Some(3),
                    },
                    cost: 0,
                },
            ],
            effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::DeDigivolve {
                            iid: ctx.game.test_reference(1),
                            max: 1,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let printed = crate::card_registry();
        let registry = Registry::new(vec![
            &INTO,
            printed.get("ST1-03").unwrap(),
            printed.get("ST1-07").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 8;
        game.players[0].battle = vec![
            Instance::new(1, vec!["ST1-03".into(), "ST1-07".into()]),
            Instance::new(2, vec!["ST1-03".into()]),
        ];
        game.players[0].hand = vec![INTO.number.into()];
        let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        assert!(
            sim.prepare_dna_card(0, ZoneId::Hand(0), 0, [1, 2], 3, 0)
                .unwrap()
                .is_none()
        );
        assert_eq!(sim.game.memory, 8);
        assert_eq!(sim.game.players[0].hand, vec![INTO.number.to_string()]);
        assert_eq!(sim.game.players[0].trash, vec!["ST1-07".to_string()]);
        assert_eq!(
            sim.game.players[0].battle[0].stack(),
            &["ST1-03".to_string()]
        );
        assert_eq!(
            sim.reader().dna_cost_core(0, 0, [1, 2]),
            Some(0),
            "the newly matching second requirement cannot rescue this declaration"
        );
    }
}

#[cfg(test)]
mod normal_preparation_tests {
    use super::*;

    #[test]
    fn normalized_colour_or_survives_but_a_different_same_price_condition_does_not() {
        static RED: CardDef = CardDef {
            number: "T-OR-RED",
            name: "Red source",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            ..CardDef::EMPTY
        };
        static BLUE: CardDef = CardDef {
            number: "T-OR-BLUE",
            name: "Blue source",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            traits: &[crate::TypeTrait::TEST_OTHER],
            ..CardDef::EMPTY
        };
        static PEEL: &[Effect] = &[Effect::hand_digivolution(IncomingDigivolutionBox {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![
                    crate::OpData::DeDigivolve {
                        iid: ctx.game.test_reference(1),
                        max: 1,
                    },
                ]))
            },
        })];
        static OR: CardDef = CardDef {
            number: "T-OR-INTO",
            name: "Colour OR",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            effects: PEEL,
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(4),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(4),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        static DIFFERENT: CardDef = CardDef {
            number: "T-DIFFERENT-INTO",
            name: "Different condition",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            effects: PEEL,
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(4),
                    cost: 3,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Blue],
                    level: Some(4),
                    cost: 3,
                    traits: &["Other"],
                    ..DigivolveReq::EMPTY
                },
            ],
            ..CardDef::EMPTY
        };
        static DYNAMIC_OR: CardDef = CardDef {
            number: "T-DYNAMIC-OR",
            name: "Dynamic colour OR",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            effects: PEEL,
            digivolve: OR.digivolve,
            dynamic_digivolve_cost: Some(|ctx| {
                if ctx
                    .game
                    .instance(&ctx.game.test_reference(1))
                    .is_some_and(|inst| inst.digivolution_len() > 0)
                {
                    4
                } else {
                    2
                }
            }),
            ..CardDef::EMPTY
        };
        for (into, succeeds, paid) in [
            (&OR, true, 3),
            (&DIFFERENT, false, 0),
            (&DYNAMIC_OR, true, 2),
        ] {
            let registry = Registry::new(vec![&RED, &BLUE, into]);
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.memory = 8;
            game.players[0].battle = vec![Instance::new(
                1,
                vec![BLUE.number.into(), RED.number.into()],
            )];
            game.players[0].hand = vec![into.number.into()];
            let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
            assert_eq!(sim.digivolve(0, 0, 1, false).unwrap(), succeeds);
            assert_eq!(sim.game.memory, 8 - paid);
            assert_eq!(sim.game.players[0].hand.is_empty(), succeeds);
            assert_eq!(sim.game.players[0].trash, vec![RED.number.to_string()]);
        }
    }

    #[test]
    fn failed_spirit_placement_keeps_materials_source_and_memory() {
        let registry = crate::card_registry();
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 10;
        game.players[0].battle = vec![Instance::new(1, vec!["BT2-088".into()])];
        game.players[0].hand = vec!["BT7-112".into()];
        game.players[0].trash = vec!["BT7-011".into(); 10];
        game.players[0].deck = vec!["ST1-03".into()];
        let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        sim.applying_read_root = Some(1);
        let batch = sim.begin_owned_deck_reveal(0, 1).unwrap();
        sim.applying_read_root = Some(2);
        assert!(!sim.digivolve(0, 0, 1, true).unwrap());
        assert_eq!(sim.game.memory, 10);
        assert_eq!(sim.game.players[0].hand, vec!["BT7-112".to_string()]);
        assert_eq!(sim.game.players[0].trash, vec!["BT7-011".to_string(); 10]);
        assert_eq!(
            sim.game.players[0].battle[0].stack(),
            &["BT2-088".to_string()]
        );
        assert_eq!(
            sim.owned_revealed_card(batch, 0).map(|card| card.as_str()),
            Some("ST1-03")
        );
        assert!(
            !sim.events
                .iter()
                .any(|event| matches!(event, ClientEvent::Digivolved { .. }))
        );
    }

    #[test]
    fn would_changed_source_must_still_meet_the_selected_normal_requirement() {
        static INTO: CardDef = CardDef {
            number: "T-NORMAL-RECHECK",
            name: "Normal requirement control",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            digivolve: &[DigivolveReq {
                colors: &[Color::Red],
                level: Some(4),
                cost: 3,
                traits: &[],
                trait_fragments: &[],
                name: None,
                name_exact: None,
                under_name: None,
                prints_save: false,
                source_play_cost: None,
                in_text: None,
            }],
            effects: &[Effect::hand_digivolution(IncomingDigivolutionBox {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::DeDigivolve {
                            iid: ctx.game.test_reference(1),
                            max: 1,
                        },
                    ]))
                },
            })],
            ..CardDef::EMPTY
        };
        let printed = crate::card_registry();
        let registry = Registry::new(vec![
            &INTO,
            printed.get("ST1-03").unwrap(),
            printed.get("ST1-07").unwrap(),
        ]);
        let mut game = Game::new();
        game.phase = Phase::Main;
        game.memory = 8;
        game.players[0].battle = vec![Instance::new(1, vec!["ST1-03".into(), "ST1-07".into()])];
        game.players[0].hand = vec![INTO.number.into()];
        let mut sim = crate::sim::Sim::new(&mut game, &registry, &[]);
        assert!(!sim.digivolve(0, 0, 1, false).unwrap());
        assert_eq!(sim.game.memory, 8);
        assert_eq!(sim.game.players[0].hand, vec![INTO.number.to_string()]);
        assert_eq!(
            sim.game.players[0].battle[0].stack(),
            &["ST1-03".to_string()]
        );
        assert_eq!(sim.game.players[0].trash, vec!["ST1-07".to_string()]);
    }
}

#[cfg(test)]
mod under_tamer_tests {
    use super::*;

    static COST: PromptRef = PromptRef::new(
        "Pay the under-card cost?",
        "下のカードのコストを支払う？",
        "支付下面卡片的成本？",
        "支付下方卡牌的费用？",
    );
    static AFTER_COST: PromptRef = PromptRef::new(
        "Continue after the paid under-card?",
        "支払い後の効果を続ける？",
        "繼續處理付款後的效果？",
        "继续处理付款后的效果？",
    );
    static TAIL: PromptRef = PromptRef::new(
        "Gain memory after the digivolution?",
        "進化後にメモリー+1？",
        "進化後增加記憶體？",
        "进化后增加内存值？",
    );

    fn start(ctx: &Ctx, payment: crate::DigivolvePaymentData<crate::CardIdentities>) -> RunResult {
        Ok(crate::OutcomeData::then_sequence(
            vec![crate::OpData::DigivolveFromUnderTamer {
                target: ctx.self_iid.clone().unwrap(),
                card: crate::SelectedUnderCardData::test_selected(ctx.game.test_reference(2), 1),
                payment,
            }],
            |ctx, _| {
                Ok(if ctx.pick_yesno_prompt(&TAIL)? {
                    crate::OutcomeData::Sequence(vec![crate::OpData::GainMemory {
                        player: ctx.controller,
                        delta: 1,
                    }])
                } else {
                    crate::OutcomeData::Nothing
                })
            },
        ))
    }

    const fn body(number: &'static str) -> CardDef {
        CardDef {
            number,
            name: number,
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        }
    }
    static SOURCE: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start(ctx, Payment::FULL),
            },
        )],
        ..body("UT-SOURCE")
    };
    static FREE: CardDef = CardDef {
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start(ctx, Payment::WithoutPaying),
            },
        )],
        ..body("UT-FREE")
    };
    static INTO: CardDef = CardDef {
        level: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        ..body("UT-INTO")
    };
    static FILL: CardDef = body("UT-FILL");

    fn reducer(ctx: &ActivationCtx, index: usize) -> RunResult {
        if !ctx.activation_gate(&COST)? {
            return Ok(crate::OutcomeData::Nothing);
        }
        Ok(crate::OutcomeData::paid_sequence(
            vec![crate::OpData::TrashDigivolutionAt {
                iid: ctx.game.test_reference(2),
                stack_indices: vec![index]
                    .into_iter()
                    .map(|position| {
                        crate::SelectedUnderCardData::test_selected(
                            ctx.game.test_reference(2),
                            position,
                        )
                    })
                    .collect(),
                count: None,
            }],
            |ctx, _| {
                let _ = ctx.pick_yesno_prompt(&AFTER_COST)?;
                Ok(crate::OutcomeData::Prevent(crate::PendingReplacementData {
                    cost_sequence: vec![],
                    replace: crate::ReplaceData::ReduceDigivolveCost(2),
                }))
            },
        ))
    }
    static TAMER: CardDef = CardDef {
        number: "UT-TAMER",
        name: "UT-TAMER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| reducer(ctx, 0),
            },
        )],
        ..CardDef::EMPTY
    };
    static CONSUMER: CardDef = CardDef {
        number: "UT-CONSUMER",
        name: "UT-CONSUMER",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| reducer(ctx, 1),
            },
        )],
        ..CardDef::EMPTY
    };

    fn board(source: &CardDef, tamer: &CardDef, first: &CardDef) -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 10;
        g.players[0].battle = vec![
            Instance::new(1, vec![source.number.into()]),
            Instance::new(
                2,
                vec![first.number.into(), INTO.number.into(), tamer.number.into()],
            ),
        ];
        g.players[0].deck = vec![FILL.number.into(); 3];
        g
    }

    fn restore_invalid(e: &Engine<'_>, reg: &Registry) -> Continuation {
        let snapshot: Continuation =
            serde_json::from_str(&serde_json::to_string(&e.snapshot()).unwrap()).unwrap();
        let mut restored = Engine::restore(snapshot, reg);
        let before = serde_json::to_value(restored.game()).unwrap();
        let prompt = restored.decision().cloned();
        assert_eq!(
            restored.answer_choice(Answer::Iids(vec![999])),
            StepResult::AwaitDecision
        );
        assert_eq!(restored.decision(), prompt.as_ref());
        assert_eq!(serde_json::to_value(restored.game()).unwrap(), before);
        restored.snapshot()
    }

    #[test]
    fn would_pause_tracks_shifted_copy_and_payment_does_not_lock_parent_may() {
        let reg = Registry::new(vec![&SOURCE, &FREE, &INTO, &FILL, &TAMER]);
        for (source, free) in [(&SOURCE, false), (&FREE, true)] {
            let mut e = Engine::new(board(source, &TAMER, &FILL), &reg);
            assert_eq!(
                e.act(Action::ActivateMain { iid: 1 }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(COST.text())
            );
            assert_eq!(e.game().players[0].battle[1].stack().len(), 3);
            assert_eq!(e.game().memory, 6);
            e = Engine::restore(restore_invalid(&e, &reg), &reg);
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(AFTER_COST.text())
            );
            assert_eq!(e.game().players[0].trash, [FILL.number]);
            assert_eq!(
                e.game().players[0].battle[1].stack(),
                [INTO.number, TAMER.number]
            );
            assert_eq!(e.game().memory, 6);
            e = Engine::restore(restore_invalid(&e, &reg), &reg);
            assert_eq!(
                e.answer_choice(Answer::Bool(true)),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.label.as_ref(),
                Some(TAIL.text())
            );
            assert_eq!(e.game().memory, if free { 6 } else { 4 });
            assert_eq!(
                e.game().players[0].battle[0].stack(),
                [source.number, INTO.number]
            );
            assert_eq!(e.game().players[0].battle[1].stack(), [TAMER.number]);
            assert_eq!(e.game().players[0].hand, [FILL.number]);
            assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
            assert_eq!(e.committed().players[0].trash, [FILL.number]);
            assert_eq!(e.committed().memory, if free { 6 } else { 4 });
        }
    }

    #[test]
    fn original_requirement_cannot_switch_after_would_changes_the_source_top() {
        static RED: CardDef = CardDef {
            colors: &[Color::Red],
            ..body("UT-RED")
        };
        static PEELED: CardDef = CardDef {
            level: CardNumber::new(4),
            effects: SOURCE.effects,
            ..body("UT-SOURCE")
        };
        static INITIAL: CardDef = CardDef {
            digivolve: &[
                DigivolveReq {
                    colors: &[Color::Purple],
                    level: Some(4),
                    cost: 4,
                    ..DigivolveReq::EMPTY
                },
                DigivolveReq {
                    colors: &[Color::Red],
                    level: Some(3),
                    cost: 2,
                    ..DigivolveReq::EMPTY
                },
            ],
            level: CardNumber::new(4),
            ..body("UT-INTO")
        };
        static PEELER: CardDef = CardDef {
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 1,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::DeDigivolve {
                                iid: ctx.game.test_reference(1),
                                max: 1,
                            },
                        ]))
                    },
                },
            )],
            number: "UT-TAMER",
            name: "UT-TAMER",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&PEELED, &RED, &INITIAL, &FILL, &PEELER]);
        let mut game = board(&PEELED, &PEELER, &FILL);
        game.players[0].battle[0]
            .stack_mut()
            .insert(0, RED.number.into());
        let mut e = Engine::new(game, &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(TAIL.text())
        );
        assert_eq!(e.game().players[0].battle[0].stack(), [RED.number]);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        assert_eq!(e.committed().memory, 6);
        assert_eq!(
            e.committed().players[0].battle[1].stack(),
            [FILL.number, INTO.number, TAMER.number]
        );
        assert!(e.committed().players[0].hand.is_empty());
    }

    #[test]
    fn real_tagiru_preserves_incoming_until_would_and_prices_after_actual_placement() {
        let registry = Registry::new(crate::cards::all_cards());
        for pay in [false, true] {
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn = 0;
            game.turn_count = 4;
            game.memory = 6;
            game.next_iid = 10;
            game.players[0].hand = vec!["BT12-109".into()];
            game.players[0].battle = vec![
                Instance::new(1, vec!["BT12-074".into()]),
                Instance::new(
                    2,
                    vec!["ST1-03".into(), "BT12-077".into(), "BT12-096".into()],
                ),
            ];
            game.players[0].deck = vec!["ST1-03".into(); 3];
            let mut e = Engine::new(game, &registry);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Iids(vec![1])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.answer_choice(Answer::Indices(vec![0])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                e.decision().unwrap().prompt.intent,
                PickIntent::DigivolveCost
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseMode { .. }
            ));
            assert_eq!(
                e.answer_choice(Answer::Number(0)),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::YesNo | DecisionKind::Optional { .. }
            ));
            assert_eq!(
                e.decision().unwrap().prompt.source.as_deref(),
                Some("BT12-096")
            );
            assert_eq!(e.game().memory, 6);
            assert_eq!(
                e.game().players[0].battle[1].stack(),
                ["ST1-03", "BT12-077", "BT12-096"]
            );
            e = Engine::restore(restore_invalid(&e, &registry), &registry);
            let mut result = if pay {
                assert_eq!(
                    e.answer_choice(Answer::Bool(true)),
                    StepResult::AwaitDecision
                );
                assert!(
                    e.game().players[0].battle[1].suspended,
                    "the first payment settles before choosing the placement"
                );
                let DecisionKind::ChooseMaterials { locations, .. } =
                    e.decision().unwrap().kind.selection_kind()
                else {
                    panic!("the stored source and receiving Digimon share one cost choice");
                };
                let source = locations
                    .iter()
                    .position(|location| {
                        location.as_ref().is_some_and(|location| {
                            location.iid == 2 && location.position == Some(0)
                        })
                    })
                    .unwrap();
                let target = locations
                    .iter()
                    .position(|location| {
                        location.as_ref().is_some_and(|location| {
                            location.iid == 1 && location.position.is_none()
                        })
                    })
                    .unwrap();
                e.answer_choice(Answer::Indices(vec![source, target]))
            } else {
                e.answer_choice(Answer::Bool(false))
            };
            // The incoming card's subsequent On Digivolving effect remains optional.
            for _ in 0..5 {
                if result != StepResult::AwaitDecision {
                    break;
                }
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::YesNo | DecisionKind::Optional { .. }
                ));
                result = e.answer_choice(Answer::Bool(false));
            }
            assert_eq!(result, StepResult::Idle);
            let game = e.committed();
            assert_eq!(game.memory, if pay { 5 } else { 4 });
            assert_eq!(game.players[0].battle[1].suspended, pay);
            assert_eq!(
                game.players[0].battle[0].stack_top().map(String::as_str),
                Some("BT12-077")
            );
            assert_eq!(
                game.players[0].battle[0].stack().len(),
                if pay { 3 } else { 2 }
            );
            assert_eq!(
                game.players[0].battle[1].stack().len(),
                if pay { 1 } else { 2 }
            );
            assert_eq!(game.players[0].deck.len(), 2);
            assert_eq!(game.players[0].hand, ["ST1-03"]);
        }
    }

    #[test]
    fn consumed_incoming_copy_aborts_without_rebinding_but_keeps_paid_cost_and_tail() {
        let reg = Registry::new(vec![&SOURCE, &INTO, &FILL, &CONSUMER]);
        let mut e = Engine::new(board(&SOURCE, &CONSUMER, &INTO), &reg);
        assert_eq!(
            e.act(Action::ActivateMain { iid: 1 }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(COST.text())
        );
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(AFTER_COST.text())
        );
        e = Engine::restore(restore_invalid(&e, &reg), &reg);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(TAIL.text())
        );
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let g = e.committed();
        assert_eq!(g.memory, 6);
        assert_eq!(g.players[0].trash, [INTO.number]);
        assert_eq!(g.players[0].battle[0].stack(), [SOURCE.number]);
        assert_eq!(
            g.players[0].battle[1].stack(),
            [INTO.number, CONSUMER.number]
        );
        assert!(g.players[0].hand.is_empty());
        assert_eq!(g.players[0].deck.len(), 3);
    }
}

impl Reader<'_> {
    /// A3 §16-26 ＜Blast Digivolve＞ source eligibility — delegates to the single shared
    /// `crate::sim::blast_digivolve_sources` (so `Sim` and `Ctx` never drift).
    pub(super) fn blast_digivolve_sources(&self, player: Pid, into: &str) -> Vec<Iid> {
        crate::sim::blast_digivolve_sources(self.board, self.registry, player, into)
    }
}

impl Reader<'_> {
    pub(in crate::internals) fn digisorption_opponent_available(&self, player: Pid) -> bool {
        !self.digisorption_permissions(player).is_empty()
    }

    fn digisorption_permissions(&self, player: Pid) -> Vec<Responder> {
        if self.game.turn != player {
            return Vec::new();
        }
        self.game
            .players
            .get(player)
            .into_iter()
            .flat_map(|owner| owner.battle.iter())
            .flat_map(|inst| self.held_effect_boxes(inst.iid, When::WouldSuspendForDigisorption))
            .collect()
    }
}

impl Sim<'_> {
    pub(super) fn suspend_for_digisorption(
        &mut self,
        iid: Iid,
        source: Option<EffectSource<'_>>,
        controller: Pid,
        generation: u32,
    ) -> Result<OpReport, NeedDecision> {
        let Some((owner, _)) = self.find_instance(iid) else {
            self.refuse(Some(iid), FailReason::Gone);
            return Ok(OpReport::Failed);
        };
        if owner != controller {
            if !source
                .and_then(|source| self.registry.get(source.card))
                .is_some_and(crate::has_digisorption)
            {
                self.refuse(Some(iid), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            }
            let providers =
                self.read_query(|reader| reader.digisorption_permissions(controller))?;
            let Some(first) = providers.first() else {
                self.refuse(Some(iid), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            };
            let candidates: Vec<_> = providers.iter().filter_map(|r| r.iid).collect();
            let Some(chosen) = self.choose_required_labeled(
                controller,
                candidates,
                &first.source,
                &DIGISORPTION_PERMISSION_PICK,
            )?
            else {
                self.refuse(Some(iid), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            };
            let Some(responder) = providers.iter().find(|r| r.iid == Some(chosen)) else {
                self.refuse(Some(iid), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            };
            let Some(effect) = self.resolve(&responder.source, responder.effect_idx) else {
                self.refuse(Some(iid), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            };
            let site = RunSite::new(
                effect,
                responder.iid,
                Some(responder.source.clone()),
                controller,
                Event::WouldSuspendForDigisorption {
                    player: controller,
                    iid,
                },
            );
            let permitted = self.apply_in_run(&site, |sim| {
                let (outcome, _) = sim.run_activated_at(
                    &site,
                    None,
                    Activation::Responder {
                        source: &responder.source,
                        index: responder.effect_idx,
                        origin: responder.origin.clone(),
                    },
                    EffectSource::effect(&responder.source, BoxIdx::Effect(responder.effect_idx))
                        .acting_as(site.self_iid, None),
                )?;
                let Some(crate::PendingReplacement {
                    cost_sequence,
                    replace: Replace::PermitOpponentDigisorption,
                }) = outcome
                    .terminal()
                    .accept(sim, ReplacementWindow::Digisorption)
                else {
                    return Ok(false);
                };

                #[cfg(test)]
                crate::trace::record(
                    "RPL",
                    Some(&format!("{}#{}", responder.source, responder.effect_idx)),
                    &Replace::PermitOpponentDigisorption,
                );
                Ok(sim
                    .apply_effect_ops(
                        cost_sequence,
                        &responder.source,
                        BoxIdx::Effect(responder.effect_idx),
                        responder.iid,
                        controller,
                        generation,
                    )?
                    .cost_paid())
            })?;
            if !permitted {
                self.refuse(Some(iid), FailReason::NotEligible);
                return Ok(OpReport::Failed);
            }
        }
        // The incoming card still performs the suspension; permission is not its provenance.
        self.apply_op(Op::Suspend { iid }, source, controller, generation)
    }
}

use crate::decision::prompt::catalog::engine_sim_digivolve::DIGISORPTION_PERMISSION_PICK;

pub(in crate::internals) struct EvolutionArrival(Pid, FieldZone, Instance);
impl EvolutionArrival {
    pub(in crate::internals) fn into_parts(self) -> (Pid, FieldZone, Instance) {
        (self.0, self.1, self.2)
    }
}

#[cfg(test)]
mod origin_tests {
    use super::*;

    fn game(source: &str) -> Game {
        let mut game = Game::new();
        game.turn = 0;
        game.phase = Phase::Main;
        game.turn_count = 4;
        game.memory = 10;
        game.next_iid = 50;
        game.players[0]
            .battle
            .push(Instance::new(1, vec![source.into()]));
        game.players[0].deck = vec!["BT3-079".into(); 3];
        game
    }

    #[test]
    fn real_opponent_surcharge_only_prices_digimon_evolution_routes() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_ex3_016::CARD,
            &card_bt3_079::CARD,
            &card_bt7_085::CARD,
            &card_bt18_011::CARD,
            &card_bt4_011::CARD,
        ]);
        for (into, min, max) in [("BT18-011", 2, 3), ("BT4-011", 3, 3)] {
            let mut game = game("BT7-085");
            game.memory = 6;
            game.players[0].deck = vec!["BT3-079".into()];
            game.players[0].hand = vec![into.into()];
            game.players[1]
                .battle
                .push(Instance::new(2, vec!["EX3-016".into(), "BT3-079".into()]));
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                Reader::new(&game, &registry).action_cost(&action),
                Some(ActionCost { min, max }),
                "{into}"
            );
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(action);
            let result = if into == "BT18-011" {
                assert_eq!(result, StepResult::AwaitDecision);
                engine.answer_choice(Answer::Number(0))
            } else {
                result
            };
            assert_eq!(result, StepResult::Idle);
            assert_eq!(engine.committed().memory, 6 - min, "{into}");
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(into)
            );
        }
    }

    fn real_delay_before_tamer_evolution(into: &str) -> (Game, Registry) {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_st12_15::CARD,
            &card_bt7_085::CARD,
            &card_bt18_011::CARD,
            &card_bt4_011::CARD,
            &card_bt3_079::CARD,
        ]);
        let mut game = game("BT7-085");
        game.memory = 6;
        game.players[0].deck = vec!["BT3-079".into()];
        game.players[0].hand = vec![into.into()];
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["ST12-15".into()]).with_effect_placement());
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::ActivateMain { iid: 2 }),
            StepResult::AwaitDecision
        );
        assert_eq!(engine.answer_choice(Answer::Bool(true)), StepResult::Idle);
        assert_eq!(engine.committed().next_digivolve_discount, 1);
        assert!(
            engine.committed().players[0]
                .trash
                .iter()
                .any(|card| card == "ST12-15")
        );
        (engine.committed().clone(), registry)
    }

    #[test]
    fn real_delay_prices_ordinary_tamer_and_treated_digimon_routes_separately() {
        for (into, min, max) in [("BT18-011", 2, 3), ("BT4-011", 1, 1)] {
            let (game, registry) = real_delay_before_tamer_evolution(into);
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                Reader::new(&game, &registry).action_cost(&action),
                Some(ActionCost { min, max }),
                "{into}"
            );
        }
    }

    #[test]
    fn real_delay_survives_ordinary_tamer_evolution_but_is_used_by_treated_digimon() {
        for (into, cost, remaining) in [("BT18-011", 2, 1), ("BT4-011", 1, 0)] {
            let (game, registry) = real_delay_before_tamer_evolution(into);
            let mut engine = Engine::new(game, &registry);
            let result = engine.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let result = if into == "BT18-011" {
                assert_eq!(result, StepResult::AwaitDecision);
                assert_eq!(engine.decision().unwrap().prompt.minimum_cost_option, None);
                engine.answer_choice(Answer::Number(0))
            } else {
                result
            };
            assert_eq!(result, StepResult::Idle);
            assert_eq!(
                engine.committed().players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(into)
            );
            assert_eq!(engine.committed().memory, 6 - cost, "{into}");
            assert_eq!(
                engine.committed().next_digivolve_discount,
                remaining,
                "{into}"
            );
        }
    }

    #[test]
    fn real_jp_discount_applies_to_ordinary_and_treated_tamer_routes() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_bt7_089::CARD,
            &card_bt7_046::CARD,
            &card_bt18_048::CARD,
            &card_bt3_079::CARD,
        ]);
        for (into, cost) in [("BT18-048", 2), ("BT7-046", 1)] {
            let mut game = game("BT7-089");
            game.players[0].deck = vec!["BT3-079".into()];
            game.players[0].hand = vec![into.into()];
            let action = Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            };
            assert_eq!(
                Reader::new(&game, &registry).action_cost(&action),
                Some(ActionCost {
                    min: cost,
                    max: cost
                })
            );
            let mut engine = Engine::new(game, &registry);
            assert_eq!(engine.act(action), StepResult::Idle);
            assert_eq!(engine.committed().memory, 10 - cost, "{into}");
        }
    }

    #[test]
    fn real_smashed_potatoes_matches_selected_source_type_color_and_level() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_bt1_109::CARD,
            &card_bt7_085::CARD,
            &card_bt7_089::CARD,
            &card_bt1_082::CARD,
            &card_bt3_079::CARD,
        ]);
        let mut game = game("BT7-085");
        game.players[0]
            .battle
            .push(Instance::new(2, vec!["BT7-089".into()]));
        game.players[0].hand = vec!["BT1-109".into()];
        let mut engine = Engine::new(game, &registry);
        assert_eq!(
            engine.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert!(engine.committed().next_digivolve_discount_cond.is_some());
        let reader = Reader::new(engine.committed(), &registry);
        let ordinary =
            reader.digivolve_price(0, DigivolveOrigin::Hand, &[1], &[], &card_bt1_082::CARD, 7);
        assert_eq!(ordinary.cost, 7);
        assert!(!ordinary.burns_cond_one_shot);
        for (card_type, color, level, matches) in [
            (CardType::Digimon, Color::Green, 5, true),
            (CardType::Digimon, Color::Green, 3, false),
            (CardType::Digimon, Color::Red, 5, false),
            (CardType::Tamer, Color::Green, 5, false),
        ] {
            let treatment = [DigivolveSourceTreatment {
                iid: 1,
                card_type,
                level,
                colors: Some(vec![color]),
            }];
            let price = reader.digivolve_price(
                0,
                DigivolveOrigin::Hand,
                &[1],
                &treatment,
                &card_bt1_082::CARD,
                7,
            );
            assert_eq!(price.cost, if matches { 3 } else { 7 });
            assert_eq!(price.burns_cond_one_shot, matches);
        }
    }

    #[test]
    fn digimon_subject_source_mods_do_not_apply_to_an_ordinary_tamer() {
        use crate::cards::*;
        // Minimal inherited-box fixture: the card pool currently has only top-box static mods.
        static UNDER: CardDef = CardDef {
            number: "PRICE-SUBJECT-UNDER",
            card_type: CardType::Digimon,
            digivolve_cost_mods: &[DigivolveCostMod {
                subject: DigivolveCostSubject::Digimon,
                origin: None,
                active_at: ActiveAt::Inherited,
                turn: TurnScope::YourTurn,
                delta: 1,
                applies: |_| true,
            }],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&UNDER, &card_bt7_085::CARD, &card_bt4_011::CARD]);
        let mut game = game("BT7-085");
        *game.players[0].battle[0].stack_mut() = vec![UNDER.number.into(), "BT7-085".into()];
        let reader = Reader::new(&game, &registry);
        let into = &card_bt4_011::CARD;
        assert_eq!(
            reader
                .digivolve_price(0, DigivolveOrigin::Hand, &[1], &[], into, 2)
                .cost,
            2
        );
        let treatment = [DigivolveSourceTreatment {
            iid: 1,
            card_type: CardType::Digimon,
            level: 3,
            colors: None,
        }];
        assert_eq!(
            reader
                .digivolve_price(0, DigivolveOrigin::Hand, &[1], &treatment, into, 2)
                .cost,
            1
        );
    }

    #[test]
    fn real_source_destination_restrictions_keep_their_turn_and_zone_scope() {
        use crate::cards::*;
        let restricted = [
            (&card_bt15_031::CARD, TurnScope::YourTurn),
            (&card_bt15_052::CARD, TurnScope::YourTurn),
            (&card_bt15_066::CARD, TurnScope::YourTurn),
            (&card_bt15_079::CARD, TurnScope::YourTurn),
            (&card_ex10_012::CARD, TurnScope::Always),
            (&card_ex10_020::CARD, TurnScope::Always),
            (&card_ex10_035::CARD, TurnScope::Always),
            (&card_ex10_057::CARD, TurnScope::Always),
            (&card_bt4_115::CARD, TurnScope::Always),
        ];
        for (source, turn) in restricted {
            let accepted = if source.number == "BT4-115" {
                &card_bt7_111::CARD
            } else {
                &card_bt15_102::CARD
            };
            let registry = Registry::new(vec![source, &card_bt13_033::CARD, accepted]);
            for own_turn in [true, false] {
                for breeding in [true, false] {
                    let mut game = game(source.number);
                    game.turn = usize::from(!own_turn);
                    if breeding {
                        game.players[0].breeding = std::mem::take(&mut game.players[0].battle);
                    }
                    let allowed = Reader::new(&game, &registry)
                        .digivolve_destination_allowed(1, &card_bt13_033::CARD);
                    assert!(
                        Reader::new(&game, &registry).digivolve_destination_allowed(1, accepted)
                    );
                    assert_eq!(
                        allowed,
                        breeding || (turn == TurnScope::YourTurn && !own_turn),
                        "{} own_turn={own_turn} breeding={breeding}",
                        source.number
                    );
                }
            }
        }
    }

    #[test]
    fn real_dark_master_effect_evolution_respects_turn_from_hand_and_trash() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_bt15_031::CARD,
            &card_bt13_033::CARD,
            &card_bt3_079::CARD,
        ]);
        for own_turn in [true, false] {
            for zone in [CardZone::Hand, CardZone::Trash] {
                for requirements in [RequirementMode::RESPECT, RequirementMode::IGNORE_ALL] {
                    let mut game = game("BT15-031");
                    game.turn = usize::from(!own_turn);
                    if zone == CardZone::Hand {
                        game.players[0].hand = vec!["BT13-033".into()];
                    } else {
                        game.players[0].trash = vec!["BT13-033".into()];
                    }
                    let mut sim = Sim::new(&mut game, &registry, &[]);
                    let candidates = sim
                        .read_query(|reader| {
                            reader.effect_digivolve_candidates(
                                0,
                                1,
                                zone,
                                &requirements,
                                LineScope::PrintedRequirements,
                                None,
                                true,
                                &|_| true,
                            )
                        })
                        .unwrap();
                    assert_eq!(!candidates.is_empty(), !own_turn);
                    let op = if zone == CardZone::Hand {
                        crate::OpData::EffectDigivolveFromHand {
                            controller: 0,
                            target: 1,
                            hand_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements,
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }
                    } else {
                        crate::OpData::EffectDigivolveFromTrash {
                            controller: 0,
                            target: 1,
                            trash_index: 0,
                            payment: Payment::WithoutPaying,
                            requirements,
                            lines: LineScope::PrintedRequirements,
                            line_cost_cap: None,
                        }
                    };
                    let applied = sim.apply_sequence(vec![op], None, 0, 0).unwrap();
                    assert_eq!(applied.took_effect(0), !own_turn);
                    assert_eq!(
                        sim.game.players[0].battle[0]
                            .stack_top()
                            .map(String::as_str),
                        Some(if own_turn { "BT15-031" } else { "BT13-033" })
                    );
                }
            }
        }
    }

    #[test]
    fn real_dark_master_destination_restrictions_cover_both_dna_sources() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_bt15_031::CARD,
            &card_bt15_052::CARD,
            &card_ex3_074::CARD,
        ]);
        for own_turn in [true, false] {
            let mut game = game("BT15-031");
            game.turn = usize::from(!own_turn);
            game.players[0]
                .battle
                .push(Instance::new(2, vec!["BT15-052".into()]));
            let reader = Reader::new(&game, &registry);
            for sources in [[1, 2], [2, 1]] {
                assert_eq!(
                    reader
                        .dna_requirement(
                            0,
                            &card_ex3_074::CARD,
                            DigivolveOrigin::Hand,
                            sources,
                            None
                        )
                        .is_some(),
                    !own_turn
                );
            }
        }
    }

    #[test]
    fn source_destination_restriction_also_gates_burst_and_app_fusion() {
        use crate::cards::card_bt15_031;
        static INTO: CardDef = CardDef {
            number: "T-EVOLUTION-RESTRICT-INTO",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(7),
            burst: Some(BurstReq {
                from_name: "メタルシードラモン",
                return_tamer: "Source Tamer",
                cost: 0,
            }),
            app_fusion: &[AppFusionReq {
                from_name: "メタルシードラモン",
                link_card: "Source Link",
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        static LINK: CardDef = CardDef {
            number: "T-EVOLUTION-RESTRICT-LINK",
            name: "Source Link",
            card_type: CardType::Digimon,
            ..CardDef::EMPTY
        };
        static TAMER: CardDef = CardDef {
            number: "T-EVOLUTION-RESTRICT-TAMER",
            name: "Source Tamer",
            card_type: CardType::Tamer,
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![&card_bt15_031::CARD, &INTO, &LINK, &TAMER]);
        for own_turn in [true, false] {
            let mut game = game("BT15-031");
            game.turn = usize::from(!own_turn);
            game.players[0].battle[0].links = vec![LINK.number.into()];
            game.players[0]
                .battle
                .push(Instance::new(2, vec![TAMER.number.into()]));
            let reader = Reader::new(&game, &registry);
            assert_eq!(
                reader
                    .burst_requirement_cost(0, &INTO.number.into(), 1, 2)
                    .is_some(),
                !own_turn
            );
            assert_eq!(
                reader
                    .app_fusion_requirement_cost(0, &INTO, 1, 1, 0, 0)
                    .is_some(),
                !own_turn
            );
        }
    }

    #[test]
    fn real_source_discounts_respect_the_incoming_origin() {
        use crate::cards::*;
        let cases = [
            (&card_st13_04::CARD, &card_st13_05::CARD, 3, 1, true),
            (&card_ex1_052::CARD, &card_bt3_074::CARD, 3, 1, true),
            (&card_ex1_061::CARD, &card_bt2_079::CARD, 4, 1, true),
            (&card_ex2_033::CARD, &card_ex2_036::CARD, 3, 1, true),
            (&card_st10_04::CARD, &card_st10_05::CARD, 3, 2, false),
        ];
        for (source, into, base, discount, hand_only) in cases {
            let registry = Registry::new(vec![source, into, &card_bt3_079::CARD]);
            for origin in [DigivolveOrigin::Hand, DigivolveOrigin::Trash] {
                let mut game = game(source.number);
                let expected = base
                    - if !hand_only || origin == DigivolveOrigin::Hand {
                        discount
                    } else {
                        0
                    };
                let op = if origin == DigivolveOrigin::Hand {
                    game.players[0].hand = vec![into.number.into()];
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else {
                    game.players[0].trash = vec![into.number.into()];
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: 1,
                        trash_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                };
                let reader = Reader::new(&game, &registry);
                assert_eq!(
                    reader
                        .digivolve_price(0, origin, &[1], &[], into, base)
                        .cost,
                    expected
                );
                if origin == DigivolveOrigin::Hand {
                    assert_eq!(
                        reader.digivolve_line_costs(0, 0, 1, LineQuery::PLAIN)[0].cost,
                        expected,
                        "normal preview agrees for {}",
                        source.number
                    );
                }
                let mut sim = Sim::new(&mut game, &registry, &[]);
                let applied = sim
                    .apply_sequence(vec![op], None, 0, 0)
                    .expect("no optional costs");
                assert!(applied.took_effect(0), "{} from {origin:?}", source.number);
                assert_eq!(
                    sim.game.memory,
                    10 - expected,
                    "{} from {origin:?}",
                    source.number
                );
                assert_eq!(
                    sim.game.players[0].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(into.number)
                );
            }
            for origin in [
                DigivolveOrigin::Revealed,
                DigivolveOrigin::Security,
                DigivolveOrigin::UnderTamer,
            ] {
                let game = game(source.number);
                assert_eq!(
                    Reader::new(&game, &registry)
                        .digivolve_price(0, origin, &[1], &[], into, base)
                        .cost,
                    base - if hand_only { 0 } else { discount }
                );
            }
        }
    }

    static SOURCE_OBSERVER: CardDef = CardDef {
        number: "T-S438-OBSERVER",
        name: "Source observer",
        card_type: CardType::Tamer,
        effects: &[Effect::new(
            When::WouldDigivolve,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let crate::LiveEvent::WouldDigivolve { origin, into, .. } = &ctx.event else {
                        unreachable!()
                    };
                    assert_eq!(*origin, DigivolveOrigin::Hand);
                    assert_eq!(ctx.digivolving_sources(), vec![ctx.game.test_reference(1)]);
                    let expected = if into == "BT18-011" {
                        vec![]
                    } else {
                        vec![ctx.game.test_reference(1)]
                    };
                    assert_eq!(
                        ctx.digivolving_digimon_sources(),
                        expected,
                        "selected route for {into}"
                    );
                    let level = match into.as_str() {
                        "BT4-011" => Some(3),
                        "BT7-016" => Some(5),
                        _ => None,
                    };
                    assert_eq!(
                        ctx.digivolving_source_level(&ctx.game.test_reference(1))
                            .raw(),
                        level
                    );
                    assert_eq!(
                        ctx.digivolving_source_colors(&ctx.game.test_reference(1)),
                        vec![Color::Red]
                    );
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::GainMemory {
                            player: ctx.controller,
                            delta: 1,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn would_event_uses_the_chosen_spirit_or_treated_source_type() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &SOURCE_OBSERVER,
            &card_bt7_085::CARD,
            &card_bt4_011::CARD,
            &card_bt18_011::CARD,
            &card_bt7_016::CARD,
            &card_bt3_079::CARD,
        ]);
        for (into, cost, treated) in [
            ("BT4-011", 2, false),
            ("BT18-011", 2, false),
            ("BT7-016", 4, true),
        ] {
            let mut game = game("BT7-085");
            game.memory = 6;
            game.players[0]
                .battle
                .push(Instance::new(2, vec![SOURCE_OBSERVER.number.into()]));
            game.players[0].hand = vec![into.into()];
            let op = crate::OpData::EffectDigivolveFromHand {
                controller: 0,
                target: 1,
                hand_index: 0,
                payment: Payment::FULL,
                requirements: if treated {
                    RequirementMode::source_treated_as(SourceAs {
                        card_type: CardType::Digimon,
                        colors: &[Color::Red],
                        level: 5,
                    })
                } else {
                    RequirementMode::RESPECT
                },
                lines: if treated {
                    LineScope::PrintedRequirements
                } else {
                    LineScope::StandardActionRoutes
                },
                line_cost_cap: None,
            };
            let answers = if into == "BT18-011" {
                vec![Answer::Number(0)]
            } else {
                vec![]
            };
            let mut sim = Sim::new(&mut game, &registry, &answers);
            let applied = sim
                .apply_sequence(vec![op], None, 0, 0)
                .expect("selected route and mandatory observer");
            assert!(applied.took_effect(0));
            assert_eq!(
                sim.game.memory,
                7 - cost,
                "the field observer ran for {into}"
            );
        }
    }

    // A cost-bearing observer isolates the Would window while real cards supply the routes.
    static SPIRIT_COST_OBSERVER: CardDef = CardDef {
        number: "T-EVOLUTION-SPIRIT-COST",
        card_type: CardType::Tamer,
        effects: &[Effect::staged(
            When::WouldDigivolve,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &EffectStage::If {
                    condition: |ctx, _| !ctx.digivolving_digimon_sources().is_empty(),
                    then: &EffectStage::By(CostClause {
                        clause: CostClauseId::By(0),
                        offer: CostOffer::Optional(
                            &crate::decision::prompt::catalog::bt5_092::SUSPEND_GATE,
                        ),
                        payment: CostPlan::One(CostPart::SuspendSelf),
                        benefit: &EffectStage::Replace(|_, _| {
                            crate::ReplaceData::ReduceDigivolveCost(1)
                        }),
                    }),
                },
            },
        )],
        ..CardDef::EMPTY
    };

    #[test]
    fn waived_spirit_uses_selected_type_and_still_pays_optional_effect_cost() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &SPIRIT_COST_OBSERVER,
            &card_bt7_085::CARD,
            &card_bt4_011::CARD,
            &card_bt18_011::CARD,
            &card_bt3_079::CARD,
        ]);
        for (into, treated) in [("BT4-011", true), ("BT18-011", false)] {
            let mut game = game("BT7-085");
            game.memory = 6;
            game.players[0]
                .battle
                .push(Instance::new(2, vec![SPIRIT_COST_OBSERVER.number.into()]));
            game.players[0].hand = vec![into.into()];
            let answers = if treated {
                vec![Answer::Optional(Some(Box::new(Answer::Bool(true))))]
            } else {
                vec![Answer::Number(0)]
            };
            let mut sim = Sim::new(&mut game, &registry, &answers);
            assert!(sim.spirit_evolve_by_effect(0, 1, 0, 0).unwrap());
            assert_eq!(sim.game.memory, 6, "memory remains waived");
            assert_eq!(sim.game.players[0].battle[1].suspended, treated);
            assert_eq!(
                sim.game.players[0].battle[0]
                    .stack_top()
                    .map(String::as_str),
                Some(into)
            );
        }
    }

    #[test]
    fn waived_spirit_rechecks_destination_restrictions_after_would() {
        use crate::cards::*;
        static STOP: CardDef = CardDef {
            number: "T-EVOLUTION-SPIRIT-STOP",
            card_type: CardType::Tamer,
            effects: &[Effect::new(
                When::WouldDigivolve,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            crate::OpData::Restrict {
                                iid: ctx.game.test_reference(1),
                                restriction: Restriction::DigivolveToLevel(4),
                                duration: crate::DurationData::Permanent,
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let registry = Registry::new(vec![
            &STOP,
            &card_bt7_085::CARD,
            &card_bt4_011::CARD,
            &card_bt3_079::CARD,
        ]);
        let mut game = game("BT7-085");
        game.players[0]
            .battle
            .push(Instance::new(2, vec![STOP.number.into()]));
        game.players[0].hand = vec!["BT4-011".into()];
        let mut sim = Sim::new(&mut game, &registry, &[]);
        assert!(!sim.spirit_evolve_by_effect(0, 1, 0, 0).unwrap());
        assert_eq!(sim.game.memory, 10);
        assert_eq!(sim.game.players[0].hand, ["BT4-011"]);
        assert_eq!(sim.game.players[0].battle[0].stack(), ["BT7-085"]);
    }

    #[test]
    fn real_nokia_reducer_is_hand_only_and_runs_on_your_turn() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_bt5_092::CARD,
            &card_bt1_010::CARD,
            &card_bt1_015::CARD,
        ]);
        for origin in [DigivolveOrigin::Hand, DigivolveOrigin::Trash] {
            for own_turn in [true, false] {
                let mut game = game("BT1-010");
                game.turn = if own_turn { 0 } else { 1 };
                game.players[0]
                    .battle
                    .push(Instance::new(2, vec!["BT5-092".into()]));
                let answers = [Answer::Optional(Some(Box::new(Answer::Bool(true))))];
                let mut sim = Sim::new(&mut game, &registry, &answers);
                let reduction = sim
                    .poll_would_digivolve(0, 1, &"BT1-015".into(), origin, None, 0)
                    .unwrap();
                let expected = i32::from(own_turn && origin == DigivolveOrigin::Hand);
                assert_eq!(reduction, expected);
                assert_eq!(sim.game.players[0].battle[1].suspended, expected == 1);
            }
        }
    }

    #[test]
    fn real_incoming_reducers_keep_their_printed_origin_constraints() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_bt1_084::CARD,
            &card_bt10_086::CARD,
            &card_bt9_109::CARD,
            &card_bt7_011::CARD,
            &card_bt7_014::CARD,
            &card_bt7_085::CARD,
            &card_bt3_079::CARD,
        ]);
        for (under, source, into, base, hand_only) in [
            ("BT9-109", "BT1-084", "BT10-086", 3, false),
            ("BT7-085", "BT7-011", "BT7-014", 3, true),
        ] {
            for origin in [DigivolveOrigin::Hand, DigivolveOrigin::Trash] {
                let mut game = game(source);
                *game.players[0].battle[0].stack_mut() = vec![under.into(), source.into()];
                let op = if origin == DigivolveOrigin::Hand {
                    game.players[0].hand = vec![into.into()];
                    crate::OpData::EffectDigivolveFromHand {
                        controller: 0,
                        target: 1,
                        hand_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                } else {
                    game.players[0].trash = vec![into.into()];
                    crate::OpData::EffectDigivolveFromTrash {
                        controller: 0,
                        target: 1,
                        trash_index: 0,
                        payment: Payment::FULL,
                        requirements: RequirementMode::RESPECT,
                        lines: LineScope::PrintedRequirements,
                        line_cost_cap: None,
                    }
                };
                let mut sim = Sim::new(&mut game, &registry, &[]);
                assert!(
                    sim.apply_sequence(vec![op], None, 0, 0)
                        .unwrap()
                        .took_effect(0)
                );
                let reduction = if !hand_only || origin == DigivolveOrigin::Hand {
                    2
                } else {
                    0
                };
                assert_eq!(
                    sim.game.memory,
                    10 - base + reduction,
                    "{into} from {origin:?}"
                );
                assert_eq!(
                    sim.game.players[0].battle[0]
                        .stack_top()
                        .map(String::as_str),
                    Some(into)
                );
            }
        }
    }

    #[test]
    fn real_alice_reads_the_selected_treated_level() {
        use crate::cards::*;
        let registry = Registry::new(vec![
            &card_ex2_064::CARD,
            &card_bt7_085::CARD,
            &card_bt7_016::CARD,
            &card_bt1_010::CARD,
        ]);
        for level in [None, Some(3), Some(5)] {
            let mut game = game("BT7-085");
            game.players[0]
                .battle
                .push(Instance::new(2, vec!["EX2-064".into()]));
            game.players[0]
                .battle
                .push(Instance::new(3, vec!["BT1-010".into()]));
            let treatment = level.map(|level| DigivolveSourceTreatment {
                iid: 1,
                card_type: CardType::Digimon,
                level,
                colors: Some(vec![Color::Red]),
            });
            let mut sim = Sim::new(&mut game, &registry, &[]);
            let result = sim.poll_would_digivolve(
                0,
                1,
                &"BT7-016".into(),
                DigivolveOrigin::Hand,
                treatment,
                0,
            );
            if level == Some(5) {
                assert!(matches!(
                    result.unwrap_err().0.kind,
                    DecisionKind::Optional { .. }
                ));
            } else {
                assert_eq!(result.unwrap(), 0);
            }
        }
    }

    #[test]
    fn old_would_events_restore_hand_and_trash_origins() {
        for (old, expected) in [
            (false, DigivolveOrigin::Hand),
            (true, DigivolveOrigin::Trash),
        ] {
            let json =
                format!(r#"{{"WouldDigivolve":{{"iid":7,"into":"BT2-079","from_trash":{old}}}}}"#);
            let event = crate::state::test_event_from_save(serde_json::from_str(&json).unwrap());
            assert!(
                matches!(event, crate::LiveEvent::WouldDigivolve { origin, .. } if origin == expected)
            );
        }
    }
}
