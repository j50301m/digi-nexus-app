//! BT14-102 Angemon（エンジェモン） — Digimon / Yellow / Lv.4 / DP 6000 / play 6 / Champion / [Angel] / Vaccine
//! Digivolve: Yellow Lv.3: Cost 3.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve][Patamon]: Cost 2
//!   [When Attacking] By deleting this Digimon, activate 1 of the effects below:
//!     ・Place 1 of your opponent's Digimon with the [Virus] trait at the bottom of their security stack.
//!     ・1 of your opponent's Digimon gets -5000 DP for the turn.
//!   [On Deletion] Place this card at the bottom of your security stack. Then, if you have a Tamer,
//!     you may hatch in your breeding area.
//! [Inherited]
//!   [On Deletion] Place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your
//!     security stack.
//! [Security] (none)
//!
//! References: Q2485, Q2486, Q2487, Q2488, §3-1-3-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt14_102::ATTACK_GATE;
use crate::decision::prompt::catalog::bt14_102::HATCH_GATE;
use crate::decision::prompt::catalog::bt14_102::INHERITED_PLACE_GATE;
use crate::decision::prompt::catalog::bt14_102::INHERITED_PLACE_PICK;
use crate::decision::prompt::catalog::bt14_102::MINUS_PICK;
use crate::decision::prompt::catalog::bt14_102::MODE_DP_MINUS;
use crate::decision::prompt::catalog::bt14_102::MODE_PROMPT;
use crate::decision::prompt::catalog::bt14_102::MODE_VIRUS_PLACE;
use crate::decision::prompt::catalog::bt14_102::VIRUS_PLACE_PICK;

/// A yellow card with the [Vaccine] trait (the inherited [On Deletion] place-from-hand candidate).
fn yellow_vaccine(d: LiveCard<'_>) -> bool {
    d.printed_colors().contains(&Color::Yellow)
        && crate::card_query::catalog::bt14_102::TRAIT_EXACT_1.matches(&d)
}

static WHEN_ATTACKING_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&ATTACK_GATE),
        payment: CostPlan::One(CostPart::DeleteSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let mut ops: Vec<Op> = Vec::new();
            let mode = ctx.pick_mode_prompt(&[&MODE_VIRUS_PLACE, &MODE_DP_MINUS], &MODE_PROMPT)?;
            if mode == 0 {
                // "Place 1 of your opponent's Digimon with the [Virus] trait at the bottom of
                // their security." §2-3-2 makes the [Virus] attribute cell a trait, so one
                // `base_traits` read answers it. The hand-built iid list is a leftover from
                // when it could not: `Filter::with_trait("ウィルス種")` now routes through
                // `base_traits` and would express this directly.
                let cands: Vec<Iid> = ctx
                    .all_digimons(Filter::opponent_digimon())
                    .into_iter()
                    .filter(|iid| {
                        top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                            crate::card_query::catalog::bt14_102::TRAIT_EXACT_2.matches(&d)
                        })
                    })
                    .collect();
                if let Some(target) = ctx
                    .pick_from_iids_prompt(cands, 1, 1, &VIRUS_PLACE_PICK)?
                    .first()
                    .cloned()
                {
                    ops.push(Op::FieldToSecurity {
                        iid: target,
                        top: false,
                        face_up: false,
                    }); // bottom = §13-check side last
                }
            } else {
                // "1 of your opponent's Digimon gets -5000 DP for the turn."
                if let Some(target) =
                    ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS_PICK)?
                {
                    ops.push(Op::ModifyDp {
                        iid: target,
                        delta: -5000,
                        duration: Duration::ThisTurn,
                    });
                }
            }
            Ok(Outcome::Sequence(ops))
        }),
    }),
};

fn on_deletion(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // Use the original source; another same-number copy cannot replace it.
    if let Some(index) = ctx.source_trash_index() {
        ops.push(Op::ToSecurityFromTrash {
            player: p,
            index,
            top: false,
            face_up: false,
        });
    }
    if ops.is_empty() {
        return may_hatch(ctx);
    }
    Ok(Outcome::then_sequence(ops, |ctx, _| may_hatch(ctx)))
}

fn may_hatch(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops = Vec::new();
    // "Then, if you have a Tamer, you may hatch in your breeding area." (Q2486 — blocked when breeding
    // is occupied; `Op::HatchDigiEgg` already gates on empty breeding + non-empty egg deck.)
    let has_tamer = controls_field_card(ctx.game, ctx.registry, p, |d| d.is_tamer());
    let can_hatch = ctx.game.breeding(p).next().is_none() && ctx.game.egg_deck_len(p) > 0;
    if has_tamer && can_hatch && ctx.pick_yesno_prompt(&HATCH_GATE)? {
        ops.push(Op::HatchDigiEgg { player: p });
    }
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

fn inherited_on_deletion(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "Place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your security
    // stack." Q2488: OPTIONAL (a private-area requirement) — a labeled yes/no gate, then a pick.
    let cands: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(yellow_vaccine))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&INHERITED_PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&j) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &INHERITED_PLACE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        // §3-1-3-5 BOTTOM placement of a HAND card on security (G1: `bottom: true` = index 0).
        Ok(Outcome::Sequence(vec![
            Op::PlaceHandCardOnSecurityTopFacedown {
                player: p,
                index,
                bottom: true,
                face_up: false,
            },
        ]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT14-102",
    name: "エンジェモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    digivolve: &[
        // Printed Yellow Lv.3 cost 3.
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve][Patamon]: Cost 2 (bare-bracket name line).
        DigivolveReq {
            name_exact: Some("パタモン"),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ANGEL],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By deleting this Digimon, activate 1 of the effects below:・Place 1 of your opponent's Digimon with the [Virus] trait at the bottom of their security stack.・1 of your opponent's Digimon gets -5000 DP for the turn.",
                "【アタック時】このデジモンを消滅させることで、次の効果から1つを発揮する。・特徴に「ウィルス種」を持つ相手のデジモン1体を相手のセキュリティの下に置く。・ターン終了まで、相手のデジモン1体をDP-5000。",
                "【攻擊時】消滅此數碼寶貝，並發揮以下其中1種効果。・將對方1隻擁有「病毒種」特徵的數碼寶貝放置在對方安全區下面。・在回合結束前，對方1隻數碼寶貝的DP值-5000。",
                "【攻击时】可消灭此数码宝贝，并选择以下的1个效果发动。\n・将对方1只拥有“病毒种”特征的数码宝贝置于对方安防区最下方。\n・直到回合结束为止，对方1只数码宝贝的DP-5000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place this card at the bottom of your security stack. Then, if you have a Tamer, you may hatch in your breeding area.",
                "【消滅時】このカードを自分のセキュリティの下に置く。その後、自分のテイマーがいるなら、自分の育成エリアに孵化できる。",
                "【消滅時】將這張卡片放置在我方安全區下面。之後，若場上存在我方馴獸師，我方育成區可以進行孵化。",
                "【消灭时】将此卡牌置于我方的安防区最下方。此后，若我方的场上存在驯兽师，则可以在我方的养成区中进行孵化。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] Place 1 yellow card with the [Vaccine] trait from your hand at the bottom of your security stack.",
                "【消滅時】自分の手札から、特徴に「ワクチン種」を持つ黄のカード1枚を自分のセキュリティの下に置く。",
                "【消滅時】從我方手牌中，將1張擁有「疫苗種」特徵黃色的卡片放置在我方安全區下面。",
                "【消灭时】从我方的手牌中，将1张拥有“疫苗种”特征的黄色卡牌置于我方安防区最下方。",
            ),
        },
    ],
    effects: &[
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
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PATAMON: CardDef = CardDef {
        number: "T-PATA",
        name: "パタモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VIRUSFOE: CardDef = CardDef {
        number: "T-VIR",
        name: "Virusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        attribute: Attribute::Virus,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        // Virus is the attribute cell (§2-3-2 makes it a trait, reached through `base_traits`) — so the mode-0 candidate match
        // must go through the `attribute == Attribute::Virus` branch (revert-proves the predicate fix).
        ..CardDef::EMPTY
    };
    static YELVAC: CardDef = CardDef {
        number: "T-YV",
        name: "YellowVaccinemon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TM",
        name: "SomeTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static EGG: CardDef = CardDef {
        number: "T-EGG",
        name: "Eggmon",
        card_type: CardType::DigiEgg,
        colors: &[Color::Yellow],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking] mode 1: by deleting self, give an opponent Digimon -5000 DP. Self-delete then
    // fires [On Deletion]: place self at bottom security + (with a Tamer) may hatch.
    #[test]
    fn when_attacking_minus5000_then_self_deletes_to_security() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &VIRUSFOE, &TAMER, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-102"])); // Angemon (not played this turn → may attack)
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer (for the hatch clause)
        g.players[0].egg_deck = vec!["T-EGG".into()];
        g.players[1].battle.push(inst(10, &["T-VIR"])); // an opp to debuff
        g.players[1].security = vec!["T-PATA".into(); 2];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if e.decision()
                        .unwrap()
                        .prompt
                        .label
                        .as_ref()
                        .is_some_and(|p| p.en == HATCH_GATE.en)
                    {
                        assert_eq!(e.game().players[0].security.len(), sec_before + 1);
                        assert_eq!(e.game().players[0].security[0].card, CARD.number);
                        assert!(!e.game().players[0].trash.iter().any(|c| c == CARD.number));
                        assert!(e.game().players[0].breeding.is_empty());
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // -5000 mode
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // Angemon self-deleted (the cost) and placed itself at the bottom of its own security.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Angemon self-deleted (the cost)"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "[On Deletion] placed Angemon at security"
        );
        assert_eq!(
            c.players[0].security.first().map(|s| s.card.as_str()),
            Some("BT14-102"),
            "at the bottom (index 0)"
        );
    }

    // §15-7-2: Angemon can't be deleted by effects ⇒ the "by deleting this Digimon" cost
    // was not executed ⇒ NEITHER mode activates (no mode is even asked).
    #[test]
    fn an_undeletable_self_withholds_both_modes() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &VIRUSFOE, &TAMER, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        let mut me = inst(1, &["BT14-102"]);
        me.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(me);
        g.players[1].battle.push(inst(10, &["T-VIR"]));
        g.players[1].security = vec!["T-PATA".into(); 2];
        let sec_before = g.players[0].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => {
                    panic!("no mode may be asked when the cost went unpaid")
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(guard < 30, "decision loop did not settle");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "the self-delete cost was blocked"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before,
            "no [On Deletion] fired — nothing was deleted"
        );
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon is untouched");
        assert!(
            foe.buffs().is_empty(),
            "§15-7-2: the cost was not executed ⇒ no -5000 DP was handed out"
        );
    }

    // [When Attacking] mode 0: by deleting self, place 1 opponent [Virus]-ATTRIBUTE Digimon at the
    // bottom of their security. T-VIR carries the Virus ATTRIBUTE only (no "Virus" trait), so this
    // proves the `attribute == Attribute::Virus` candidate branch (a `with_trait("ウィルス種")` would whiff).
    #[test]
    fn when_attacking_mode0_places_virus_attribute_opponent_on_security() {
        let reg = Registry::new(vec![&CARD, &PATAMON, &VIRUSFOE, &TAMER, &EGG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT14-102"])); // Angemon
        g.players[0].battle.push(inst(2, &["T-TM"])); // a Tamer (for the [On Deletion] hatch clause)
        g.players[0].egg_deck = vec!["T-EGG".into()];
        g.players[1].battle.push(inst(10, &["T-VIR"])); // an opp Virus-ATTRIBUTE Digimon (no trait)
        g.players[1].security = vec!["T-PATA".into(); 2];
        let opp_sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // place-Virus mode
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The Virus-attribute opponent (iid 10) left the field and went to the BOTTOM of OPP security.
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "opp Virus left the field"
        );
        assert_eq!(
            c.players[1].security.len(),
            opp_sec_before + 1,
            "placed onto opp security"
        );
        assert_eq!(
            c.players[1].security.first().map(|s| s.card.as_str()),
            Some("T-VIR"),
            "at the bottom (index 0) of opp security"
        );
    }

    // Inherited [On Deletion]: when a Digimon carrying Angemon as a digivolution card is deleted, the
    // inherited box may place a yellow [Vaccine] from hand on security.
    #[test]
    fn inherited_on_deletion_places_yellow_vaccine() {
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (deletion happens on their turn)
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = -3;
        g.next_iid = 50;
        // p0 host with Angemon as a digivolution card (top is a Lv.5 — irrelevant, just needs to delete).
        let mut host = inst(1, &["BT14-102", "T-PATA"]);
        *host.stack_mut() = vec!["BT14-102".into(), "T-PATA".into()]; // Angemon under, Patamon top
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["T-YV".into()]; // a yellow [Vaccine] to place
        let sec_before = g.players[0].security.len();
        // A p1 [Main] effect that deletes the p0 host (firing its inherited [On Deletion]).
        static KILLER: CardDef = CardDef {
            number: "T-KILL",
            name: "Killmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(4),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PATAMON, &YELVAC, &KILLER]);
        g.players[1].battle.push(inst(2, &["T-KILL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // The yellow [Vaccine] left the hand and entered the security stack.
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YV".to_string()),
            "the yellow [Vaccine] left the hand"
        );
        assert_eq!(
            c.players[0].security.len(),
            sec_before + 1,
            "the inherited [On Deletion] placed it on security"
        );
    }
}
