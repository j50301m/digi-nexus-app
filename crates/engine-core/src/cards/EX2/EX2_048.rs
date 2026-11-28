//! EX2-048 ADR-04 Bubbles（ADR-04=バブルス） — Digimon / White / Level none / DP 3000 / play 3.
//! Traits: [D-Reaper] / [Ground Combat Agent].
//! [Effect]
//!   [Security] You may place 1 of your [ADR-02 Searcher]s from in play or from your hand under 1 of
//!     your [Mother D-Reaper]s as its bottom digivolution card.
//!   [On Play] You may place 1 of your [ADR-02 Searcher]s from in play or from your hand under 1 of
//!     your [Mother D-Reaper]s as its bottom digivolution card.
//! [Inherited] (none)
//!
//! Q3287: only the top Searcher is placed; its digivolution cards are trashed.

use crate::card_query::catalog::ex2_048 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_048::GATE_PROMPT;
use crate::decision::prompt::catalog::ex2_048::HOST_PROMPT;
use crate::decision::prompt::catalog::ex2_048::SOURCE_PROMPT;

/// The optional "you may place 1 [ADR-02 Searcher] (play/hand) under 1 [Mother D-Reaper]" step —
/// shared by the [Security] and [On Play] boxes. Returns the placement op, or Nothing when there is
/// no host / no source / the player declines.
fn place_searcher_under_mother(
    ctx: &ActivationCtx,
    gate: &PromptRef,
    host_prompt: &PromptRef,
    source_prompt: &PromptRef,
) -> RunResult {
    let p = ctx.controller;
    // Host candidates: your battle-area [Mother D-Reaper]s. A Mother D-Reaper is a Digi-Egg
    // (level-less), which `Filter::your_digimon` may exclude — scan the battle area directly.
    let hosts: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.matches_name(&query::PRINTED_1))
        })
        .map(|i| i.iid())
        .collect();
    if hosts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Source candidates: field [ADR-02 Searcher] instances, then hand copies.
    let field_srcs: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::PRINTED_2))
        .collect();
    let hand_idxs: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| query::PRINTED_2.matches(&d))
        })
        .map(|(i, _)| i)
        .collect();
    if field_srcs.is_empty() && hand_idxs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Choose the source and its destination in one optional decision.
    ctx.activate_selection(gate, |ctx| {
        let opts = field_srcs
            .iter()
            .cloned()
            .map(|iid| (PickFace::FieldTop(iid), CardZone::Battle))
            .chain(
                hand_idxs
                    .iter()
                    .filter_map(|&index| ctx.game.own_hand().get(index).cloned())
                    .map(|card| (PickFace::Card(card), CardZone::Hand)),
            )
            .collect();
        let Some((selected, host)) =
            ctx.choose_faces_and_host(opts, (1, 1), &hosts, false, source_prompt, host_prompt)?
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&pos) = selected.first() else {
            return Ok(Outcome::Nothing);
        };
        let op = if let Some(source) = field_srcs.get(pos) {
            Op::PlaceUnderAsDigivolution {
                source: source.clone(),
                host,
            }
        } else {
            match hand_idxs.get(pos.saturating_sub(field_srcs.len())) {
                Some(&hand_index) => Op::PlaceHandCardUnderAsDigivolution {
                    host,
                    hand_index,
                    bottom: true,
                },
                None => return Ok(Outcome::Nothing),
            }
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

fn run(ctx: &ActivationCtx) -> RunResult {
    place_searcher_under_mother(ctx, &GATE_PROMPT, &HOST_PROMPT, &SOURCE_PROMPT)
}

pub static CARD: CardDef = CardDef {
    number: "EX2-048",
    name: "ADR-04=バブルス",
    card_type: CardType::Digimon,
    form: Form::DReaper,
    colors: &[Color::White],
    level: CardNumber::ABSENT,
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::GROUND_COMBAT_AGENT],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] You may place 1 of your [ADR-02 Searcher]s from in play or from your hand under 1 of your [Mother D-Reaper]s as its bottom digivolution card.",
                "【登場時】自分の「ADR-02=サーチャー」1体か手札の「ADR-02=サーチャー」1枚を自分の「マザー デ・リーパー」1体の進化元の1番下に置ける。",
                "【登場時】可以將我方1隻「ADR-02=搜索者」或手牌中1張「ADR-02=搜索者」放在我方1隻「母型數碼死神」的進化元最下面。",
                "【登场时】可以将我方的1只“ADR-02=搜索者”或手牌中的1张“ADR-02=搜索者”置于我方1只“母型数码死神”的进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] You may place 1 of your [ADR-02 Searcher]s from in play or from your hand under 1 of your [Mother D-Reaper]s as its bottom digivolution card.",
                "【セキュリティ】自分の「ADR-02=サーチャー」1体か手札の「ADR-02=サーチャー」1枚を自分の「マザー デ・リーパー」1体の進化元の1番下に置ける。",
                "【安全區】可以將我方1隻「ADR-02=搜索者」或手牌中1張「ADR-02=搜索者」放在我方1隻「母型數碼死神」的進化元最下面。",
                "【安防】可以将我方的1只“ADR-02=搜索者”或手牌中的1张“ADR-02=搜索者”置于我方1只“母型数码死神”的进化源最下方。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run,
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOTHER: CardDef = CardDef {
        number: "EX2-007",
        name: "マザー デ・リーパー",
        card_type: CardType::DigiEgg,
        colors: &[Color::White],
        dp: CardNumber::new(15000),
        traits: &[crate::TypeTrait::ABILITY_SYNTHESIS_AGENT],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };
    static SEARCHER: CardDef = CardDef {
        number: "ADR-02=サーチャー",
        name: "ADR-02=サーチャー",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[],
        form: Form::DReaper,
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: place a hand [ADR-02 Searcher] under the [Mother D-Reaper].
    #[test]
    fn on_play_places_hand_searcher_under_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SEARCHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-007"])); // Mother D-Reaper host
        g.players[0].hand = vec!["EX2-048".into(), "ADR-02=サーチャー".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseGrouped {
                    groups, locations, ..
                } => {
                    let source = *groups[0].eligible.first().expect("source");
                    let host = groups[1]
                        .eligible
                        .iter()
                        .copied()
                        .find(|&index| {
                            locations
                                .get(index)
                                .and_then(Option::as_ref)
                                .is_some_and(|location| location.iid == 1)
                        })
                        .expect("intended host");
                    e.answer_choice(Answer::Indices(vec![source, host]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mother");
        assert!(
            mother.stack().iter().any(|x| x == "ADR-02=サーチャー"),
            "the searcher is now under the Mother D-Reaper"
        );
    }

    // The opponent's attacker, so a security check actually happens.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // [Security] (effect index 1): checked off an opponent's attack, Bubbles places a hand
    // [ADR-02 Searcher] under the [Mother D-Reaper] — the card itself is NOT played.
    #[test]
    fn security_places_hand_searcher_under_mother() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SEARCHER, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn; memory 0 keeps it from ending (§6-1-4)
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[0].battle.push(inst(2, &["EX2-007"])); // Mother D-Reaper host
        g.players[0].hand = vec!["ADR-02=サーチャー".into()];
        g.players[0].security = vec!["EX2-048".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[
                Answer::Optional(Some(Box::new(Answer::Indices(vec![0, 1])))), // the source and Mother: the hand Searcher
            ],
        );
        let c = e.committed();
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("mother");
        assert_eq!(
            mother.stack(),
            vec!["ADR-02=サーチャー".to_string(), "EX2-007".to_string()],
            "the hand Searcher went under the Mother as its BOTTOM digivolution card"
        );
        assert!(c.players[0].hand.is_empty(), "…off the hand");
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX2-048")),
            "the [Security] box does not play Bubbles itself"
        );
    }

    // Declining the gate → nothing placed.
    #[test]
    fn on_play_decline_places_nothing() {
        let reg = Registry::new(vec![&CARD, &MOTHER, &SEARCHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX2-007"]));
        g.players[0].hand = vec!["EX2-048".into(), "ADR-02=サーチャー".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false)); // decline the gate
        }
        let c = e.committed();
        let mother = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("mother");
        assert_eq!(mother.stack().len(), 1, "nothing placed under the Mother");
    }
}
