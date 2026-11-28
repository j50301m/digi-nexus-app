//! EX12-028 Gusokumon（グソクモン） — Digimon / Blue·Black / Lv.5 / DP 8000 / play 8 / Ultimate / Vaccine /
//!   [Crustacean]/[DS].
//! Digivolve (standard): Blue·Black Lv.4: Cost 4 (§4-24 two single-colour OR lines).
//! [Special Digivolution Condition]
//!   [Digivolve] Lv.4 w/[DS] trait: Cost 3
//!   [DNA Digivolve] Blue/purple Lv.4 + black/yellow Lv.4: Cost 0
//! [Effect]
//!   ＜Blocker＞ ＜Decode (Lv.4 or lower w/[DS] trait)＞
//!   [All Turns] [Once Per Turn] When a Digimon attacks, by placing 1 [DS] trait Digimon card
//!     from your hand as this Digimon's bottom digivolution card, ＜De-Digivolve 1＞ 1 of your
//!     opponent's Digimon. After, if you have 0 or less memory, gain 1 memory.
//! [Inherited Effect]
//!   [Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may
//!     change the attack target to 1 of your [DS] trait Digimon.
//! [Security] (none)
//! Q&A: Q6758 (the "After" half is UNREACHABLE unless the by-cost was actually paid), Q6759
//!   ("0 or less memory" includes exactly 0 — read from the CONTROLLER's signed point of view).
//!
//! - ＜Decode (Lv.4 or lower w/[DS] trait)＞ = a plain traits+level `DecodeSpec` (no `is` pred
//!   needed). Printed only — the inherited box is the retarget, not a Decode.
//!
//! - DNA "Blue/purple Lv.4 + black/yellow Lv.4" = {Blue,Purple}×{Black,Yellow} = 4 `DnaReq`
//!   (a `DnaSourceSpec` carries a single colour — the EX8-025/EX8-029 idiom).
//!
//! References: §15-14-1, §15-7, §8-1-2-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex12_028::DEDIGI_PICK;
use crate::decision::prompt::catalog::ex12_028::PLACE_GATE;
use crate::decision::prompt::catalog::ex12_028::PLACE_PICK;
use crate::decision::prompt::catalog::ex12_028::RETARGET_GATE;
use crate::decision::prompt::catalog::ex12_028::RETARGET_PICK;

/// ＜Decode (Lv.4 or lower w/[DS] trait)＞ — plain traits+level spec.
static DEC_DS: DecodeSpec = DecodeSpec {
    traits: &["DS"],
    level: Some(4),
    level_or_lower: true,
    ..DecodeSpec::EMPTY
};

/// `[All Turns][Once Per Turn]` when ANY Digimon attacks (NEW-5): by placing 1 [DS] Digimon card
/// from hand as this Digimon's bottom digivolution card, ＜De-Digivolve 1＞ 1 opponent Digimon;
/// after (paid-only, Q6758), gain 1 memory if the controller has 0 or less (Q6759).
static ANY_ATTACK_PLACE_THEN_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Some(_me) = ctx.self_iid.clone() else {
            return false;
        };

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&PLACE_GATE),
        payment: CostPlan::One(CostPart::PlaceOwnHandUnderSelf {
            accept: |d| {
                d.printed_card_type() == CardType::Digimon
                    && crate::card_query::catalog::ex12_028::TRAIT_EXACT_1.matches(&d)
            },
            bottom: true,
            prompt: &PLACE_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            let gain = move |ctx: &Ctx| -> RunResult {
                Ok(if ctx.memory_for(p) <= 0 {
                    Outcome::Sequence(vec![Op::GainMemory {
                        player: p,
                        delta: 1,
                    }])
                } else {
                    Outcome::Nothing
                })
            };
            match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
                Some(iid) => Ok(Outcome::then_sequence(
                    vec![Op::DeDigivolve { iid, max: 1 }],
                    move |ctx, _| gain(ctx),
                )),
                None => gain(ctx),
            }
        }),
    }),
};

/// Inherited `[Opponent's Turn][Once Per Turn]`: an opponent Digimon attacks → may retarget to
/// 1 of your [DS] trait Digimon.
fn inherited_retarget_to_ds(ctx: &ActivationCtx) -> RunResult {
    let Some(attack) = ctx.game.current_attack() else {
        return Ok(Outcome::Nothing);
    };
    // Pointless (and confusing) to offer the current target itself.
    let cands: Vec<Iid> = ctx
        .all_digimons(
            Filter::your_digimon().with_trait(&crate::card_query::catalog::ex12_028::TRAIT_EXACT_1),
        )
        .into_iter()
        .filter(|i| !matches!(&attack.target, AttackTarget::Digimon(t) if t == i))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&RETARGET_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &RETARGET_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX12-028",
    name: "グソクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    traits: &[crate::TypeTrait::CRUSTACEAN, crate::TypeTrait::DS],
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // SDC: Lv.4 w/[DS] trait (no colour gate).
        DigivolveReq {
            traits: &["DS"],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // [DNA Digivolve] Blue/purple Lv.4 + black/yellow Lv.4: Cost 0 = {Blue,Purple}×{Black,Yellow}
    // = 4 `DnaReq` (single-colour `DnaSourceSpec` — the EX8-029 idiom).
    dna: &[
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Blue),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Black),
                level: Some(4),
            },
            cost: 0,
        },
        DnaReq {
            left: DnaSourceSpec {
                color: Some(Color::Purple),
                level: Some(4),
            },
            right: DnaSourceSpec {
                color: Some(Color::Yellow),
                level: Some(4),
            },
            cost: 0,
        },
    ],
    properties: &[Property::Blocker, Property::Decode { spec: &DEC_DS }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a Digimon attacks, by placing 1 [DS] trait Digimon card from your hand as this Digimon's bottom digivolution card, ＜De-Digivolve 1＞ 1 of your opponent's Digimon. After, if you have 0 or less memory, gain 1 memory.",
                "【お互いのターン】[ターン1回]デジモンがアタックしたとき、自分の手札から、特徴「DS」を持つデジモンカード1枚をこのデジモンの進化元の下に置くことで、相手のデジモン1体を≪退化1≫。さらに、メモリーが0以下なら、メモリー+1。",
                "【雙方回合】［每回合1次］數碼寶貝攻擊時，從我方手牌中，將1張擁有「DS」特徵的數碼寶貝卡放置在此數碼寶貝的進化元下面，並將對方1隻數碼寶貝《退化1》。而且，若記憶體在0以下，記憶體+1。",
                "【双方的回合】[每回合1次]当数码宝贝进行攻击时，可从我方的手牌中，将1张拥有“DS”特征的数码宝贝卡牌置于此数码宝贝的进化源最下方，并将对方的1只数码宝贝《退化1》。接着，若内存值不多于0，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターン1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When one of your opponent's Digimon attacks, you may change the attack target to 1 of your [DS] trait Digimon.",
                "【相手のターン】[ターン1回]相手のデジモンがアタックしたとき、アタックの対象を特徴「DS」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方數碼寶貝攻擊時，可將攻擊對象變更為我方1隻擁有「DS」特徵的數碼寶貝。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只拥有“DS”特征的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAnyDigimonAttacks,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                stages: &ANY_ATTACK_PLACE_THEN_DEDIGIVOLVE_STAGES,
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_retarget_to_ds(ctx),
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
        g.memory = 0;
        g.next_iid = 100;
        g
    }

    static DS3: CardDef = CardDef {
        number: "T-DS328",
        name: "T-DS328",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };
    static L3: CardDef = CardDef {
        number: "T-L328",
        name: "T-L328",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static L4: CardDef = CardDef {
        number: "T-L428",
        name: "T-L428",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A big [DS] host — the inherited retarget's landing spot.
    static BIGDS: CardDef = CardDef {
        number: "T-BIGDS28",
        name: "T-BIGDS28",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DS],
        ..CardDef::EMPTY
    };

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX12-028");
        assert_eq!(CARD.digivolve.len(), 3, "2 standard + the [DS] SDC");
        assert_eq!(
            CARD.dna.len(),
            4,
            "Blue/purple × black/yellow = 4 single-colour DnaReq"
        );
        assert!(
            CARD.dna
                .iter()
                .all(|d| d.cost == 0 && d.left.level == Some(4) && d.right.level == Some(4))
        );
        assert!(CARD.properties.contains(&Property::Blocker));
        assert!(
            DEC_DS.matches(&DS3),
            "a Lv.3 [DS] card fits the Decode spec"
        );
        assert!(!DEC_DS.matches(&CARD), "a Lv.5 card exceeds the Lv.≤4 cap");
    }

    // YOUR attack fires the box: the [DS] card lands at the stack bottom, the ＜De-Digivolve 1＞
    // peels the target's top, and with memory exactly 0 the After-half gains 1 (Q6759).
    #[test]
    fn fires_on_your_own_attack_with_memory_gain_at_zero() {
        let reg = Registry::new(vec![&CARD, &DS3, &L3, &L4]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["EX12-028"]));
        g.players[0].hand = vec!["T-DS328".into()];
        let mut sus = inst(10, &["T-L328", "T-L428"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert_eq!(
            me.stack(),
            vec!["T-DS328".to_string(), "EX12-028".to_string()],
            "the [DS] card was placed at the BOTTOM"
        );
        assert!(
            c.players[0].hand.is_empty(),
            "the placed card left the hand"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "de-digivolved to the 2000 base, then lost the 8000-vs-2000 battle"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "T-L428"),
            "＜De-Digivolve 1＞ trashed the target's top"
        );
        assert_eq!(c.memory, 1, "memory was exactly 0 (≤ 0, Q6759) → gained 1");
    }

    // The After-half does NOT fire with memory at 1 (> 0).
    #[test]
    fn no_memory_gain_above_zero() {
        let reg = Registry::new(vec![&CARD, &DS3, &L3, &L4]);
        let mut g = game();
        g.memory = 1;
        g.players[0].battle.push(inst(1, &["EX12-028"]));
        g.players[0].hand = vec!["T-DS328".into()];
        let mut sus = inst(10, &["T-L328", "T-L428"]);
        sus.suspended = true;
        g.players[1].battle.push(sus);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "memory 1 > 0 → no gain");
    }

    // The OPPONENT's attack fires the same box for the standing Gusokumon (NEW-5 either-side),
    // and the ONE [Once Per Turn] key is already spent for the rest of the turn.
    #[test]
    fn fires_on_opponents_attack_under_one_opt_key() {
        let reg = Registry::new(vec![&CARD, &DS3, &L3, &L4]);
        let mut g = game();
        g.turn = 1; // the opponent's turn
        g.memory = -6; // p0-axis: on p1's side, and deep enough to keep p1's turn open
        // Suspended: ＜Blocker＞ can't be declared, so no §12 block decision muddies the run —
        // a suspended instance's [All Turns] trigger still fires.
        let mut me1 = inst(1, &["EX12-028"]);
        me1.suspended = true;
        g.players[0].battle.push(me1);
        let mut decoy = inst(2, &["T-L328"]);
        decoy.suspended = true;
        g.players[0].battle.push(decoy);
        let mut decoy2 = inst(3, &["T-L328"]);
        decoy2.suspended = true;
        g.players[0].battle.push(decoy2);
        g.players[0].hand = vec!["T-DS328".into(), "T-DS328".into()];
        g.players[1].battle.push(inst(10, &["T-L328", "T-L428"]));
        g.players[1].battle.push(inst(11, &["T-L428"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&PLACE_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, min, .. } => e.answer_choice(Answer::Iids(
                    options.into_iter().take(usize::from(min)).collect(),
                )),
                kind @ (DecisionKind::ChooseGrouped { .. }
                | DecisionKind::ChooseMaterials { .. }) => {
                    e.answer_choice(crate::card_test_choices::first_complete_selection(&kind))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![10])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_gate,
            "the opponent's attack fired the union trigger for p0"
        );
        let c = e.committed();
        let me = c.players[0].battle.iter().find(|i| i.iid == 1).expect("me");
        assert_eq!(me.stack().len(), 2, "one [DS] card placed under");
        // Second attack in the SAME turn: the single OPT key is spent — no gate.
        let r2 = e.act(Action::Attack {
            attacker: 11,
            target: crate::AttackTargetData::Digimon(3),
        });
        assert_eq!(
            r2,
            StepResult::Idle,
            "[Once Per Turn]: one key across BOTH sides' attacks (NEW-5)"
        );
        assert_eq!(
            e.committed().players[0].hand.len(),
            1,
            "the second [DS] hand card was never asked for"
        );
    }

    // Inherited [Opponent's Turn][OPT]: an opponent attack on the decoy may be re-aimed at 1 of
    // your [DS] trait Digimon.
    #[test]
    fn inherited_retargets_opponent_attack_to_a_ds_digimon() {
        let reg = Registry::new(vec![&CARD, &BIGDS, &L3]);
        let mut g = game();
        g.turn = 1;
        g.memory = -3;
        // Gusokumon BURIED under a big [DS] host (its inherited box is live).
        g.players[0]
            .battle
            .push(inst(1, &["EX12-028", "T-BIGDS28"]));
        let mut decoy = inst(2, &["T-L328"]);
        decoy.suspended = true;
        g.players[0].battle.push(decoy);
        g.players[1].battle.push(inst(10, &["T-L328"])); // the 2000-DP attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![1])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the original target survived (the attack was re-aimed)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the battle against the 11000-DP [DS] host"
        );
    }
}
