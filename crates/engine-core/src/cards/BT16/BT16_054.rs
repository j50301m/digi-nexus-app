//! BT16-054 Sealsdramon（シールズドラモン） — Digimon / Black / Lv.4 / DP 4000 / play 4 / digivolve Black 2 from Lv.3 /
//!   Champion / Virus / [Cyborg]·[D-Brigade]·[DigiPolice].
//! [Effect] [On Play] [When Digivolving] By returning 3 cards with the [D-Brigade] or [DigiPolice]
//!   trait from your trash to the top of the deck, for the turn, this Digimon gains ＜Rush＞ and can't
//!   be blocked.
//! [Inherited] [All Turns] All of your other Digimon with the [D-Brigade] or [DigiPolice] trait get
//!   +1000 DP.
//! [Security] (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_054::COST_GATE;
use crate::decision::prompt::catalog::bt16_054::COST_PICK;

/// "[D-Brigade] or [DigiPolice]" in its (effective) traits.
fn brigade_or_police(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt16_054::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt16_054::TRAIT_EXACT_2.matches(&d)
}

/// A field Digimon with the [D-Brigade] or [DigiPolice] trait (for the inherited +1000 grant).
fn field_brigade_or_police(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && brigade_or_police(d)
}

const ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&COST_GATE),
        payment: CostPlan::One(CostPart::ReturnTrashToDeck {
            auto_all: false,
            opponent: false,
            accept: |d| brigade_or_police(&d),
            count: CostCardCount::Exact(3),
            prompt: &COST_PICK,
            position: CostPlacementPosition::Top,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(me) = ctx.self_iid.clone() else {
                return Ok(Outcome::Nothing);
            };

            Ok(Outcome::Sequence(vec![
                Op::GrantKeyword {
                    targets: vec![me.clone()],
                    keyword: Kw::Rush,
                    duration: Duration::ThisTurn,
                },
                Op::Restrict {
                    iid: me,
                    restriction: Restriction::Unblockable,
                    duration: Duration::ThisTurn,
                },
            ]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "BT16-054",
    name: "シールズドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::CYBORG,
        crate::TypeTrait::D_BRIGADE,
        crate::TypeTrait::DIGIPOLICE,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] By returning 3 cards with the [D-Brigade] or [DigiPolice] trait from your trash to the top of the deck, for the turn, this Digimon gains ＜Rush＞ and can't be blocked.",
            "【登場時】【進化時】自分のトラッシュから、特徴に「D-ブリガード」/「デジ対」を持つカード3枚をデッキの上に戻すことで、ターン終了まで、このデジモンは≪速攻≫を得て、ブロックされない。",
            "【登場時】【進化時】從我方廢卡區中，將3張擁有「D-旅團」/「數對」特徵的卡片放回卡組上面，在回合結束前，此數碼寶貝獲得《速攻》，而且不會遭到格擋。",
            "【登场时】【进化时】可从我方的废弃区中，将3张拥有“D-旅团”/“数码部队”特征的卡牌放回到卡组最上方，直到回合结束为止，此数码宝贝获得《速攻》效果，且不会被阻挡。",
        ),
    }],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::YourOtherMatching(field_brigade_or_police),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BRIG: CardDef = CardDef {
        number: "T-BRIG",
        name: "Brigademon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::D_BRIGADE],
        ..CardDef::EMPTY
    };
    static POLICE: CardDef = CardDef {
        number: "T-POL",
        name: "Policemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DIGIPOLICE],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static BLOCKER: CardDef = CardDef {
        number: "T-BLK",
        name: "Blockmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: pay 3 trait cards from trash → SELF gains ＜Rush＞ + ＜Unblockable＞ for the turn.
    #[test]
    fn on_play_pays_three_for_rush_and_unblockable() {
        let reg = Registry::new(vec![&CARD, &BRIG, &POLICE, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4; // play cost 4 lands at 0 (stays on p0's side)
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-054".into()];
        g.players[0].trash = vec![
            "T-BRIG".into(),
            "T-POL".into(),
            "T-BRIG".into(),
            "T-FIL".into(),
        ];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 3,
            "3 trait cards returned to deck top"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-FIL"),
            "the non-trait filler stays in trash"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT16-054"))
            .expect("self on field");
        assert!(
            has_keyword(c, &reg, me.iid, Property::Rush),
            "self gained ＜Rush＞"
        );
        assert!(
            me.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Unblockable)),
            "self became unblockable"
        );
    }

    // Fewer than 3 eligible trash cards → can't pay → no grant.
    #[test]
    fn skips_when_cannot_pay() {
        let reg = Registry::new(vec![&CARD, &BRIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT16-054".into()];
        g.players[0].trash = vec!["T-BRIG".into(), "T-FIL".into()]; // only 1 trait card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.stack_top().map(String::as_str) == Some("BT16-054"))
            .expect("self on field");
        assert!(
            !has_keyword(c, &reg, me.iid, Property::Rush),
            "can't pay → no ＜Rush＞"
        );
    }

    // inherited [All Turns]: a buried Sealsdramon buffs the controller's OTHER [D-Brigade]/[DigiPolice]
    // Digimon by +1000; a non-trait Digimon and Sealsdramon's own carrier are not.
    #[test]
    fn inherited_buffs_other_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &HOST, &POLICE, &BLOCKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT16-054", "T-HOST"])); // Sealsdramon buried
        g.players[0].battle.push(inst(2, &["T-POL"])); // a [DigiPolice]
        g.players[0].battle.push(inst(3, &["T-BLK"])); // non-trait
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 2, 2000 + 1000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 2),
            2000 + 1000,
            "[DigiPolice] +1000"
        );
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 3, 5000);
        assert_eq!(
            crate::effective_dp(&g, &reg, 3),
            5000,
            "non-trait unchanged"
        );
    }

    // box1 [When Digivolving]: digivolving into Sealsdramon also offers the trash-return for
    // ＜Rush＞ + ＜Unblockable＞.
    #[test]
    fn when_digivolving_pays_three_for_rush_and_unblockable() {
        static BLACK3: CardDef = CardDef {
            number: "T-B3",
            name: "Black3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BRIG, &POLICE, &FILLER, &BLACK3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 2; // digivolve cost 2
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B3"]));
        g.players[0].hand = vec!["BT16-054".into()];
        g.players[0].trash = vec![
            "T-BRIG".into(),
            "T-POL".into(),
            "T-BRIG".into(),
            "T-FIL".into(),
        ];
        let deck_before = g.players[0].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
        );
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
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
                _ => {
                    crate::cards::common::resume_with_placement_order(&mut e, Answer::Iids(vec![]))
                }
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].deck.len(),
            deck_before + 3,
            "3 trait cards returned to deck top"
        );
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("self on field");
        assert!(
            has_keyword(c, &reg, me.iid, Property::Rush),
            "self gained ＜Rush＞"
        );
        assert!(
            me.buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Restrict(Restriction::Unblockable)),
            "self became unblockable"
        );
    }
}
