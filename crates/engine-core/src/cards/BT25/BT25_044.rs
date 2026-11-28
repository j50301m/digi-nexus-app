//! BT25-044 Junomon（ユノモン） — Digimon / Yellow·Purple / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Shaman]/[Olympos XII]/[Iliad]/[TS].
//! Digivolve: Yellow Lv.5: Cost 4 / Purple Lv.5: Cost 4 (printed dual-colour line).
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[Angel]/[Archangel]/[TS] trait: Cost 3.
//! [Effect]
//!   When this card would be played, if there are 6 or fewer total cards in both players'
//!     security stacks, reduce the cost by 5.
//!   [On Play] [When Digivolving] By placing 1 other Digimon as the top security card, trash both
//!     players' top security cards.
//!   [All Turns] [Once Per Turn] When your security stack is removed from, you may play 1 play
//!     cost 8 or lower [Angel], [Archangel] or [Iliad] trait card from your hand or trash without
//!     paying the cost.
//! [Inherited] / [Security] (none)
//! JA: このカードが登場するとき、お互いのセキュリティ合計が6枚以下なら、支払うコスト-5。
//!     【登場時】【進化時】他のデジモン1体をセキュリティの上に置くことで、お互いのセキュリティを
//!     上から1枚破棄する。【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、自分の
//!     手札/トラッシュから、特徴「天使型」/「大天使型」/「イリアス」を持つ登場コスト8以下の
//!     カード1枚をコストを支払わず登場できる。
//! Q&A: Q6315 — on a security check, `[Security]` effects activate immediately (no pending);
//!     other simultaneous triggers ("performs a security check" / "removed from security stack")
//!     pend and the turn player activates first.
//!
//! References: §1-3-2, §15-4, §15-7, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_044::PLACE_GATE;
use crate::decision::prompt::catalog::bt25_044::PLACE_PICK;
use crate::decision::prompt::catalog::bt25_044::PLAY_GATE;

/// `When::WouldBePlayed`: −5 while both players' security stacks total 6 or fewer (mandatory).
fn would_be_played_discount(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != CARD.number {
        return Ok(Outcome::Nothing);
    }
    let total = (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum::<usize>();
    if total > 6 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(5)))
}

/// `[On Play]`/`[When Digivolving]`: by placing 1 OTHER Digimon (either side) as the top
/// security card, trash both players' top security cards.
static PLACE_THEN_TRASH_BOTH_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&PLACE_GATE),
    payment: CostPlan::One(CostPart::FieldToSecurity {
        host: CostPlacementHost::Field {
            candidates: |ctx| ctx.all_digimons(Filter::any_digimon().exclude(ctx.self_iid.clone())),
            prompt: &PLACE_PICK,
            auto_single: false,
        },
        top: true,
        face_up: false,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            Ok(Outcome::Sequence(vec![
                // The effect: trash both players' top security cards (post-placement tops — the
                // just-placed card is its owner's new top and gets trashed).
                Op::TrashSecurityTop {
                    player: ctx.controller,
                    n: 1,
                },
                Op::TrashSecurityTop {
                    player: 1 - ctx.controller,
                    n: 1,
                },
            ]))
        }
    }),
});

/// "play cost 8 or lower [Angel], [Archangel] or [Iliad] trait card" — playable card types only.
fn playable_angel_iliad(d: LiveCard<'_>) -> bool {
    matches!(d.printed_card_type(), CardType::Digimon | CardType::Tamer)
        && d.is_play_cost_at_most(8)
        && (crate::card_query::catalog::bt25_044::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt25_044::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt25_044::TRAIT_EXACT_3.matches(&d))
}

/// `[All Turns][OPT]`: when YOUR security stack is removed from, you may free-play 1 matching
/// card from hand or trash.
fn on_security_removed_play(ctx: &ActivationCtx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack"
    }
    play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        playable_angel_iliad,
        &PLAY_GATE,
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-044",
    name: "ユノモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // The printed dual-colour "Yellow/Purple Lv.5: Cost 4" line = two single-colour OR lines.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[Angel]/[Archangel]/[TS] trait: Cost 3 —
        // a trait OR = three colour-free lines.
        DigivolveReq {
            level: Some(5),
            traits: &["天使型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["大天使型"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(5),
            traits: &["TS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::SHAMAN,
        crate::TypeTrait::OLYMPOS_XII,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By placing 1 other Digimon as the top security card, trash both players' top security cards.",
                "【登場時】【進化時】他のデジモン1体をセキュリティの上に置くことで、お互いのセキュリティを上から1枚破棄する。",
                "【登場時】【進化時】將1隻其他的數碼寶貝放置在安全區上面，雙方從安全區最上面廢除1張卡片。",
                "【登场时】【进化时】可将另1只数码宝贝置于安防区的最上方，并丢弃双方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When your security stack is removed from, you may play 1 play cost 8 or lower [Angel], [Archangel] or [Iliad] trait card from your hand or trash without paying the cost.",
                "【お互いのターン】[ターン1回]自分のセキュリティが減ったとき、自分の手札/トラッシュから、特徴「天使型」/「大天使型」/「イリアス」を持つ登場コスト8以下のカード1枚をコストを支払わず登場できる。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，從我方手牌/廢卡區中，1張擁有「天使型」/「大天使型」/「伊利亞斯」特徵登場消耗值8以下的卡片不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，可以从我方的手牌/废弃区中，不支付费用登场1张拥有“天使型”/“大天使型”/“伊利亚斯”特征且登场费用不高于8的卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, if there are 6 or fewer total cards in both players' security stacks, reduce the cost by 5.",
                "このカードが登場するとき、お互いのセキュリティ合計が6枚以下なら、支払うコスト-5。",
                "這張卡片登場時，若雙方安全區卡片合計6張以下，耗費的消耗值-5。",
                "当此卡牌将要登场时，若双方的安防卡牌合计不多于6张，则需支付的费用-5。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_discount(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_TRASH_BOTH_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &PLACE_THEN_TRASH_BOTH_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Iliad]-trait Digimon, play cost 4 — the free-play target.
    static ANGEL4: CardDef = CardDef {
        number: "T-ANG4",
        name: "Angelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::ANGEL, crate::TypeTrait::ILIAD],
        ..CardDef::EMPTY
    };
    // An [Iliad] Digimon over the cost line (9) — never a free-play candidate.
    static ANGEL9: CardDef = CardDef {
        number: "T-ANG9",
        name: "Bigangelmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(9),
        traits: &[crate::TypeTrait::ANGEL],
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn sec(n: usize) -> Vec<SecCard> {
        (0..n).map(|_| SecCard::down("T-FILL".into())).collect()
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &ANGEL4, &ANGEL9, &FOE, &FILL])
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g
    }

    // The would-be-played discount: 3 + 3 = 6 total security → 12 − 5 = 7 paid. With 7 total
    // (4 + 3) the full 12 is paid.
    #[test]
    fn play_discount_gates_on_total_security() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-044".into()];
        g.players[0].security = sec(3);
        g.players[1].security = sec(3);
        let mut e = Engine::new(g, &reg);
        // No other Digimon on the field → the [On Play] cost gate never appears.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 7, "6 or fewer total → −5");

        let mut g = base();
        g.players[0].hand = vec!["BT25-044".into()];
        g.players[0].security = sec(4);
        g.players[1].security = sec(3);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(e.committed().memory, 10 - 12, "7 total → the full 12");
    }

    // [On Play] paid: place the OPPONENT's Digimon on top of THEIR security, trash both tops
    // (their trashed top IS the just-placed card), and the own-stack removal chains into the
    // [All Turns] box — free-playing the ≤8 [Angel] from the trash (the 9-cost one is not
    // offered).
    #[test]
    fn on_play_place_trash_both_then_chained_free_play() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-044".into()];
        g.players[0].trash = vec!["T-ANG4".into(), "T-ANG9".into()];
        g.players[0].security = sec(3);
        g.players[1].security = sec(3);
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_place_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            if crate::card_test_choices::has_offered_selection(&e)
                && (label.as_ref() == Some(&PLACE_GATE))
            {
                saw_place_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&PLACE_GATE) =>
                {
                    saw_place_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                } // the free-play gate
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![5], "the lone other Digimon");
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-ANG4".to_string()],
                        "only the ≤8-cost [Angel] is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_place_gate, "the §15-7 place gate was offered");
        let c = e.committed();
        assert_eq!(
            c.memory,
            10 - 7,
            "6 total security at play time → the −5 discount"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the Digimon left the field"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "your top was trashed (3 − 1)"
        );
        assert_eq!(
            c.players[1].security.len(),
            3,
            "their stack: 3 + placed − trashed = 3"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-FOE"),
            "their trashed top IS the just-placed Digimon card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-ANG4")),
            "the [All Turns] box chained: the [Angel] was free-played from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|t| t == "T-ANG4"),
            "it left the trash"
        );
    }

    // Declining the place gate: nothing is placed or trashed (§15-7-2 — cost unpaid ⇒ no effect).
    #[test]
    fn on_play_decline_leaves_security_untouched() {
        let reg = registry();
        let mut g = base();
        g.players[0].hand = vec!["BT25-044".into()];
        g.players[0].security = sec(3);
        g.players[1].security = sec(3);
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(e.answer_choice(Answer::Bool(false)), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 5),
            "nothing placed"
        );
        assert_eq!(c.players[0].security.len(), 3);
        assert_eq!(c.players[1].security.len(), 3);
    }

    // [When Digivolving] (effect index 2): digivolving into Junomon also offers the
    // place-then-trash-both chain.
    #[test]
    fn when_digivolving_place_trash_both_then_chained_free_play() {
        static SRC5: CardDef = CardDef {
            number: "T-SRC5",
            name: "Src5mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &ANGEL4, &ANGEL9, &FOE, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC5"]));
        g.players[0].hand = vec!["BT25-044".into()];
        g.players[0].trash = vec!["T-ANG4".into(), "T-ANG9".into()];
        g.players[0].security = sec(3);
        g.players[1].security = sec(3);
        g.players[1].battle.push(inst(5, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_place_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("decision");
            let label = d.prompt.processing_label.clone().or(d.prompt.label.clone());
            if crate::card_test_choices::has_offered_selection(&e)
                && (label.as_ref() == Some(&PLACE_GATE))
            {
                saw_place_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm
                    if label.as_ref() == Some(&PLACE_GATE) =>
                {
                    saw_place_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![5], "the lone other Digimon");
                    e.answer_choice(Answer::Iids(vec![5]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert!(saw_place_gate, "the §15-7 place gate was offered");
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 5),
            "the Digimon left the field"
        );
        assert!(
            c.players[1].trash.iter().any(|t| t == "T-FOE"),
            "their trashed top IS the just-placed Digimon card"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|s| s == "T-ANG4")),
            "the [All Turns] box chained: the [Angel] was free-played from the trash"
        );
    }
}
