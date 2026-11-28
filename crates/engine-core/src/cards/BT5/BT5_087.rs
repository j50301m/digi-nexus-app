//! BT5-087 Omnimon Zwart（オメガモン ズワルト） — White Digimon, Lv.7, DP 15000, play cost 15, Mega, [Holy Warrior],
//! Vaccine.
//! Digivolve: Black/Purple Lv.6: Cost 6.
//! Effect: [When Digivolving] Trash the top 3 cards of your deck. Then, you may play up to 2 black
//!           and/or purple Digimon cards with play costs of 8 or less from your trash without paying
//!           their memory costs.
//!         [When Attacking] You may return 1 level 6 Digimon card in this Digimon's digivolution
//!           cards to its owner's hand to delete 1 of your opponent's unsuspended Digimon with a
//!           play cost of 12 or less.
//! Inherited: (none)
//! Security: (none)
//!
//! - effect[0] `[When Digivolving]`: `Op::TrashTopDeck { n: 3 }` as step 1, then an "up to 2" mass
//!   free-play from the trash that mill produced (black/purple Digimon ≤8 play cost). Q1358/Q1359:
//!   the candidates are ANY matching trash card (the 3 just milled included), and the cap of 2 is
//!   combined across colours. An "up to N" mass pick is label-only, not gated.
//! - effect[1] `[When Attacking]`: optional — by returning one of this Digimon's OWN level-6
//!   digivolution cards to hand (`Op::ReturnDigivolutionCardToHand`), delete 1 opponent UNSUSPENDED
//!   Digimon with play cost ≤12 (`Op::Delete`). Single optional "you may" → labeled yes/no gate then
//!   the two mandatory picks (the under-card to return, the target to delete).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_087::ATK_GATE;
use crate::decision::prompt::catalog::bt5_087::DELETE_PICK;
use crate::decision::prompt::catalog::bt5_087::PLAY_PICK;
use crate::decision::prompt::catalog::bt5_087::RETURN_PICK;

fn black_or_purple_digimon_le8(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.is_play_cost_at_most(8)
        && (d.printed_colors().contains(&Color::Black)
            || d.printed_colors().contains(&Color::Purple))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::TrashTopDeck {
            player: ctx.controller,
            n: 3,
        }],
        |ctx, _applied| {
            let p = ctx.controller;
            // The colour gate is an OR (black OR purple) the single-`color` `CardFilter` can't
            // express, so build the candidate `(trash_index, card)` list by hand. Q1358: candidates
            // are ANY matching trash card — the 3 this effect just milled included (the primary
            // targets: you mill to dig for playables).
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(black_or_purple_digimon_le8))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            // "up to 2" = a label-only MASS pick (0..=2), not a gate.
            let picked = ctx.for_play(
                ctx.controller,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 0, 2, &PLAY_PICK),
            )?;
            // Map back to trash positions, then play high→low so each removal at apply time leaves
            // the next chosen index valid (BT2-080 idiom).
            let mut idxs: Vec<usize> = picked
                .into_iter()
                .filter_map(|j| cands.get(j).map(|(i, _)| *i))
                .collect();
            idxs.sort_unstable_by(|a, b| b.cmp(a));
            let ops: Vec<Op> = Simultaneous::PlayWithoutPaying {
                sources: idxs
                    .into_iter()
                    .map(|index| PlaySource::Zone {
                        player: p,
                        zone: Zone::Trash,
                        index,
                    })
                    .collect(),
                trigger_on_play: true,
                enters_suspended: false,
                then_grant: None,
            }
            .into_ops();
            Ok(if ops.is_empty() {
                Outcome::Nothing
            } else {
                Outcome::Sequence(ops)
            })
        },
    ))
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&ATK_GATE),
    payment: CostPlan::One(CostPart::ReturnDigivolution {
        host: CostPlacementHost::This,
        accept: |d| d.printed_card_type() == CardType::Digimon && d.printed_level().equal_to(6),
        prompt: &RETURN_PICK,
        to_deck_bottom: false,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let delete_filter = Filter::opponent_digimon()
            .suspended(false)
            .max_play_cost(12);

        let Some(target) = ctx.pick_digimon_prompt(delete_filter, false, &DELETE_PICK)? else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "BT5-087",
    name: "オメガモン ズワルト",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(15000),
    play_cost: CardNumber::new(15),
    // Official "BlackPurple 6 from Lv.6" = a [Black] Lv.6 OR a [Purple] Lv.6 source (two
    // ALTERNATIVE single-colour lines, per BT3-112's `[red,black]`=OR convention) — NOT one source
    // that must be BOTH (`colors: &[Black, Purple]` in ONE req means AND).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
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
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::HOLY_WARRIOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash the top 3 cards of your deck. Then, you may play up to 2 black and/or purple Digimon cards with play costs of 8 or less from your trash without paying their memory costs.",
                "【進化時】自分のデッキの上から3枚破棄する。その後、自分のトラッシュから、黒か紫の登場コスト8以下のデジモンカード2枚までをコストを支払わずに登場できる。",
                "【進化時】從我方卡組最上面廢除3張卡片。之後，從我方廢卡區中，至多2張黒色或紫色登場消耗值8以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】丢弃我方卡组最上方的3张卡牌。此后，可以从我方的废弃区中，不支付费用登场最多2张登场费用不高于8的黑色或紫色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may return 1 level 6 Digimon card in this Digimon's digivolution cards to its owner's hand to delete 1 of your opponent's unsuspended Digimon with a play cost of 12 or less.",
                "【アタック時】このデジモンの進化元のLv.6のデジモンカード1枚を手札に戻すことで、登場コスト12以下のアクティブ状態の相手のデジモン1体を消滅させる。",
                "【攻擊時】將1張此數碼寶貝的進化元中Lv.6的數碼寶貝卡放回手牌，並消滅對方1隻登場消耗值12以下活動狀態的數碼寶貝。",
                "【攻击时】可将此数码宝贝进化源中的1张Lv.6数码宝贝卡牌放回到手牌中，消灭对方1只登场费用不高于12的处于活跃状态的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLK6: CardDef = CardDef {
        number: "T-B6",
        name: "Blacksixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static PUR5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Sixmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // box1: trash top 3, then a single "up to 2" mass pick plays 2 matching Digimon from trash free.
    #[test]
    fn when_digivolving_mills_and_plays_two_from_trash() {
        let reg = Registry::new(vec![&CARD, &BLK6, &PUR5, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-L6"])); // the Lv.6 base
        g.players[0].hand = vec!["BT5-087".into()];
        g.players[0].deck = vec!["X".into(), "Y".into(), "Z".into()]; // milled
        // Trash: a black ≤8 + purple ≤8 (both candidates) — the combined cap-2 plays both (Q1359).
        g.players[0].trash = vec!["T-B6".into(), "T-P5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // digivolve line
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0, 1])), // both
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 0, "3 cards milled");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-B6")),
            "the black Digimon was played from trash for free"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "the purple Digimon was played from trash for free (combined cap of 2, Q1359)"
        );
    }

    // box1 regression (Q1358): a card MILLED by this same effect is a valid play target — the
    // look-ahead must offer it even with an empty pre-mill trash.
    #[test]
    fn plays_a_just_milled_card() {
        let reg = Registry::new(vec![&CARD, &PUR5, &LV6]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 8;
        g.next_iid = 100;
        g.players[0].battle.push(stack_of(1, &["T-L6"]));
        g.players[0].hand = vec!["BT5-087".into()];
        // Deck (tail = top): "D" is consumed by the §8-1-3 digivolve draw; THEN the top-3 milled are
        // T-P5 / Y / X — so the qualifying purple ≤8 (T-P5) is a MILLED card, selectable via look-ahead.
        g.players[0].deck = vec!["X".into(), "Y".into(), "T-P5".into(), "D".into()];
        g.players[0].trash = Vec::new(); // empty pre-mill trash → the only candidate is the milled card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert!(
                        options.contains(&"T-P5".to_string()),
                        "the just-milled purple is selectable"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].deck.len(), 0, "3 milled");
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-P5")),
            "the just-milled purple Digimon was played from trash"
        );
    }

    // box2: returning a Lv.6 under-card deletes an opponent unsuspended ≤12 Digimon.
    #[test]
    fn when_attacking_returns_lv6_and_deletes() {
        let reg = Registry::new(vec![&CARD, &LV6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        // Omnimon Zwart over a Lv.6 digivolution card.
        let mut atk = stack_of(1, &["T-L6", "BT5-087"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-OPP"])); // unsuspended ≤12 target
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // return the Lv.6
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opponent Digimon deleted"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-L6"),
            "the Lv.6 returned to hand"
        );
        let omni = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            omni.stack(),
            vec!["BT5-087".to_string()],
            "the under-card left the stack"
        );
    }

    // §15-7-5 (ruling 99): the return is offered when the opponent fields no unsuspended ≤12
    // Digimon — the delete half then finds nothing. The Lv.6 under-card really reaches the hand
    // (which is why a player might want to pay) and no §15-7-2 line is emitted.
    #[test]
    fn the_return_gate_is_offered_with_no_eligible_opponent() {
        let reg = Registry::new(vec![&CARD, &LV6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 3;
        let mut atk = stack_of(1, &["T-L6", "BT5-087"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        // The opponent's only Digimon is SUSPENDED — never a target for this delete.
        let mut foe = stack_of(10, &["T-OPP"]);
        foe.suspended = true;
        g.players[1].battle.push(foe);
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::AwaitDecision,
            "the return cost is payable, so the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-L6"),
            "the cost really was paid — the Lv.6 reached the hand"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the suspended opponent was never a target"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // Regression (§4-19-1): the returned Lv.6 under-card can be an ACE — its ＜Overflow (-4)＞
    // must fire exactly once as it moves from under a card to the hand
    // (`return_digivolution_card_to_hand` used to skip the choke entirely). Memory 10 → 6,
    // both values far from the ±10 clamp so a missing (or doubled) deduction cannot be masked.
    #[test]
    fn when_attacking_returned_ace_under_card_fires_overflow() {
        let ace = crate::cards::card("BT21-051").expect("BT21-051 registered");
        let reg = Registry::new(vec![&CARD, &OPP, ace]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 10;
        let mut atk = stack_of(1, &["BT21-051", "BT5-087"]);
        atk.entered_turn = 0;
        g.players[0].battle.push(atk);
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // the ACE
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"BT21-051".to_string()),
            "the ACE under-card reached the hand"
        );
        assert_eq!(c.memory, 6, "＜Overflow (-4)＞ fired exactly once (10 → 6)");
        let mem: Vec<i32> = e
            .events()
            .iter()
            .filter_map(|ev| match ev {
                ClientEvent::MemoryChanged { to } => Some(*to),
                _ => None,
            })
            .collect();
        assert_eq!(mem, vec![6], "exactly ONE MemoryChanged (the Overflow)");
    }

    // §15-1-6 (A−) / Q749 (A): the free-play pool is the trash the mill produced. Matching Digimon
    // sitting on top of the DECK are not candidates until they are really in the trash.
    #[test]
    fn the_play_pool_is_the_trash_not_the_deck_about_to_be_milled() {
        let reg = Registry::new(vec![&CARD, &BLK6, &PUR5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.players[0].trash = vec![];
        g.players[0].deck = vec!["T-B6".into(), "T-P5".into(), "T-B6".into()];
        let answers: [Answer; 0] = [];
        let ctx = Ctx::test_new(
            &g,
            &reg,
            Some(1),
            Some("BT5-087".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        );
        let crate::OutcomeData::ThenSequence { ops, then } =
            when_digivolving(&ctx).expect("no pause")
        else {
            panic!("expected the two-step mill-then-play shape");
        };
        assert!(matches!(
            ops.as_slice(),
            [crate::OpData::TrashTopDeck { player: 0, n: 3 }]
        ));
        assert!(
            matches!(
                then(
                    &ctx,
                    &crate::AppliedData::test_from_reports(vec![crate::OpReportData::Took])
                )
                .expect("no pause"),
                crate::OutcomeData::Nothing
            ),
            "cards still in the deck are not free-play candidates"
        );
    }
}
