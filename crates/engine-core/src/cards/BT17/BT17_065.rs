//! BT17-065 DexDorugamon（デクスドルガモン） — Digimon / Purple·Black / Lv.4 / DP 6000 / play 6 / Champion / Virus /
//!   [Undead]·[X Antibody]·[SoC].
//! Digivolve: Purple·Black Lv.3: Cost 3.
//! [Effect] [Special Digivolution Condition] [Digivolve] [Dorugamon]: Cost 0
//!   [Trash] [All Turns] When one of your [Dorugamon] would be deleted, by digivolving it into this
//!     card without paying the cost, prevent that deletion.
//!   [When Digivolving] Trash 1 card in your hand. Then, ＜Draw 1＞. If [Dorugamon] is in this Digimon's
//!     digivolution cards or this digivolved from the trash, delete 1 of your opponent's Digimon with a
//!     play cost of 4 or less instead.
//! [Inherited] ＜Reboot＞ (This Digimon also unsuspends during your opponent's unsuspend phase.)
//! [Security] (none)
//!
//! Q&A references: Q2817, Q2818, Q2819, Q2820.

use crate::card_query::catalog::bt17_065 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_065::DELETE_PICK;
use crate::decision::prompt::catalog::bt17_065::HAND_TRASH_PICK;
use crate::decision::prompt::catalog::bt17_065::TRASH_PREVENT;

static TRASH_PREVENT_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&TRASH_PREVENT),
    payment: CostPlan::One(CostPart::Digivolve {
        host: CostPlacementHost::Field {
            candidates: |ctx| {
                common::trash_prevent_targets(ctx, &crate::card_query::catalog::bt17_065::PRINTED_1)
            },
            prompt: &common::TRASH_PREVENT_PICK,
            auto_single: true,
        },
        card: CostEvolutionCard::ThisTrash,
        payment: &Payment::WithoutPaying,
    }),
    benefit: &EffectStage::Process(|_, input| {
        let Some(target) = input.paid().and_then(|paid| paid.field_target(0)) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::replace(Replace::PreventLeaves {
            targets: vec![target],
        }))
    }),
});

/// Whether [Dorugamon] is among THIS Digimon's digivolution cards (the under-cards, below the top).
fn dorugamon_under(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .any(|(_, d)| query::PRINTED_1.matches(&d))
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Trash 1 card in your hand." — mandatory (when the hand is non-empty).
    let hand_len = ctx.game.own_hand().len();
    if hand_len > 0 {
        let opts: Vec<CardId> = ctx.game.own_hand().to_vec();
        if let Some(&idx) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &HAND_TRASH_PICK)?
            .first()
        {
            ops.push(Op::TrashFromHand {
                player: p,
                indices: vec![idx],
            });
        }
    }
    if ops.is_empty() {
        return after_hand_trash(ctx, me);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, _| {
        after_hand_trash(ctx, me)
    }))
}

fn after_hand_trash(ctx: &Ctx, me: Iid) -> RunResult {
    let from_trash = matches!(
        ctx.event.clone(),
        Event::Digivolved {
            from_trash: true,
            ..
        }
    );
    if dorugamon_under(ctx, me) || from_trash {
        Ok(ctx
            .pick_digimon_prompt(
                Filter::opponent_digimon().max_play_cost(4),
                false,
                &DELETE_PICK,
            )?
            .map_or(Outcome::Nothing, |iid| {
                Outcome::Sequence(vec![Op::Delete { iid }])
            }))
    } else {
        Ok(Outcome::Sequence(vec![Op::Draw {
            player: ctx.controller,
            n: 1,
        }]))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT17-065",
    name: "デクスドルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Black],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Dorugamon]: Cost 0 (bare bracket = exact name).
        DigivolveReq {
            name_exact: Some("ドルガモン"),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::UNDEAD,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Trash 1 card in your hand. Then, ＜Draw 1＞. If [Dorugamon] is in this Digimon's digivolution cards or this digivolved from the trash, delete 1 of your opponent's Digimon with a play cost of 4 or less instead.",
                "【進化時】自分の手札を1枚破棄する。その後、≪1ドロー≫。このデジモンの進化元に「ドルガモン」があるか、トラッシュから進化していたなら、代わりに登場コスト4以下の相手のデジモン1体を消滅させる。",
                "【進化時】廢除我方手牌1張。之後，《1抽》。若此數碼寶貝的進化元中有「多路加獸」，或從廢卡區中進化，則替換成消滅對方1隻登場消耗值4以下的數碼寶貝。",
                "【进化时】丢弃我方的1张手牌。此后，《抽1张卡》。若此数码宝贝的进化源中存在“多路加兽”，或从废弃区中进化，则效果改为消灭对方1只登场费用不高于4的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [All Turns]",
                "[トラッシュ]【お互いのターン】",
                "［廢卡區］【雙方回合】",
                "[废弃区]【双方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [All Turns] When one of your [Dorugamon] would be deleted, by digivolving it into this card without paying the cost, prevent that deletion.",
                "[トラッシュ]【お互いのターン】自分の「ドルガモン」が消滅するとき、そのデジモンをこのカードにコストを支払わずに進化させることで、消滅しない。",
                "［廢卡區］【雙方回合】我方「多路加獸」即將消滅時，不需耗費消耗值將該數碼寶貝進化成這張卡片，即不會消滅。",
                "[废弃区]【双方的回合】当我方的“多路加兽”将要被消灭时，可不支付费用将该数码宝贝进化成此卡牌，并使其不会被消灭。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WouldLeaveBoard,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_PREVENT_STAGES,
            },
        ),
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
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Reboot)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DORUGAMON: CardDef = CardDef {
        number: "T-DGM",
        name: "ドルガモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 10;
        g.next_iid = 50;
        g
    }

    // A high-DP opponent attacker used to drive a REAL battle deletion of the defending Digimon.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // N1: a [Dorugamon] about to be deleted (loses a battle) → the trash DexDorugamon digivolves it
    // into itself, ABORTING the deletion (the §15-8-5 trash-zone prevent). Driven via a real attack.
    #[test]
    fn trash_dexdorugamon_prevents_dorugamon_deletion() {
        let reg = Registry::new(vec![&CARD, &DORUGAMON, &ATTACKER, &FILL]);
        let mut g = base_game();
        g.turn = 1; // opponent's (p1's) turn — p1 attacks
        g.memory = -10; // memory on the TURN player (p1) side so the turn does not auto-end
        g.players[0].battle.push(inst(9, &["T-DGM"])); // your Dorugamon (the leaver, DP 4000)
        g.players[0].battle.last_mut().expect("dorugamon").suspended = true; // legal attack target
        g.players[0].trash = vec!["BT17-065".into()]; // the [Trash] responder
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw source
        g.players[1].battle.push(inst(10, &["T-ATK"])); // 9000 attacker → would delete the 4000 Dorugamon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The trash-zone prevent's optional yes/no gate is answered YES (catch-all below),
                // digivolving the Dorugamon into the trash DexDorugamon, whose [When Digivolving]
                // then fires: mandatory "trash 1 hand card" (the §8-1-3-drawn filler); no ≤4 opp
                // target exists (the attacker is cost 7) so no delete pick surfaces.
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min.max(1))).collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The Dorugamon survives, now digivolved into DexDorugamon (top), trash card consumed.
        let (p, ix) = crate::find_instance(c, 9).expect("leaver still on board");
        assert_eq!(
            c.players[p].battle[ix].stack_top().map(String::as_str),
            Some("BT17-065"),
            "the Dorugamon digivolved into the trash DexDorugamon"
        );
        assert!(
            !c.players[0].trash.iter().any(|cc| cc == "BT17-065"),
            "the trash DexDorugamon was consumed by the prevent"
        );
    }

    // N1 revert-proof for the optional gate (Q2817 "If I use this card's [Trash] effect ... can I
    // prevent? Yes, you can" — the controller may DECLINE): answering the prevent yes/no with NO
    // lets the Dorugamon be deleted even though a DexDorugamon sits in the trash. Reverting the gate
    // (auto-prevent) makes this fail (the Dorugamon would survive).
    #[test]
    fn declining_trash_prevent_lets_dorugamon_die() {
        let reg = Registry::new(vec![&CARD, &DORUGAMON, &ATTACKER, &FILL]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(9, &["T-DGM"]));
        g.players[0].battle.last_mut().expect("dorugamon").suspended = true;
        g.players[0].trash = vec!["BT17-065".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if matches!(e.decision().unwrap().kind, DecisionKind::Optional { .. }) {
                r = e.answer_choice(Answer::Bool(false));
                continue;
            }
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.intent,
                        PickIntent::DigivolveCost
                    );
                    e.answer_choice(Answer::Number(0))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min.max(1))).collect(),
                )),
                // Decline the trash-prevent yes/no gate → no prevention.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            crate::find_instance(c, 9).is_none(),
            "declining the optional prevent lets the Dorugamon be deleted (Q2817)"
        );
        assert!(
            c.players[0].trash.iter().any(|cc| cc == "BT17-065"),
            "the trash DexDorugamon is untouched when the prevent is declined"
        );
    }

    // N1 revert-proof: with NO DexDorugamon in trash, the same battle deletion goes through.
    #[test]
    fn no_trash_responder_lets_dorugamon_die() {
        let reg = Registry::new(vec![&CARD, &DORUGAMON, &ATTACKER, &FILL]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10; // memory on the TURN player (p1) side so the turn does not auto-end
        g.players[0].battle.push(inst(9, &["T-DGM"]));
        g.players[0].battle.last_mut().expect("dorugamon").suspended = true;
        g.players[0].trash = Vec::new();
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 9),
            "no trash responder → the Dorugamon is deleted"
        );
    }

    // N1 scope: a NON-Dorugamon of yours losing a battle does NOT trigger the prevent.
    #[test]
    fn trash_responder_only_saves_dorugamon() {
        let reg = Registry::new(vec![&CARD, &DORUGAMON, &FILL, &ATTACKER]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10; // memory on the TURN player (p1) side so the turn does not auto-end
        g.players[0].battle.push(inst(9, &["T-FILL"])); // NOT a Dorugamon (DP 2000)
        g.players[0].battle.last_mut().expect("fillmon").suspended = true;
        g.players[0].trash = vec!["BT17-065".into()];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 9),
            "the prevent only fires for a [Dorugamon] — a Fillmon is deleted normally"
        );
    }

    // [When Digivolving] with [Dorugamon] under → trash 1 hand card, then DELETE an opp ≤4-cost (instead
    // of Draw 1). The Lv5/cost-7 opponent is not a target.
    #[test]
    fn when_digivolving_with_dorugamon_under_deletes() {
        let reg = Registry::new(vec![&CARD, &DORUGAMON, &OPP4, &OPP5, &FILL]);
        let mut g = base_game();
        // Dorugamon as a digivolution card under a Lv3 source → digivolve DexDorugamon onto it.
        g.players[0].battle.push(inst(1, &["T-DGM"]));
        g.players[0].hand = vec!["BT17-065".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        g.players[1].battle.push(inst(11, &["T-OPP5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                // The digivolve offers two lines (special [Dorugamon] cost-0 vs printed Lv.3 cost-3) —
                // pick mode 0 (the cost-0 special). Then the delete-opponent pick (max_play_cost 4)
                // is a ChooseDigimon resumed with iids; the hand-trash pick is ChooseCards.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(
                        e.game().players[0].trash,
                        vec!["T-FILL".to_string()],
                        "hand trash must land before the deletion question"
                    );
                    e.answer_choice(Answer::Iids(options.into_iter().take(1).collect()))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the cost-4 opponent Digimon was deleted (instead of Draw 1)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the cost-7 opponent Digimon was NOT a legal target"
        );
    }

    // [When Digivolving] WITHOUT [Dorugamon] under (and not from trash) → Draw 1 (no delete).
    #[test]
    fn when_digivolving_without_dorugamon_draws() {
        let reg = Registry::new(vec![&CARD, &FILL, &OPP4]);
        let mut g = base_game();
        // A non-Dorugamon Lv3 source → no [Dorugamon] under, hard-played digivolve (not from trash).
        g.players[0].battle.push(inst(1, &["T-FILL"]));
        g.players[0].hand = vec!["BT17-065".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 5];
        g.players[1].battle.push(inst(10, &["T-OPP4"]));
        let before_hand = 1; // after trashing 1 of the 2 hand cards + drawing 1 = 1 left
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no [Dorugamon] under → no delete (the opponent Digimon survives)"
        );
        // Drew 1 (the deck had fillers): hand = started 2, trashed 1 (→1), played BT17-065 already
        // consumed from hand at digivolve, drew 1 → net the draw replaces the played-out card.
        assert!(
            c.players[0].hand.len() >= before_hand,
            "Draw 1 fired (no delete branch)"
        );
    }

    // Inherited ＜Reboot＞ granted to the carrier while DexDorugamon is a digivolution card.
    #[test]
    fn inherited_grants_reboot() {
        let reg = Registry::new(vec![&CARD, &FILL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT17-065", "T-FILL"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Reboot));
    }

    /// "this card" in the trash is found by its NUMBER. A different card printed with the same
    /// name is a different card, and answering for it would digivolve the wrong print.
    #[test]
    fn a_same_named_card_in_the_trash_is_not_this_card() {
        static OTHER_DEXDORUGAMON: CardDef = CardDef {
            number: "T-DEXD2",
            name: "デクスドルガモン",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &CARD,
            &DORUGAMON,
            &ATTACKER,
            &FILL,
            &OTHER_DEXDORUGAMON,
        ]);
        let mut g = base_game();
        g.turn = 1;
        g.memory = -10;
        g.players[0].battle.push(inst(9, &["T-DGM"]));
        g.players[0].battle.last_mut().expect("dorugamon").suspended = true;
        // The same-named decoy sits AHEAD of this card, so a name read would take it.
        g.players[0].trash = vec!["T-DEXD2".into(), "BT17-065".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(10, &["T-ATK"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min.max(1))).collect(),
                )),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let (p, ix) = crate::find_instance(c, 9).expect("leaver still on board");
        assert_eq!(
            c.players[p].battle[ix].stack_top().map(String::as_str),
            Some("BT17-065"),
            "the prevent digivolved into THIS card, not the same-named decoy"
        );
        assert!(
            c.players[0].trash.iter().any(|cc| cc == "T-DEXD2"),
            "the decoy stayed in the trash"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Reboot);
    }
}
