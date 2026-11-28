//! BT14-056 Commandramon（コマンドラモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / digivolve Black 0 from Lv.2
//! Traits: Cyborg / D-Brigade / DigiPolice · Form Rookie · Attribute Virus
//! [Effect]
//!   [On Play] Reveal the top 5 cards of your deck. Add 1 card with the [D-Brigade] or [DigiPolice]
//!     trait among them to the hand. Return the rest to the top or bottom of the deck.
//! [Inherited]
//!   [All Turns][Once Per Turn] When this Digimon would leave the battle area other than by one of
//!     your effects, by deleting 1 of your other Digimon with the [D-Brigade] trait, prevent it from leaving.
//! [Security] (none)
//! Q&A: Q2425 — a revealed Tamer/Option card with the [D-Brigade]/[DigiPolice] trait CAN be added to
//!   the hand (the add accepts ANY card type with the trait). Q2426 — the inherited prevent-leave can
//!   interrupt an opponent's "place under another card" removal too. Q2427 — "would leave" covers
//!   trash / return to hand/deck / placed on security / moved to breeding / placed under another card.
//!
//! - effect[0] `[On Play]` reveal-add: reveal top 5, add 1 [D-Brigade]/[DigiPolice]-trait card (any
//!   card type, Q2425), then choose the top/bottom destination and return order.

use crate::card_query::catalog::bt14_056 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_056::ADD_PICK;
use crate::decision::prompt::catalog::bt14_056::LEAVE_GATE;
use crate::decision::prompt::catalog::bt14_056::LEAVE_PICK;

/// "a card with the [D-Brigade] or [DigiPolice] trait" (any card type, Q2425).
fn d_brigade_or_digipolice(r: &RevealedCard) -> bool {
    r.matches_trait(&query::PRINTED_1) || r.matches_trait(&query::TRAIT_EXACT_DIGIPOLICE)
}

fn on_play(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::BeginReveal {
            player: ctx.controller,
            n: 5,
        }],
        |ctx, applied| {
            let Some(batch) = applied.reveal_batch(0) else {
                return Ok(Outcome::Nothing);
            };
            let chosen = pick_one_revealed_where(
                ctx,
                &ctx.revealed(&batch.clone()),
                d_brigade_or_digipolice,
                &ADD_PICK,
            )?;
            let Some(offset) = chosen else {
                return return_owned_revealed_top_or_bottom(ctx, batch);
            };
            Ok(Outcome::then_sequence(
                vec![Op::AddRevealedToHand {
                    batch: batch.clone(),
                    offsets: vec![offset],
                }],
                move |ctx, _| return_owned_revealed_top_or_bottom(ctx, batch),
            ))
        },
    ))
}

/// inherited `[All Turns][Once Per Turn]` `When::WouldLeave` (W6): prevent a leave (other than by
/// your effect) by deleting 1 of your OTHER [D-Brigade] Digimon. (BT14-060 prints the same box.)
static INHERITED_PREVENT_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        // "other than by one of your effects": your OWN effect causing the leave does not trigger this.
        if by_player == Some(ctx.controller) {
            return false;
        }
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "When THIS Digimon would leave" — a SELF-replacement only (the M7 board-observer sweep also
        // delivers `WouldLeave` to other instances; another card's leave must not prompt/burn the OPT).
        if iid != host {
            return false;
        }
        // "1 of your OTHER Digimon with the [D-Brigade] trait" (excluding the leaving host).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                            crate::card_query::catalog::bt14_056::PRINTED_1.matches(&d)
                        })
                    })
                    .collect()
            },
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT14-056",
    name: "コマンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 5 cards of your deck. Add 1 card with the [D-Brigade] or [DigiPolice] trait among them to the hand. Return the rest to the top or bottom of the deck.",
                "【登場時】自分のデッキの上から5枚オープンする。その中の特徴に「D-ブリガード」/「デジ対」を持つカード1枚を手札に加える。残りはデッキの上か下だけに戻す。",
                "【登場時】從我方卡組最上面翻開5張卡片。將其中1張擁有「D-旅團」/「數對」特徵的卡片加入手牌。其餘卡片只放回卡組上面或下面。",
                "【登场时】翻开我方卡组最上方的5张卡牌。将其中1张拥有“D-旅团”/“数码部队”特征的卡牌加入手牌。剩余的卡牌仅放回到卡组的最上方或最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに１回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When this Digimon would leave the battle area other than by one of your effects, by deleting 1 of your other Digimon with the [D-Brigade] trait, prevent it from leaving.",
                "【お互いのターン】［ターンに１回］このデジモンが自分の効果以外でバトルエリアを離れるとき、特徴に「D-ブリガード」を持つ他の自分のデジモン1体を消滅させることで、離れない。",
                "【雙方回合】［每回合1次］此數碼寶貝因我方效果以外的原因離開戰鬥區時，消滅我方1隻其他擁有「D-旅團」特徵的數碼寶貝，即不會離開。",
                "【双方的回合】[每回合1次]当此数码宝贝因我方效果以外的方式将要离开战斗区时，可消灭我方另1只拥有“D-旅团”特征的数码宝贝，并使此数码宝贝不会离开。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PREVENT_LEAVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DBRIG: CardDef = CardDef {
        number: "T-DB",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static DPOL_TAMER: CardDef = CardDef {
        number: "T-DPT",
        name: "Policetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // An opponent Option that bounces 1 of YOUR Digimon to hand (an effect-driven leave).
    fn bounce(ctx: &Ctx) -> RunResult {
        let Some(t) = ctx.pick_digimon(crate::FilterData::opponent_digimon(), false)? else {
            return Ok(crate::OutcomeData::Nothing);
        };
        Ok(crate::OutcomeData::Sequence(vec![
            crate::OpData::ReturnToHand {
                iid: ctx.game.test_reference(t),
            },
        ]))
    }
    static BOUNCER: CardDef = CardDef {
        number: "T-BNC",
        name: "Bouncer",
        card_type: CardType::Option,
        colors: &[],
        play_cost: CardNumber::new(0),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| bounce(ctx),
        })],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: reveal 5, add a [DigiPolice] Tamer (Q2425 — any card type with the trait), rest to deck.
    #[test]
    fn on_play_adds_digipolice_tamer() {
        let reg = Registry::new(vec![&CARD, &DPOL_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT14-056".into()];
        // top 5 = DPOL_TAMER (offset0), FILLER×4. Only 1 candidate → forced add.
        g.players[0].deck = vec![
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-FILL".into(),
            "T-DPT".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseRevealedRoles { options, roles, .. } => {
                    assert_eq!(roles.len(), 2);
                    e.answer_choice(Answer::RoleIndices(vec![
                        vec![],
                        (0..options.len()).collect(),
                    ]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DPT"),
            "added the [DigiPolice] Tamer"
        );
        assert!(c.players[0].trash.is_empty(), "rest go to deck, not trash");
    }

    // W6: the inherited box prevents the host's leave (an opponent bounce) by deleting 1 other
    // [D-Brigade] Digimon.
    #[test]
    fn inherited_prevents_opponent_bounce_by_deleting_d_brigade() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn — p1's bounce
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        // p0 host stack [Commandramon (dv-card), Hostmon (top)] → the inherited box protects Hostmon.
        g.players[0].battle = vec![inst(1, &["BT14-056", "T-HOST"]), inst(2, &["T-DB"])];
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1])) // p1 bounces the host
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2])) // sacrifice the [D-Brigade]
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "host didn't leave (W6 paid)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the [D-Brigade] was deleted as the cost"
        );
    }

    // §15-7-2 (Q5599): the only [D-Brigade] sacrifice can't be deleted by effects, so the W6
    // cost goes unpaid — and an unpaid cost buys no prevention. The host is bounced after all.
    #[test]
    fn an_undeletable_d_brigade_lets_the_bounce_through() {
        let reg = Registry::new(vec![&CARD, &DBRIG, &BOUNCER, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = -3;
        g.next_iid = 10;
        let mut sac = inst(2, &["T-DB"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![inst(1, &["BT14-056", "T-HOST"]), sac];
        g.players[1].hand = vec!["T-BNC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 1,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. }
                    if options.contains(&1) && options.contains(&2) =>
                {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options == vec![2] => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [D-Brigade] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the host left"
        );
    }
}
