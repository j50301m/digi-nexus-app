//! BT19-101 ZeedMillenniummon（ズィードミレニアモン） — Digimon / Red·Purple·Black / Lv.7 / DP 16000 / play cost 16 / Mega /
//!   Virus / [Wicked God].
//! Digivolve: Red/Purple/Black Lv.6: Cost 6 (the printed multi-colour requirement → THREE single-colour
//!   OR lines, §4-24 — NEVER one `&[Red,Purple,Black]` AND line) PLUS [Special Digivolution Condition]
//!   [Digivolve] [MoonMillenniummon]: Cost 2.
//! [Effect]
//!   ＜Overclock ([Composite] Trait)＞ (At the end of your turn, by deleting 1 of your Tokens or other
//!   [Composite] trait Digimon, this Digimon attacks a player without suspending.)
//!   [On Play] [When Digivolving] [When Attacking] By returning 1 Digimon card from your opponent's
//!   trash to the top of the deck, return 1 of their Digimon to the bottom of the deck.
//!   [All Turns] This Digimon with no digivolution cards can't suspend and isn't affected by your
//!   opponent's effects.
//! [Inherited] (none)
//! [Security] (none)
//!
//! Q&A references: Q3185.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_101::BOUNCE_PICK;
use crate::decision::prompt::catalog::bt19_101::RETURN_GATE;
use crate::decision::prompt::catalog::bt19_101::RETURN_TRASH_PICK;

/// `[On Play]` / `[When Digivolving]` / `[When Attacking]`: by returning 1 opponent-trash Digimon to
/// their deck TOP, return 1 of the opponent's field Digimon to their deck BOTTOM.
static RETURN_TRASH_THEN_BOUNCE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&RETURN_GATE),
    payment: CostPlan::One(CostPart::ReturnTrashToDeck {
        auto_all: false,
        opponent: true,
        accept: |d| d.printed_card_type() == CardType::Digimon,
        count: CostCardCount::Exact(1),
        prompt: &RETURN_TRASH_PICK,
        position: CostPlacementPosition::Top,
    }),
    benefit: &EffectStage::Process(|ctx, _input| {
        {
            // §15-7-2 / §15-8-3-7: the Digimon to bounce is chosen on the post-cost board.
            let opp_digi = ctx.all_digimons(Filter::opponent_digimon());
            if opp_digi.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let Some(bounce) = ctx
                .pick_from_iids_prompt(opp_digi, 1, 1, &BOUNCE_PICK)?
                .first()
                .cloned()
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                iid: bounce,
                top: false,
            }]))
        }
    }),
});

/// `[All Turns]` persistent: while this Digimon has no digivolution cards, it can't suspend and isn't
/// affected by the opponent's effects.
fn no_digivolution_lock_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .map_or(0, |instance| instance.digivolution_len())
        == 0
}

pub static CARD: CardDef = CardDef {
    number: "BT19-101",
    name: "ズィードミレニアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(16000),
    play_cost: CardNumber::new(16),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [MoonMillenniummon]: Cost 2.
        DigivolveReq {
            cost: 2,
            name_exact: Some("ムーンミレニアモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WICKED_GOD],
    properties: &[Property::Overclock {
        trait_: "合成型"
    }],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0, 1, 2],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving] [When Attacking]",
            "【登場時】【進化時】【アタック時】",
            "【登場時】【進化時】【攻擊時】",
            "【登场时】【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] [When Attacking] By returning 1 Digimon card from your opponent's trash to the top of the deck, return 1 of their Digimon to the bottom of the deck.",
            "【登場時】【進化時】【アタック時】相手のトラッシュから、デジモンカード1枚をデッキの上に戻すことで、相手のデジモン1体をデッキの下に戻す。",
            "【登場時】【進化時】【攻擊時】從對方廢卡區中，將1張數碼寶貝卡放回卡組上面，並將對方1隻的數碼寶貝放回卡組下面。",
            "【登场时】【进化时】【攻击时】可从对方的废弃区中，将1张数码宝贝卡牌放回到其卡组最上方，并将对方的1只数码宝贝放回到其卡组最下方。",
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
                stages: &RETURN_TRASH_THEN_BOUNCE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_TRASH_THEN_BOUNCE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &RETURN_TRASH_THEN_BOUNCE_STAGES,
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: no_digivolution_lock_condition,
            grants: &[
                Modifier::Restrict(Restriction::Suspend),
                Modifier::Immune(Immunity::OpponentAllEffects),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MOON: CardDef = CardDef {
        number: "T-MOON",
        name: "ムーンミレニアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(7),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(20),
        traits: &[crate::TypeTrait::WICKED_GOD],
        ..CardDef::EMPTY
    };
    static OPPDIGI: CardDef = CardDef {
        number: "T-OD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPPFIELD: CardDef = CardDef {
        number: "T-OF",
        name: "OppFieldmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn digivolve_lines_and_overclock() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ムーンミレニアモン") && r.cost == 2)
        );
        // The printed multi-colour requirement is THREE single-colour OR lines (never one AND line).
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        for c in [Color::Red, Color::Purple, Color::Black] {
            assert!(
                CARD.digivolve
                    .iter()
                    .any(|r| r.colors == [c] && r.level == Some(6) && r.cost == 6)
            );
        }
        assert!(CARD.properties.contains(&Property::Overclock {
            trait_: "合成型"
        }));
    }

    #[test]
    fn no_digivolution_cards_locks_suspend_and_immunizes() {
        let reg = Registry::new(vec![&CARD, &MOON]);
        let mut g = Game::new();
        g.next_iid = 10;
        // A bare ZeedMillenniummon (no digivolution cards) → locked.
        g.players[0].battle.push(stack_of(1, &["BT19-101"]));
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Suspend)),
            "can't suspend"
        );
        assert!(
            mods.contains(&Modifier::Immune(Immunity::OpponentAllEffects)),
            "isn't affected by opponent's effects"
        );
        // With a digivolution card (MoonMillenniummon under it) → NOT locked.
        g.players[0].battle.clear();
        g.players[0]
            .battle
            .push(stack_of(2, &["T-MOON", "BT19-101"]));
        let mods2 = crate::collect_modifiers(&g, &reg, 2);
        assert!(!mods2.contains(&Modifier::Restrict(Restriction::Suspend)));
        assert!(!mods2.contains(&Modifier::Immune(Immunity::OpponentAllEffects)));
    }

    // effect[0] [On Play]: same return-trash-then-bounce body, driven by a direct hand play.
    #[test]
    fn on_play_returns_trash_and_bounces() {
        let reg = Registry::new(vec![&CARD, &OPPDIGI, &OPPFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 16;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-101".into()];
        g.players[1].trash = vec!["T-OD".into()];
        g.players[1].battle.push(stack_of(20, &["T-OF"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-OD"),
            "opp trash Digimon left the trash via [On Play]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp field Digimon bounced"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 2,
            "both cards entered the opp deck"
        );
    }

    // §15-7-5: with nothing on the opponent's field to bounce, the mandatory cost is STILL paid —
    // the trash Digimon goes back to their deck top and no "processing condition unmet" is reported.
    #[test]
    fn the_cost_is_paid_with_no_opponent_digimon_to_bounce() {
        let reg = Registry::new(vec![&CARD, &OPPDIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 16;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-101".into()];
        g.players[1].trash = vec!["T-OD".into()];
        // p1 has no field Digimon at all.
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-OD"),
            "the cost was really paid"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 1,
            "only the cost card entered the opponent's deck"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was paid, so no processing-condition-unmet"
        );
    }

    // §15-7-4: declining the gate returns nothing — the opponent's trash and field are untouched.
    #[test]
    fn declining_the_return_gate_pays_nothing() {
        let reg = Registry::new(vec![&CARD, &OPPDIGI, &OPPFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 16;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT19-101".into()];
        g.players[1].trash = vec!["T-OD".into()]; // a payable cost
        g.players[1].battle.push(stack_of(20, &["T-OF"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)), // decline the gate
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-OD"),
            "the cost card stayed in the opponent's trash"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the opponent's Digimon stayed on the field"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before,
            "nothing entered the opponent's deck"
        );
    }

    // effect[2] [When Attacking]: same body, driven by a real attack.
    #[test]
    fn when_attacking_returns_trash_and_bounces() {
        static SEC_FILLER: CardDef = CardDef {
            number: "T-SECFILL",
            name: "SecFillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &MOON, &OPPDIGI, &OPPFIELD, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        // A digivolution card underneath, so the persistent "no digivolution cards → can't suspend"
        // lock does NOT apply (otherwise a normal suspending attack would be illegal).
        g.players[0]
            .battle
            .push(stack_of(1, &["T-MOON", "BT19-101"]));
        g.players[1].trash = vec!["T-OD".into()];
        g.players[1].battle.push(stack_of(20, &["T-OF"]));
        g.players[1].security = vec![SecCard::down("T-SECFILL".into())];
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-OD"),
            "opp trash Digimon left the trash via [When Attacking]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp field Digimon bounced"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 2,
            "both cards entered the opp deck"
        );
    }

    #[test]
    fn special_digivolve_from_moon_returns_trash_and_bounces() {
        let reg = Registry::new(vec![&CARD, &MOON, &OPPDIGI, &OPPFIELD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 50;
        // Source = MoonMillenniummon (iid 1) → ZeedMillenniummon via the special name_exact line (cost 2).
        g.players[0].battle.push(stack_of(1, &["T-MOON"]));
        g.players[0].hand = vec!["BT19-101".into()];
        g.players[0].deck = vec!["T-MOON".into()]; // §8-1-3 draw
        // Opponent: a Digimon in trash (cost candidate) + a field Digimon (bounce target).
        g.players[1].trash = vec!["T-OD".into()];
        g.players[1].battle.push(stack_of(20, &["T-OF"]));
        let opp_deck_before = g.players[1].deck.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])), // opp trash Digimon
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])), // bounce target
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The opp trash Digimon went to the opp deck top.
        assert!(
            !c.players[1].trash.iter().any(|x| x == "T-OD"),
            "opp trash Digimon left the trash"
        );
        assert_eq!(
            c.players[1].deck.last().map(|card| card.as_str()),
            Some("T-OD"),
            "to the opp deck TOP"
        );
        // The opp field Digimon was bounced to the opp deck bottom.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 20),
            "opp field Digimon bounced"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-OF"),
            "to the opp deck BOTTOM"
        );
        assert_eq!(
            c.players[1].deck.len(),
            opp_deck_before + 2,
            "both cards entered the opp deck"
        );
    }
}
