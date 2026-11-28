//! BT18-073 Machinedramon（ムゲンドラモン） — Digimon / Black·Purple / Lv.6 / DP 11000 / play cost 11 / Mega / Virus /
//!   [Machine].
//! Digivolve: Lv.5 w/[Composite] trait: Cost 3.
//! Effect: [Special Digivolution Condition] [Digivolve] Lv.5 w/[Composite] trait: Cost 3
//!         When this card would be played, by deleting 1 of your Digimon with the [Composite] trait,
//!           reduce the play cost by 4.
//!         [On Play] [When Digivolving] ＜De-Digivolve 1＞ all of your opponent's Digimon.
//!         [On Deletion] 1 of your [Kimeramon] and 1 [Machinedramon] in the trash may DNA digivolve into
//!           [Millenniummon] in the hand.
//!         (Rule) Trait: Has [Composite] Type.
//! Inherited: [Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may
//!           change the attack target to 1 of your Digimon with the [Composite] or [Wicked God] trait.
//! Security: (none)
//! Q&A: Q3015-3017 — the [On Deletion] DNA digivolve into [Millenniummon] in the HAND must meet
//!   [Millenniummon]'s DNA requirements; the sources span the BATTLE area ([Kimeramon]) AND the TRASH
//!   ([Machinedramon] — Q3016 incl. this card itself once it reaches the trash, Q3017).
//!
//! - digivolve: the printed "Lv.5 w/[Composite] trait: Cost 3" line (`traits: &["合成型"]`, level 5,
//!   no colour gate — the BT16-076 trait-line idiom).

use crate::card_query::catalog::bt18_073 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_073::GROUP_TRASH_MACHINEDRAMON;
/// Group headings of the DNA window, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt18_073::GROUP_YOUR_KIMERAMON;

use crate::decision::prompt::catalog::bt18_073::COST_GATE;
use crate::decision::prompt::catalog::bt18_073::COST_PICK;
use crate::decision::prompt::catalog::bt18_073::SWITCH_GATE;
use crate::decision::prompt::catalog::bt18_073::SWITCH_PICK;

use crate::decision::prompt::catalog::bt18_073::DNA_GATE;
use crate::decision::prompt::catalog::bt18_073::DNA_SET_PROMPT;

/// A field Digimon with the [Composite] trait.
fn is_composite(d: &FieldCard<'_>) -> bool {
    d.is_digimon() && crate::card_query::catalog::bt18_073::TRAIT_EXACT_1.matches(&d)
}

/// `When::WouldBePlayed`: optionally delete 1 of your [Composite] Digimon → −4 play cost (BT13-080).
static WOULD_BE_PLAYED_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::DeleteField {
        may_decline: false,
        candidates: |ctx| {
            ctx.all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| is_composite(&d))
                })
                .collect()
        },
        read: None,
        prompt: &COST_PICK,
    }),
    benefit: &EffectStage::Replace(|_, _| Replace::ReducePlayCost(4)),
});

/// `[On Play]`/`[When Digivolving]`: ＜De-Digivolve 1＞ ALL opponent Digimon (mass, no pick).
fn play_or_digivolving(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::DeDigivolve {
        targets: ctx.all_digimons(Filter::opponent_digimon()),
        max: 1,
    }
    .into_ops();
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

/// `[On Deletion]` (N4 consumer): "1 of your [Kimeramon] and 1 [Machinedramon] in the trash MAY DNA
/// digivolve into [Millenniummon] in the hand." Q3017: [Kimeramon] is in the BATTLE area, [Machinedramon]
/// in the TRASH (Q3016: this card itself, just deleted, qualifies). `Op::DnaDigivolveMixedZone`
/// re-validates [Millenniummon]'s `DnaReq` (Q3015).
fn on_deletion_dna(ctx: &ActivationCtx) -> RunResult {
    let me = ctx.controller;
    // [Kimeramon] in the BATTLE area (Q3017).
    let kime_iids: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.matches_name(iid, &query::NAME_EXACT_KIMERAMON))
        .collect();
    let has_mach = ctx.game.trash(me).iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_MACHINEDRAMON.matches(&d))
    });
    let has_into = ctx.game.own_hand().iter().any(|c| {
        ctx.registry
            .get(c)
            .is_some_and(|d| query::NAME_EXACT_MILLENNIUMMON.matches(&d))
    });
    if kime_iids.is_empty() || !has_mach || !has_into {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DNA_GATE, |ctx| {
        // ONE window: the hand [Millenniummon] target + the battle [Kimeramon] (left slot) + the
        // trash [Machinedramon] (right slot, a zone material).
        let into_cands: Vec<(usize, CardId)> = ctx
            .game
            .own_hand()
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| query::NAME_EXACT_MILLENNIUMMON.matches(&d))
            })
            .map(|(i, c)| (i, c.clone()))
            .collect();
        let mach_cands: Vec<DnaSourceCand> = ctx
            .game
            .trash(me)
            .iter()
            .enumerate()
            .filter(|(_, c)| {
                ctx.registry
                    .get(c)
                    .is_some_and(|d| query::NAME_EXACT_MACHINEDRAMON.matches(&d))
            })
            .map(|(i, c)| DnaSourceCand::Zone {
                zone: CardZone::Trash,
                index: i,
                card: c.clone(),
            })
            .collect();
        let Some(choice) = ctx.pick_dna_set_prompt(
            DnaTargetSlot {
                zone: CardZone::Hand,
                candidates: into_cands.clone(),
            },
            DnaSourceSlots::Slots {
                slots: [
                    kime_iids.into_iter().map(DnaSourceCand::Field).collect(),
                    mach_cands,
                ],
                headings: [
                    GROUP_YOUR_KIMERAMON.clone(),
                    GROUP_TRASH_MACHINEDRAMON.clone(),
                ],
            },
            None,
            &DNA_SET_PROMPT,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        let [
            DnaPickedSource::Field(kime),
            DnaPickedSource::Zone {
                zone: CardZone::Trash,
                index: mach_idx,
            },
        ] = choice.sources
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(_) = into_cands.iter().find(|(i, _)| *i == choice.target_idx) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DnaDigivolveMixedZone {
            hand_index: choice.target_idx,
            sources: [DnaSource::Field(kime), DnaSource::Trash(mach_idx)],
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[Opponent's Turn][OPT]` (`When::WhenOpponentAttacks`): redirect the opponent's attack to 1
/// of your [Composite]/[Wicked God] Digimon (no "by suspending" cost, the BT16-045 idiom).
fn inherited_redirect(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let Event::Attacking { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| {
            top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
                crate::card_query::catalog::bt18_073::TRAIT_EXACT_1.matches(&d)
                    || crate::card_query::catalog::bt18_073::TRAIT_EXACT_2.matches(&d)
            })
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&SWITCH_GATE, |ctx| {
        let Some(new_target) = ctx
            .pick_from_iids_prompt(cands, 1, 1, &SWITCH_PICK)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(new_target),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-073",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            // "Lv.5 w/[Composite] trait: Cost 3" — a trait line (no colour gate).
            level: Some(5),
            cost: 3,
            traits: &["合成型"],
            ..DigivolveReq::EMPTY
        },
        // The printed cost-area line. A source of these colours WITHOUT the
        // special condition's trait qualifies for this and only this.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::MACHINE],
    rule_traits: &["合成型"],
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
                "[On Play] [When Digivolving] ＜De-Digivolve 1＞ all of your opponent's Digimon.",
                "【登場時】【進化時】相手のデジモン全てを≪退化1≫。",
                "【登場時】【進化時】將對方全數數碼寶貝《退化1》。",
                "【登场时】【进化时】将对方的所有数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] 1 of your [Kimeramon] and 1 [Machinedramon] in the trash may DNA digivolve into [Millenniummon] in the hand.",
                "【消滅時】自分の「キメラモン」1体とトラッシュの「ムゲンドラモン」1枚で手札の「ミレニアモン」にジョグレス進化できる。",
                "【消滅時】使用我方1隻「基米拉獸」和1張廢卡區中的「機械邪龍獸」可以合體進化成手牌中的「千年獸」。",
                "【消灭时】可以将我方1只“奇美拉兽”和废弃区中1张“无限龙兽”合步进化成手牌中的“千年兽”。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When any of your opponent's Digimon attack, you may change the attack target to 1 of your Digimon with the [Composite] or [Wicked God] trait.",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を特徴に「合成型」/「邪神型」を持つ自分のデジモン1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變為我方1隻擁有「合成型」/「邪神型」特徵的數碼寶貝 。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方1只拥有“合成型”/“邪神型”特征的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When this card would be played, by deleting 1 of your Digimon with the [Composite] trait, reduce the play cost by 4.",
                "このカードが登場するとき、特徴に「合成型」を持つ自分のデジモン1体を消滅させることで、支払う登場コスト-4。",
                "這張卡片登場時，消滅我方1隻擁有「合成型」特徵的數碼寶貝，並耗費登場消耗值-4。",
                "当此卡牌将要登场时，可消灭我方1只拥有“合成型”特征的数码宝贝，并使需支付的登场费用-4。",
            ),
        },
    ],
    effects: &[
        Effect::staged_hand(
            HandTiming::WouldBePlayed,
            StagedProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                stages: &WOULD_BE_PLAYED_STAGES,
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion_dna(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_redirect(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-S5",
        name: "Source5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    // A friendly [Composite] Digimon to delete for the cost reduction.
    static COMPOSITE: CardDef = CardDef {
        number: "T-CMP",
        name: "Compomon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::COMPOSITE],
        ..CardDef::EMPTY
    };
    static OPP_BASE: CardDef = CardDef {
        number: "T-OB",
        name: "OppBase",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "OppTop",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Deletion] (N4): a deleted Machinedramon + a battle [Kimeramon] DNA-digivolve into a HAND
    // [Millenniummon] via the mixed-zone op. Reverting the wiring (back to a no-op) makes this fail.
    #[test]
    fn on_deletion_mixed_zone_dna_into_millenniummon() {
        static KIME: CardDef = CardDef {
            number: "T-KIME",
            name: "キメラモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Purple],
            level: CardNumber::new(5),
            dp: CardNumber::new(8000),
            play_cost: CardNumber::new(8),
            ..CardDef::EMPTY
        };
        static MILLENNI: CardDef = CardDef {
            number: "T-MIL",
            name: "ミレニアモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red, Color::Purple],
            level: CardNumber::new(7),
            dp: CardNumber::new(14000),
            play_cost: CardNumber::new(14),
            dna: &[DnaReq {
                left: DnaSourceSpec {
                    color: None,
                    level: Some(5),
                },
                right: DnaSourceSpec {
                    color: None,
                    level: Some(6),
                },
                cost: 0,
            }],
            ..CardDef::EMPTY
        };
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(0),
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
        let reg = Registry::new(vec![&CARD, &KIME, &MILLENNI, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent (p1) turn — p1's DELETER deletes p0's Machinedramon (iid 1)
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT18-073"])); // the Machinedramon to be deleted
        g.players[0].battle.push(inst(2, &["T-KIME"])); // the battle [Kimeramon] source
        g.players[0].hand = vec!["T-MIL".into()]; // [Millenniummon] in hand
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The one DNA window: the hand Millenniummon + the battle Kimeramon + the
                // trash Machinedramon (this card, just deleted).
                DecisionKind::ChooseGrouped {
                    options, groups, ..
                } => e.answer_choice(dna_grouped_answer(
                    &options,
                    &groups,
                    "T-MIL",
                    &["T-KIME", "BT18-073"],
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-MIL")),
            "Millenniummon was DNA-digivolved into from the mixed-zone (battle + trash) sources"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the battle Kimeramon became a DNA source"
        );
        assert!(
            !c.players[0].trash.iter().any(|cc| cc == "BT18-073"),
            "the trash Machinedramon became a DNA source"
        );
    }

    #[test]
    fn rule_trait_composite() {
        assert!(
            crate::test_base_traits(&CARD).any(|t| t == "合成型"),
            "(Rule) Trait [Composite] is present"
        );
    }

    // WouldBePlayed: delete a friendly [Composite] Digimon → play cost −4.
    #[test]
    fn would_be_played_deletes_composite_for_cost_reduction() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 11; // exactly the play cost → after −4 it ends at +4
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-073".into()];
        g.players[0].battle.push(inst(1, &["T-CMP"])); // a [Composite] Digimon to sacrifice
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw_gate = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw_gate = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the −4 cost gate was offered");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the [Composite] Digimon was deleted as the cost"
        );
        // play cost 11 − 4 = 7 paid (11 → 4).
        assert_eq!(
            crate::memory_from(c, 0),
            4,
            "play cost reduced by 4 (11 → 7; 11 → 4)"
        );
    }

    // [On Play]: ＜De-Digivolve 1＞ ALL opponent Digimon (mass, no pick).
    #[test]
    fn on_play_dedigivolves_all_opponents() {
        let reg = Registry::new(vec![&CARD, &SRC5, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-S5"])); // Lv.5 Composite source
        g.players[0].hand = vec!["BT18-073".into()];
        g.players[0].deck = vec!["T-S5".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(20, &["T-OB", "T-OT"])); // Lv.4 over Lv.3
        g.players[1].battle.push(inst(21, &["T-OB", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        let decision = e.decision().unwrap();
        assert_eq!(decision.prompt.intent, PickIntent::DigivolveCost);
        assert!(
            matches!(&decision.kind, DecisionKind::ChooseMode { labels, .. }
            if labels.len() == 2 && labels[0].en.contains("Composite") && labels[1].en.contains("Black"))
        );
        r = e.answer_choice(Answer::Number(0));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 20 De-Digivolved"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 21 De-Digivolved"
        );
    }

    // effect[1] [On Play]: same body as [When Digivolving], driven by a direct hand play (not digivolve).
    #[test]
    fn on_play_direct_dedigivolves_all_opponents() {
        let reg = Registry::new(vec![&CARD, &OPP_BASE, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 11;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-073".into()];
        g.players[1].battle.push(inst(20, &["T-OB", "T-OT"])); // Lv.4 over Lv.3
        g.players[1].battle.push(inst(21, &["T-OB", "T-OT"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 20 De-Digivolved by [On Play]"
        );
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 21)
                .map(|i| i.stack().len()),
            Some(1),
            "opp 21 De-Digivolved by [On Play]"
        );
    }

    // inherited [Opponent's Turn][OPT]: redirect the opponent's attack to a friendly [Composite] Digimon.
    #[test]
    fn inherited_redirects_attack_to_composite() {
        let reg = Registry::new(vec![&CARD, &COMPOSITE, &ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 0;
        g.next_iid = 30;
        // p0: a carrier (top COMPOSITE) over Machinedramon's inherited box (iid 1), plus a low-DP
        // [Composite] redirect sink (iid 2). The attacker hits the player; p0 redirects to iid 2.
        g.players[0].battle.push(inst(1, &["BT18-073", "T-CMP"])); // top T-CMP → has [Composite]; Machinedramon buried → inherited live
        g.players[0].battle.push(inst(2, &["T-CMP"])); // a [Composite] redirect target
        let mut atk = inst(10, &["T-ATK"]);
        atk.entered_turn = 0;
        g.players[1].battle.push(atk);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut saw = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            if crate::card_test_choices::has_offered_selection(&e) {
                saw = true;
            }
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    saw = true;
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            saw,
            "the redirect gate was offered on the opponent's attack"
        );
        let c = e.committed();
        // The 9000-DP attacker vs the 5000-DP [Composite] sink (iid 2) → the sink is deleted.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the attack was redirected to the [Composite] Digimon (deleted)"
        );
    }
}
