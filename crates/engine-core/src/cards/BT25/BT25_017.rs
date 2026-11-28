//! BT25-017 Flaremon（フレアモン） — digimon / red / Lv.5 / DP 7000 / play 6 / Ultimate / Vaccine / [Beastkin]·[Iliad]·[TS].
//! Digivolve: colors red·blue; cost 3; level 4.
//! Effect: [特殊進化] 〔進化〕特徴「TS」を持つLv.4:コスト3
//! 【登場時】【進化時】このデジモンでアタックできる。その後、自分の手札1枚を破棄することで、DP7000以下の相手のデジモン1体を消滅させる。【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが青なら、このデジモンを手札の「アポロモン」に支払うコスト-2で進化できる。
//! Inherited: ≪Sアタック+1≫（このデジモンがチェックする枚数+1）
//! Security: (none)

use crate::card_query::catalog::bt25_017 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_017::DELETE_PICK;
use crate::decision::prompt::catalog::bt25_017::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt25_017::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt25_017::TRASH_GATE;
use crate::decision::prompt::catalog::bt25_017::TRASH_PICK;

/// `[On Play]`/`[When Digivolving]`: this Digimon may attack (built-in decline); then by
/// trashing 1 hand card, delete 1 opponent Digimon with 7000 DP or less.
static ATTACK_THEN_TRASH_DELETE_STAGES: EffectStage = EffectStage::Then {
    run: |ctx, _| {
        let Some(me) = ctx.self_iid.clone() else {
            return Ok(vec![]);
        };
        let mut ops: Vec<Op> = Vec::new();
        // "This Digimon may attack." — the op's target choice includes a decline (Q4297 idiom);
        // skipped while already inside an attack (Q2698 idiom).
        if ctx.game.current_attack().is_none() {
            ops.push(Op::OptionalDigimonAttack {
                attacker: me,
                scope: OptionalAttackScope::Any,
                end_of_turn: false,
            });
        }

        Ok(ops)
    },
    next: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let Some(t) = ctx.pick_digimon_prompt(
                Filter::opponent_digimon()
                    .max_dp(CardNumber::new(7000_i32).plus(ctx.dp_deletion_cap_bonus())),
                false,
                &DELETE_PICK,
            )?
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
        }),
    }),
};

/// `[Your Turn]` (`When::WhenPlayedOrYouDigivolve`): a blue Digimon of yours was played or
/// digivolved → this Digimon may digivolve into [Apollomon] in the hand at cost −2.
fn blue_observer_digivolve(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "your Digimon are played or digivolve" — scope the event's subject to YOUR side (M4 idiom).
    if !your_played_or_digivolved(ctx).into_iter().any(|iid| {
        ctx.game.is_field_digimon(ctx.registry, &iid)
            && ctx
                .game
                .effective_colors(ctx.registry, &iid)
                .contains(&Color::Blue)
    }) {
        return Ok(Outcome::Nothing);
    }
    // [Apollomon] = bare-bracket exact name (§2-3-1-2, alias-aware) this Digimon can digivolve into.
    let cands: Vec<usize> = ctx.blast_digivolve_candidates(&me, CardZone::Hand, &|d| {
        d.printed_card_type() == CardType::Digimon && query::NAME_EXACT_APOLLOMON.matches(&d)
    });
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(&pick) = ctx
            .pick_from_cards_prompt(
                cands
                    .iter()
                    .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
                    .collect(),
                1,
                1,
                &DIGIVOLVE_PICK,
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(into) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
            target: me,
            hand_index: into,
            payment: Payment::PrintedCost { discount: 2 },
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-017",
    name: "フレアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // The printed dual-colour requirement = two single-colour OR lines (§4-24).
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
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEASTKIN,
        crate::TypeTrait::ILIAD,
        crate::TypeTrait::TS,
    ],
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
                "[On Play] [When Digivolving] This Digimon may attack. Then, by trashing 1 card in your hand, delete 1 of your opponent's Digimon with 7000 DP or less.",
                "【登場時】【進化時】このデジモンでアタックできる。その後、自分の手札1枚を破棄することで、DP7000以下の相手のデジモン1体を消滅させる。",
                "【登場時】【進化時】可使用此數碼寶貝進行攻擊。之後，廢除我方手牌1張，並消滅對方1隻DP值7000以下的數碼寶貝。",
                "【登场时】【进化时】可以用此数码宝贝进行攻击。此后，可丢弃我方的1张手牌，并消灭对方1只DP不高于7000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When your Digimon are played or digivolve, if any of them are blue, this Digimon may digivolve into [Apollomon] in the hand with the cost reduced by 2.",
                "【自分のターン】自分のデジモンが登場/進化したとき、そのデジモンが青なら、このデジモンを手札の「アポロモン」に支払うコスト-2で進化できる。",
                "【我方回合】我方數碼寶貝登場/進化時，若該數碼寶貝為藍色，此數碼寶貝可以耗費消耗值-2進化成手牌中的「阿波羅獸」。",
                "【我方的回合】当我方的数码宝贝登场/进化时，若该数码宝贝为蓝色，则可以将此数码宝贝以需支付的费用-2进化成手牌中的“阿波罗兽”。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ATTACK_THEN_TRASH_DELETE_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ATTACK_THEN_TRASH_DELETE_STAGES,
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| blue_observer_digivolve(ctx),
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::SecurityAttack(1))],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Apollomon]-named Lv.6 whose special line (Lv.5 w/[TS]: Cost 3) accepts Flaremon.
    static APOLLO: CardDef = CardDef {
        number: "T-APO",
        name: "アポロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        digivolve: &[DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static BLUE3: CardDef = CardDef {
        number: "T-BLU",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static RED3: CardDef = CardDef {
        number: "T-RED",
        name: "Redmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static OPP7K: CardDef = CardDef {
        number: "T-OPP7",
        name: "Opp7kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP8K: CardDef = CardDef {
        number: "T-OPP8",
        name: "Opp8kmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: the attack is declined (mode 0), the trash cost is paid, the ≤7000 Digimon dies
    // (the 8000 one is out of range).
    #[test]
    fn on_play_trash_cost_deletes_up_to_7000() {
        let reg = Registry::new(vec![&CARD, &OPP7K, &OPP8K, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-017".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"]));
        g.players[1].battle.push(inst(11, &["T-OPP8"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the trash cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤7000 Digimon is a candidate");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was trashed (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤7000 Digimon died"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the 8000 one stayed"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Flaremon also offers the attack-then-
    // trash-delete box.
    #[test]
    fn when_digivolving_trash_cost_deletes_up_to_7000() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &OPP7K, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"]));
        g.players[0].hand = vec!["BT25-017".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // pay the trash cost
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.is_empty(),
            "the hand card was trashed (the cost)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the ≤7000 Digimon died"
        );
    }

    // Declining the trash gate: nothing is trashed, nothing dies.
    #[test]
    fn declining_the_trash_gate_skips_the_delete() {
        let reg = Registry::new(vec![&CARD, &OPP7K, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-017".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(10, &["T-OPP7"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the cost
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // decline the attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert_eq!(c.players[0].hand.len(), 1, "no trash without the gate");
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "no delete without the cost"
        );
    }

    // [Your Turn] observer: playing a BLUE Digimon lets Flaremon digivolve into the hand
    // [Apollomon] at cost 3 − 2 = 1.
    #[test]
    fn blue_play_offers_discounted_apollomon() {
        let reg = Registry::new(vec![&CARD, &APOLLO, &BLUE3, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-017"]));
        g.players[0].hand = vec!["T-BLU".into(), "T-APO".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top().map(String::as_str)),
            Some("T-APO"),
            "Flaremon digivolved into [Apollomon]"
        );
        // 10 − 2 (Bluemon play) − 1 (digivolve: 3 − 2) = 7.
        assert_eq!(c.memory, 7, "the digivolve cost 3 was paid with −2");
    }

    // A red (non-blue) play never opens the digivolve window.
    #[test]
    fn red_play_is_silent() {
        let reg = Registry::new(vec![&CARD, &APOLLO, &RED3, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-017"]));
        g.players[0].hand = vec!["T-RED".into(), "T-APO".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            assert_ne!(
                d.prompt.label.as_ref(),
                Some(DIGIVOLVE_GATE.text()),
                "no digivolve offer for a non-blue play"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APO"),
            "[Apollomon] stayed in hand"
        );
    }
}
