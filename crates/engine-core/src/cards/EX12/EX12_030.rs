//! EX12-030 Thetismon（テティスモン） — Digimon / Blue·Yellow / Lv.5 / DP 7000 / play 7 / Ultimate / Data /
//!   [Aquabeast]/[DS].
//! Digivolve (standard): Blue·Yellow Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Jellymon] in text or w/[DS] trait: Cost 3
//! [Effect]
//!   ＜Jamming＞
//!   [On Play] [When Digivolving] You may trash up to 3 cards from your hand. To 1 of your
//!     opponent's Digimon, give -2000 DP for the turn for each card this effect trashed. Then,
//!     return 1 of their Digimon with 5000 DP or less to the bottom of the deck.
//! [Inherited Effect]
//!   [All Turns] [Once Per Turn] When this Digimon suspends, by returning 3 cards with [Jellymon]
//!     in their texts or the [DS] trait from your trash to the bottom of the deck, this Digimon
//!     may unsuspend.
//! [Security] (none)
//!
//! References: Q6763, Q6764, Q6765, Q6766, §4-13, §4-7-8.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_030::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex12_030::RETURN_PICK;
use crate::decision::prompt::catalog::ex12_030::RETURN3_PICK;
use crate::decision::prompt::catalog::ex12_030::TRASH_UPTO;
use crate::decision::prompt::catalog::ex12_030::UNSUS_GATE;
use crate::decision::prompt::catalog::ex12_030::UNSUSPEND_PICK;

/// "cards with [Jellymon] in their texts or the [DS] trait" (Q6763).
fn jellymon_text_or_ds(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex12_030::TEXT_JELLYMON.matches(&d)
        || crate::card_query::catalog::ex12_030::TRAIT_EXACT_1.matches(&d)
}

/// `[On Play]`/`[When Digivolving]`: trash up to 3 from hand → -2000×N for the turn to 1
/// opponent Digimon; then MANDATORY return of 1 of their ≤5000-DP Digimon to the deck bottom.
fn on_play_or_digivolve(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // "You may trash up to 3 cards from your hand" — label-only mass pick (0..=3, no gate).
    let picked = ctx.pick_cards_prompt(p, CardZone::Hand, 0, 3, &TRASH_UPTO)?;
    let n = picked.len() as i32;
    let tail = move |ctx: &Ctx| -> RunResult {
        let cands: Vec<Iid> = ctx
            .all_digimons(Filter::opponent_digimon())
            .into_iter()
            .filter(|iid| ctx.game.dp(ctx.registry, iid) <= 5000)
            .collect();
        Ok(
            match ctx
                .pick_from_iids_prompt(cands, 1, 1, &RETURN_PICK)?
                .first()
                .cloned()
            {
                Some(iid) => Outcome::Sequence(vec![Op::ReturnToDeckBottom { iid, top: false }]),
                None => Outcome::Nothing,
            },
        )
    };
    if n == 0 {
        return tail(ctx);
    }
    let trash = Op::TrashFromHand {
        player: p,
        indices: picked,
    };
    Ok(Outcome::then_sequence(vec![trash], move |ctx, _| {
        let Some(target) = ctx
            .pick_from_iids_prompt(
                ctx.all_digimons(Filter::opponent_digimon()),
                1,
                1,
                &DEBUFF_PICK,
            )?
            .first()
            .cloned()
        else {
            return tail(ctx);
        };
        Ok(Outcome::then_sequence(
            vec![Op::ModifyDp {
                iid: target,
                delta: -2000 * n,
                duration: Duration::ThisTurn,
            }],
            move |ctx, _| tail(ctx),
        ))
    }))
}

/// Inherited `[All Turns][Once Per Turn]` when THIS Digimon (the host) suspends: by returning
/// exactly 3 Jellymon-text/[DS] cards from the trash to the deck bottom (eggs → egg-deck
/// bottom, Q6766), this Digimon may unsuspend.
static INHERITED_PAY_THREE_UNSUSPEND_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // "When THIS Digimon suspends" — the broadcast event's subject must be the host.
        match &ctx.event {
            Event::Suspended { members } if members.iter().any(|m| m.iid == me) => {}
            _ => return false,
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&UNSUS_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: jellymon_text_or_ds,
            count: CostCardCount::Exact(3),
            prompt: &RETURN3_PICK,
            position: CostPlacementPosition::Bottom,
        }),
        benefit: &EffectStage::Process(|ctx, _input| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };
            if ctx.game.instance(&me).is_none() || !ctx.pick_yesno_prompt(&UNSUSPEND_PICK)? {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX12-030",
    name: "テティスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    traits: &[crate::TypeTrait::AQUABEAST, crate::TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC [DS] half: Lv.4 w/[DS] trait (no colour gate).
        DigivolveReq {
            traits: &["DS"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Jellymon] in text: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            in_text: Some(TextToken::Jellymon),
            ..DigivolveReq::EMPTY
        },
    ],
    properties: &[Property::Jamming],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] You may trash up to 3 cards from your hand. To 1 of your opponent's Digimon, give -2000 DP for the turn for each card this effect trashed. Then, return 1 of their Digimon with 5000 DP or less to the bottom of the deck.",
                "【登場時】【進化時】自分の手札3枚までを破棄できる。ターン終了まで、相手のデジモン1体をこの効果で破棄した1枚ごとに、DP-2000。その後、DP5000以下の相手のデジモン1体をデッキの下に戻す。",
                "【登場時】【進化時】可以廢除我方手牌至多3張。在回合結束前，以此效果每廢除1張卡片，對方1隻數碼寶貝的DP值-2000。之後，將對方1隻DP值5000以下的數碼寶貝放回卡組下面。",
                "【登场时】【进化时】可以丢弃我方的最多3张手牌。选择对方的1只数码宝贝，直到回合结束为止，通过此效果每丢弃1张卡牌，被选中的数码宝贝DP-2000。此后，将对方1只DP不高于5000的数码宝贝放回到其卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, by returning 3 cards with [Jellymon] in their texts or the [DS] trait from your trash to the bottom of the deck, this Digimon may unsuspend.",
                "【お互いのターン】[ターン1回]このデジモンがレストしたとき、自分のトラッシュから、「ジェリーモン」の記述があるか特徴「DS」を持つカード3枚をデッキの下に戻すことで、このデジモンをアクティブにできる。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方廢卡區中，將3張有記載「海蜇獸」或擁有「DS」特徵的卡片放回卡組下面，此數碼寶貝可置為活動狀態。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，可从我方的废弃区中，将3张记述有“洁莉兽”或拥有“DS”特征的卡牌放回到卡组最下方，并可以将此数码宝贝转换为活跃状态。",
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
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::WhenSuspended,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_PAY_THREE_UNSUSPEND_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 100;
        g
    }

    static FILL: CardDef = CardDef {
        number: "T-FILL30",
        name: "T-FILL30",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE9: CardDef = CardDef {
        number: "T-FE930",
        name: "T-FE930",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static FOE6: CardDef = CardDef {
        number: "T-FE630",
        name: "T-FE630",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static DS4: CardDef = CardDef {
        number: "T-DS430",
        name: "T-DS430",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A [DS] Digi-Egg — the Q6766 egg-routing member.
    static DSEGG: CardDef = CardDef {
        number: "T-DSEGG30",
        name: "T-DSEGG30",
        card_type: CardType::DigiEgg,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    // A big host so the inherited box is live while attacking.
    static HOST6: CardDef = CardDef {
        number: "T-HOST30",
        name: "T-HOST30",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static SEC: CardDef = CardDef {
        number: "T-SEC30",
        name: "T-SEC30",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-030");
        assert_eq!(
            CARD.digivolve.len(),
            4,
            "2 standard + the SDC [DS] line + the [Jellymon]-text line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.in_text == Some(TextToken::Jellymon)
                    && r.level == Some(4)
                    && r.cost == 3),
            "the [Jellymon]-in-text SDC half"
        );
        assert!(CARD.properties.contains(&Property::Jamming));
        assert!(
            !(DS4.level == 4
                && crate::TextRef::test_family(crate::TextFamily::Jellymon).matches(&DS4)),
            "no [Jellymon] text on the plain [DS] card"
        );
    }

    // [On Play]: trash 2 → the picked target reads 9000 − 4000 = 5000 (the ≤5000 boundary —
    // EXACTLY -2000×N), so it is returned to the deck bottom; the 6000 bystander is not legal.
    #[test]
    fn on_play_trashes_two_debuffs_and_returns_at_boundary() {
        let reg = Registry::new(vec![&CARD, &FILL, &FOE9, &FOE6]);
        let mut g = game();
        g.players[0].hand = vec!["EX12-030".into(), "T-FILL30".into(), "T-FILL30".into()];
        g.players[1].battle = vec![inst(10, &["T-FE930"]), inst(11, &["T-FE630"])];
        g.players[1].deck = vec!["T-FILL30".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut saw_debuff = false;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::ChooseDigimon { .. } if !saw_debuff => {
                    saw_debuff = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.game().players[0].trash.len(),
                        2,
                        "return candidates see the committed hand trash"
                    );
                    assert_eq!(
                        crate::Board::full(e.game(), 0).dp(&reg, 10),
                        5000,
                        "return candidates see the committed DP modification"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-FILL30")
                .count(),
            2,
            "2 hand cards trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "9000 − 2000×2 = 5000 ≤ 5000 → returned (the boundary proves the exact multiple)"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FE930"),
            "returned to the BOTTOM of the owner's deck"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 6000 bystander (no debuff) was never a legal return target"
        );
    }

    // Box coverage: [When Digivolving] (effect[1]) — same handler as [On Play]:
    // digivolving into this card trashes 2 → debuffs and returns the boundary target.
    #[test]
    fn when_digivolving_trashes_two_debuffs_and_returns_at_boundary() {
        let reg = Registry::new(vec![&CARD, &DS4, &FILL, &FOE9, &FOE6]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-DS430"])); // Blue Lv.4 — matches the digivolve req
        g.players[0].hand = vec!["EX12-030".into(), "T-FILL30".into(), "T-FILL30".into()];
        g.players[1].battle = vec![inst(10, &["T-FE930"]), inst(11, &["T-FE630"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Two digivolve lines match T-DS430 (standard Blue Lv.4 cost 4 and the SDC [DS]
                // cost 3) — pick the first, it's irrelevant to this box.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .trash
                .iter()
                .filter(|x| *x == "T-FILL30")
                .count(),
            2,
            "2 hand cards trashed"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "9000 − 2000×2 = 5000 ≤ 5000 → returned"
        );
    }

    // Inherited: the attack-declare suspend fires the box; paying 3 (incl. a Digi-Egg, Q6766)
    // unsuspends the host — the egg routes to the EGG-deck bottom, the rest to the deck bottom.
    #[test]
    fn inherited_pays_three_with_egg_and_unsuspends() {
        let reg = Registry::new(vec![&CARD, &HOST6, &DS4, &DSEGG, &FILL, &SEC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-030", "T-HOST30"]));
        g.players[0].trash = vec![
            "T-DS430".into(),
            "T-DSEGG30".into(),
            "T-DS430".into(),
            "T-FILL30".into(), // ineligible
        ];
        g.players[0].deck = vec!["T-FILL30".into()];
        g.players[1].security = vec![SecCard::down("T-SEC30".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1, 2]),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Number(0)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| !i.suspended),
            "the host unsuspended after paying the by-cost"
        );
        assert_eq!(
            c.players[0].egg_deck.first().map(|card| card.as_str()),
            Some("T-DSEGG30"),
            "the Digi-Egg routed to the EGG-deck bottom (Q6766) and still counted"
        );
        assert_eq!(
            c.players[0].deck.len(),
            1 + 2,
            "the 2 non-egg cards joined the deck bottom"
        );
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL30".to_string()],
            "only the ineligible card remains in the trash"
        );
    }

    // Q6764: with only 2 eligible cards in the trash the by-cost is unpayable — no gate, the
    // host stays suspended.
    #[test]
    fn inherited_not_offered_below_three_eligible() {
        let reg = Registry::new(vec![&CARD, &HOST6, &DS4, &FILL, &SEC]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-030", "T-HOST30"]));
        g.players[0].trash = vec!["T-DS430".into(), "T-DS430".into(), "T-FILL30".into()];
        g.players[1].security = vec![SecCard::down("T-SEC30".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&UNSUS_GATE) {
                saw_gate = true;
            }
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            !saw_gate,
            "2 < 3 eligible — the all-or-nothing by-cost is unpayable (Q6764)"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "the host stayed suspended"
        );
    }

    // The in-text line, actually taken: it is a claim about a real digivolution, so it is proved
    // by completing one. The source deliberately FAILS every printed requirement, so the line that
    // got paid can only be this one.
    #[test]
    fn conditional_line_completes_a_digivolution() {
        static COND_SRC: CardDef = CardDef {
            number: "T-CSRC",
            name: "ジェリーモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(6000),
            play_cost: CardNumber::new(5),
            traits: &[],
            ..CardDef::EMPTY
        };
        static COND_FILL: CardDef = CardDef {
            number: "T-CFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn field(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &COND_SRC, &COND_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 100;
        g.players[0].battle.push(field(1, "T-CSRC"));
        g.players[0].hand = vec!["EX12-030".into()];
        g.players[0].deck = vec!["T-CFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![])],
        );
        let c = e.committed();
        assert_eq!(c.memory, 10 - 3, "the cost-3 conditional line was paid");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("EX12-030"),
            "digivolved onto the source"
        );
    }

    use crate::decision::prompt::catalog::ex12_030::UNSUSPEND_PICK;

    #[test]
    fn paid_cost_can_decline_benefit() {
        for seat in [0, 1] {
            let reg = Registry::new(vec![&CARD, &HOST6, &DS4, &DSEGG, &FILL, &SEC]);
            let mut g = game();
            g.players[0].battle.push(inst(1, &["EX12-030", "T-HOST30"]));
            g.players[0].trash = vec![
                "T-DS430".into(),
                "T-DSEGG30".into(),
                "T-DS430".into(),
                "T-FILL30".into(),
            ];
            g.players[0].deck = vec!["T-FILL30".into()];
            g.players[1].security = vec![SecCard::down("T-SEC30".into())];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            let first = crate::cards::common::act_with_placement_order(
                &mut e,
                Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                },
            );
            let pending =
                crate::cards::common::choice_obligation_until(&mut e, first, UNSUSPEND_PICK.text());
            assert_eq!(pending, StepResult::AwaitDecision);
            assert_eq!(
                crate::cards::common::choice_obligation_decline(&mut e, &reg),
                StepResult::Idle
            );
            let c = e.committed();
            assert!(
                c.players[seat]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .expect("carrier")
                    .suspended
            );
            assert_eq!(c.players[seat].trash, vec!["T-FILL30".to_string()]);
            assert_eq!(
                c.players[seat]
                    .deck
                    .iter()
                    .filter(|v| *v == "T-DS430")
                    .count(),
                2
            );
            assert_eq!(
                c.players[seat]
                    .egg_deck
                    .iter()
                    .filter(|v| *v == "T-DSEGG30")
                    .count(),
                1
            );
        }
    }
}
