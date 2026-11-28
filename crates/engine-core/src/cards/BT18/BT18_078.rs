//! BT18-078 Duskmon（ダスクモン） — Digimon / Purple / Lv.4 / DP 6000 / play cost 6 / Hybrid / Variable / [Wizard].
//! Digivolve: Purple Lv.3: Cost 3. (Also onto a purple Tamer, see spirit.)
//! Effect: [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 2/[Velgrmon]: Cost 1
//!         [On Play] [When Digivolving] Until the end of your opponent's turn, change the original color
//!           of 1 of your opponent's Digimon or Tamers to 1 non-white color.
//!         [When Attacking] 1 of your Digimon or Tamers may digivolve into a level 4 card with the
//!           [Hybrid] trait in the trash with the digivolution cost reduced by 1.
//! Inherited: [On Deletion] You may play 1 Tamer card with a play cost of 4 or less from your trash
//!            without paying the cost.
//! Security: (none)
//! Q&A: Q3026-3028/Q6656-6658 — spirit-from-Tamer semantics. Q3029-3032 — "change the original color"
//!   REPLACES the original colour shown on the target (read via `effective_*`); a gained colour is kept
//!   (Q3030); a later override wins (Q3031); the chosen colour is any 1 of red/blue/yellow/green/black/
//!   purple (Q3032). Q3033 — the [When Attacking] digivolve into a trash card MUST meet the digivolution
//!   requirements.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_078::COLOR_MODE;
use crate::decision::prompt::catalog::bt18_078::JUMP_GATE;
use crate::decision::prompt::catalog::bt18_078::JUMP_SOURCE_PICK;
use crate::decision::prompt::catalog::bt18_078::JUMP_TARGET_PICK;
use crate::decision::prompt::catalog::bt18_078::MODE_BLACK;
use crate::decision::prompt::catalog::bt18_078::MODE_BLUE;
use crate::decision::prompt::catalog::bt18_078::MODE_GREEN;
use crate::decision::prompt::catalog::bt18_078::MODE_PURPLE;
use crate::decision::prompt::catalog::bt18_078::MODE_RED;
use crate::decision::prompt::catalog::bt18_078::MODE_YELLOW;
use crate::decision::prompt::catalog::bt18_078::OVERRIDE_TARGET_PICK;
use crate::decision::prompt::catalog::bt18_078::PLAY_TAMER_GATE;

/// The 6 non-white colours, in the order the colour mode offers them.
const NON_WHITE: [Color; 6] = [
    Color::Red,
    Color::Blue,
    Color::Yellow,
    Color::Green,
    Color::Black,
    Color::Purple,
];

/// "a level 4 card with the [Hybrid] trait" (the trash digivolve target).
fn lv4_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(4)
        && crate::card_query::catalog::bt18_078::TRAIT_EXACT_1.matches(&d)
}

/// A ≤4-cost Tamer card (the [On Deletion] play candidate).
fn tamer_le4_cost(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer && d.is_play_cost_at_most(4)
}

/// The opponent's battle-area "Digimon or Tamer" instances (the colour-override candidates). The
/// card-type OR is what the AND-only [`Filter`] can't express.
fn opponent_digimon_or_tamer(ctx: &Ctx) -> Vec<Iid> {
    let opp = 1 - ctx.controller;
    {
        ctx.game
            .battle(opp)
            .filter(|i| {
                top_card_def(ctx.game, ctx.registry, i.iid())
                    .is_some_and(|d| d.is_digimon() || d.is_tamer())
            })
            .map(|i| i.iid())
            .collect()
    }
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let cands = opponent_digimon_or_tamer(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &OVERRIDE_TARGET_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    let pick = ctx.pick_mode_prompt(
        &[
            &MODE_RED,
            &MODE_BLUE,
            &MODE_YELLOW,
            &MODE_GREEN,
            &MODE_BLACK,
            &MODE_PURPLE,
        ],
        &COLOR_MODE,
    )?;
    let color = NON_WHITE.get(pick).copied().unwrap_or(Color::Purple);
    Ok(Outcome::Sequence(vec![Op::OverrideCardInfo {
        targets: vec![target],
        name: None,
        colors: vec![color],
        base_dp: None,
        duration: until_their_turn_end(ctx),
    }]))
}

/// The trash slots `source` may digivolve into — the engine's own enumeration, restricted to what
/// this card prints ("a level 4 card with the [Hybrid] trait").
fn eligible_slots(ctx: &Ctx, source: Iid) -> Vec<usize> {
    ctx.effect_digivolve_candidates(
        &source,
        CardZone::Trash,
        &crate::effect_evolution::catalog::bt18_078::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &lv4_hybrid,
    )
}

fn when_attacking_jump(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "1 of your Digimon or Tamers", kept to the ones with somewhere to go.
    let sources: Vec<Iid> = ctx
        .game
        .battle(p)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect::<Vec<_>>()
        .into_iter()
        .filter(|src| !eligible_slots(ctx, src.clone()).is_empty())
        .collect();
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&JUMP_GATE, |ctx| {
        let pairs: Vec<_> = sources
            .iter()
            .flat_map(|source| {
                eligible_slots(ctx, source.clone())
                    .into_iter()
                    .map(move |index| (index, source.clone()))
            })
            .collect();
        let Some((trash_index, source)) = ctx.pick_zone_card_host_pair_prompt(
            CardZone::Trash,
            &pairs,
            &JUMP_TARGET_PICK,
            &JUMP_SOURCE_PICK,
        )?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target: source,
            trash_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::bt18_078::RESPECT.mode(), // Q3033
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// inherited `[On Deletion]`: optionally play 1 ≤4-cost Tamer from the trash for free.
fn inherited_on_deletion_play_tamer(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], tamer_le4_cost, &PLAY_TAMER_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT18-078",
    name: "ダスクモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    form: Form::Hybrid,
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
        // [Special Digivolution Condition] [Digivolve] [Koichi Kimura]: Cost 2 (Tamer name_exact).
        DigivolveReq {
            cost: 2,
            name_exact: Some("木村輝一"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Velgrmon]: Cost 1 (Digimon name_exact).
        DigivolveReq {
            cost: 1,
            name_exact: Some("ベルグモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    attribute: Attribute::Variable,
    // COLOUR spirit (the generic "from Tamer" line): onto a purple Tamer for the printed Lv.3 cost (3).
    digivolve_onto_tamer: &[SpiritEvolution {
        method: TamerEvolutionMethod::Requirement {
            printed_cost_level: 3,
        },
        color: Some(Color::Purple),

        cost: SpiritCost::PrintedLine,
        ..SpiritEvolution::EMPTY
    }],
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
                "[On Play] [When Digivolving] Until the end of your opponent's turn, change the original color of 1 of your opponent's Digimon or Tamers to 1 non-white color.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体の元々の色を白以外の1色に変更する。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師的原始顏色將變更成白色以外的1種顏色。",
                "【登场时】【进化时】直到对方的回合结束为止，将对方1只数码宝贝/驯兽师从原本的颜色变更为白色以外的1种颜色。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] 1 of your Digimon or Tamers may digivolve into a level 4 card with the [Hybrid] trait in the trash with the digivolution cost reduced by 1.",
                "【アタック時】自分のデジモン/テイマー1体をトラッシュの特徴に「ハイブリッド体」を持つLv.4のカードに支払う進化コスト-1で進化できる。",
                "【攻擊時】我方1隻數碼寶貝/馴獸師可以耗費進化消耗值-1進化成廢卡區中擁有「混合體」特徵Lv.4的卡片。",
                "【攻击时】可以将我方1只数码宝贝/驯兽师以需支付的进化费用-1进化成废弃区中拥有“混合体”特征的Lv.4卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 Tamer card with a play cost of 4 or less from your trash without paying the cost.",
                "【消滅時】自分のトラッシュから、登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方廢卡區中，1張登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的废弃区中，不支付费用登场1张登场费用不高于4的驯兽师卡牌。",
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
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_jump(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_on_deletion_play_tamer(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE3: CardDef = CardDef {
        number: "T-P3",
        name: "Purple3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static VELGRMON: CardDef = CardDef {
        number: "T-VEL",
        name: "ベルグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[],
        ..CardDef::EMPTY
    };
    static OPP_RED: CardDef = CardDef {
        number: "T-OR",
        name: "OppRedmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A purple Lv.4 [Hybrid] trash target whose printed line accepts a purple Lv.3 source.
    static HYBRID4: CardDef = CardDef {
        number: "T-H4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        traits: &[],
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(3),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static CHEAP_TAMER: CardDef = CardDef {
        number: "T-CT",
        name: "木村輝一",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(4),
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

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: change an opponent Digimon's original color to a non-white colour (blue).
    #[test]
    fn digivolving_changes_opponent_original_color() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &OPP_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT18-078".into()];
        g.players[0].deck = vec!["T-P3".into()];
        g.players[1].battle.push(inst(20, &["T-OR"])); // an opponent RED Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // Blue
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let cols = crate::effective_colors(c, &reg, 20);
        assert!(
            cols.contains(&Color::Blue),
            "the opponent's original colour is now blue"
        );
        assert!(
            !cols.contains(&Color::Red),
            "the original red colour was replaced"
        );
    }

    // (Q3030, this card's own official Q&A): "What happens if a Digimon that gained a
    // colour has its original colour changed? … It retains the gained colour. Gained colours
    // don't affect the original colour." BT6-077 Rebellimon is a REAL card whose `[All Turns]`
    // persistent grants itself `Modifier::AddColor(Black)` (an EFFECT layer, not a (Rule) — this
    // engine has no colour-granting (Rule) form) on top of its printed Purple. Changing its
    // ORIGINAL colour to blue must REPLACE the printed purple but leave the gained black in place.
    //
    #[test]
    fn digivolving_keeps_targets_gained_colour_q3030() {
        let rebellimon = crate::cards::card("BT6-077").expect("BT6-077 is a registered card");
        let reg = Registry::new(vec![&CARD, &PURPLE3, rebellimon]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P3"]));
        g.players[0].hand = vec!["BT18-078".into()];
        g.players[0].deck = vec!["T-P3".into()];
        // Printed purple; `[All Turns]` self-grants Modifier::AddColor(Black) — live unconditionally.
        g.players[1].battle.push(inst(20, &["BT6-077"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // Blue
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let cols = crate::effective_colors(c, &reg, 20);
        assert!(
            cols.contains(&Color::Blue),
            "the opponent's ORIGINAL colour is now blue"
        );
        assert!(
            !cols.contains(&Color::Purple),
            "the printed purple original colour was REPLACED, not unioned (Q2080)"
        );
        assert!(
            cols.contains(&Color::Black),
            "Q3030: the [All Turns]-GAINED black colour survives the original-colour override"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_changes_opponent_original_color() {
        let reg = Registry::new(vec![&CARD, &OPP_RED]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-078".into()];
        g.players[1].battle.push(inst(20, &["T-OR"])); // an opponent RED Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&20) => {
                    e.answer_choice(Answer::Iids(vec![20]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(1)), // Blue
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let cols = crate::effective_colors(c, &reg, 20);
        assert!(
            cols.contains(&Color::Blue),
            "the opponent's original colour is now blue (from [On Play])"
        );
        assert!(
            !cols.contains(&Color::Red),
            "the original red colour was replaced"
        );
    }

    // [When Attacking]: a purple Lv.3 source digivolves into a Lv.4 [Hybrid] in the trash (cost − 1).
    #[test]
    fn attacking_digivolves_source_into_trash_hybrid_discounted() {
        let reg = Registry::new(vec![&CARD, &PURPLE3, &HYBRID4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-078"])); // Duskmon attacker
        g.players[0].battle.push(inst(2, &["T-P3"])); // a purple Lv.3 source to digivolve
        g.players[0].deck = vec!["T-P3".into(); 3];
        g.players[0].trash = vec!["T-H4".into()]; // the digivolve target in the trash
        g.players[1].battle.push(inst(20, &["T-P3"]));
        g.players[1].battle[0].suspended = true;
        let mem_before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let host = locations
                        .iter()
                        .position(|location| {
                            location.as_ref().is_some_and(|location| location.iid == 2)
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source survives");
        assert_eq!(
            src.stack_top().map(String::as_str),
            Some("T-H4"),
            "the source digivolved into the trash Hybrid"
        );
        // printed line cost 3 reduced by 1 = 2 paid (plus §8-1-3 draw doesn't change memory).
        assert_eq!(c.memory, mem_before - 2, "cost 3 − 1 = 2 paid");
    }

    // Q3033: the −1 is a price, not a waiver. A YELLOW Lv.3 source meets no printed line of the
    // purple-Lv.3-only [Hybrid] in the trash, so nothing digivolves and nothing is paid.
    #[test]
    fn a_source_the_printed_line_rejects_is_not_offered() {
        static YELLOW3: CardDef = CardDef {
            number: "T-Y3",
            name: "Yellow3mon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURPLE3, &YELLOW3, &HYBRID4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT18-078"]));
        g.players[0].battle.push(inst(2, &["T-Y3"])); // yellow Lv.3 — the trash line refuses it
        g.players[0].battle.push(inst(3, &["T-P3"])); // purple Lv.3 — the trash line accepts it
        g.players[0].deck = vec!["T-P3".into(); 3];
        g.players[0].trash = vec!["T-H4".into()];
        g.players[1].battle.push(inst(20, &["T-P3"]));
        g.players[1].battle[0].suspended = true;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseGrouped {
                    locations, combos, ..
                } => {
                    let wanted: Vec<crate::Iid> = {
                        let options: Vec<crate::Iid> = locations
                            .iter()
                            .filter_map(|location| location.as_ref().map(|location| location.iid))
                            .collect();
                        {
                            assert!(
                                !options.contains(&2),
                                "the yellow Lv.3 the printed line rejects is not offered as a source"
                            );
                            let first = options.first().copied().expect("a source");
                            vec![first]
                        }
                    };
                    let host = locations
                        .iter()
                        .position(|location| {
                            location
                                .as_ref()
                                .is_some_and(|location| Some(&location.iid) == wanted.first())
                        })
                        .expect("requested evolution source");
                    let card_indices: Vec<_> = (0..locations.len())
                        .filter(|&index| {
                            locations[index].is_none()
                                && combos
                                    .iter()
                                    .any(|pair| pair.contains(&host) && pair.contains(&index))
                        })
                        .collect();
                    let card = card_indices[0];
                    e.answer_choice(Answer::Indices(vec![card, host]))
                }

                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        !options.contains(&2),
                        "the yellow Lv.3 the printed line rejects is not offered as a source"
                    );
                    let first = options.first().copied().expect("a source");
                    e.answer_choice(Answer::Iids(vec![first]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let refused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("source survives");
        assert_eq!(refused.stack(), ["T-Y3"], "the rejected source never moved");
        let usable = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("usable source");
        assert_eq!(
            usable.stack(),
            ["T-P3", "T-H4"],
            "the accepted source jumped"
        );
    }

    // inherited [On Deletion]: on deletion, play a ≤4-cost Tamer from the trash for free.
    #[test]
    fn inherited_on_deletion_plays_cheap_tamer_from_trash() {
        let reg = Registry::new(vec![&CARD, &VELGRMON, &CHEAP_TAMER, &DELETER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -5; // p1's side (turn=1) — positive memory would end the turn and bar the activation
        g.next_iid = 40;
        // A carrier (top T-VEL) with BT18-078 BURIED — its [Inherited][On Deletion] box is live only
        // as a digivolution card. A ≤4-cost Tamer waits in the trash.
        g.players[0].battle.push(inst(1, &["BT18-078", "T-VEL"]));
        g.players[0].trash = vec!["T-CT".into()];
        g.players[1].battle.push(inst(20, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 20 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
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
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Duskmon was deleted"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CT")),
            "the ≤4-cost Tamer was played from the trash for free"
        );
    }

    // `digivolve_onto_tamer` (§8-1 ＜Spirit Evolution＞), actually taken: proved by completing the
    // digivolution onto a Tamer and reading the memory it cost, not by inspecting the field.
    #[test]
    fn spirit_evolution_completes_onto_a_tamer() {
        static SPIRIT_TAMER: CardDef = CardDef {
            number: "T-STAM",
            name: "Spirit Tamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static SPIRIT_FILL: CardDef = CardDef {
            number: "T-SFILL",
            name: "Fillmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
            Instance::new(iid, vec![card.to_string()])
        }
        let reg = Registry::new(vec![&CARD, &SPIRIT_TAMER, &SPIRIT_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 12;
        g.next_iid = 100;
        g.players[0].battle.push(tamer_inst(1, "T-STAM"));
        g.players[0].hand = vec!["BT18-078".into()];
        g.players[0].deck = vec!["T-SFILL".into(); 6]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(c.memory, 12 - 3, "the spirit line cost 3");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT18-078"),
            "the Hybrid stacked onto the Tamer"
        );
    }
}
