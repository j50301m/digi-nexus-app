//! BT11-009 Shoutmon + Star Sword（シャウトモン+スターソード） — digimon / red·yellow / Lv.3 / DP 4000 / play 5 / Rookie / Data / [Enhancement]·[Xros Heart].
//! Digivolve: colors red; cost 0; level 3.
//! Digivolve: colors yellow; cost 1; level 2.
//! Effect: このカード/デジモンの名称は「シャウトモン」と「スターモンズ」としても扱う。≪マテリアルセーブ1≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード1枚を自分のテイマー1体の下に置ける）【登場時】このターンの間、相手のデジモン1体をDP-3000。その後、2枚デジクロスしていたとき、DP2000以下の相手のデジモン1体を消滅させる。
//! [特殊登場] デジクロス-1:「シャウトモン」×「スターモンズ」登場するとき、手札/バトルエリアからこのカードの下に置ける。1枚ごとに登場コストをマイナスする
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

// §16-21 activation gate. The keyword's number is part of the keyword's printed name, not a
// promise about the board: the pick that follows is locked to min(x, matching), so a stack
// holding fewer still saves what it has.
use crate::decision::prompt::catalog::bt11_009::DEBUFF_PICK;
use crate::decision::prompt::catalog::bt11_009::DELETE_PICK;
use crate::decision::prompt::catalog::bt11_009::MAT_SAVE_GATE;
use crate::decision::prompt::catalog::bt11_009::MAT_SAVE_PROMPT;

fn material_save_1(ctx: &ActivationCtx) -> RunResult {
    material_save(ctx, 1, &MAT_SAVE_GATE, &MAT_SAVE_PROMPT)
}

fn on_play(ctx: &Ctx) -> RunResult {
    // "1 of your opponent's Digimon gets -3000 DP for the turn." (Mandatory when a target exists.)
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return xros2_delete_le_2000(ctx);
    };
    let debuff = vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }];
    // The "Then" reads the board the debuff left, so the Digimon it just pushed to ≤2000 DP is a
    // legal delete target and one the debuff failed to reach is not.
    Ok(Outcome::then_sequence(debuff, |ctx, _applied| {
        xros2_delete_le_2000(ctx)
    }))
}

/// "Then, if DigiXrosing with 2 cards, delete 1 of your opponent's Digimon with 2000 DP or less."
/// The play receipt records the two actual materials; current sources are not that receipt.
fn xros2_delete_le_2000(ctx: &Ctx) -> RunResult {
    if ctx.event.digixros_material_count() != Some(2) {
        return Ok(Outcome::Nothing);
    }
    let Some(victim) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(2000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: victim }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-009",
    name: "シャウトモン+スターソード",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(3),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::ENHANCEMENT, crate::TypeTrait::XROS_HEART],
    also_named: &["シャウトモン", "スターモンズ"],
    properties: &[Property::MaterialSave(1)],
    // DigiXros -1: [Shoutmon] × [Starmons] — two named max-1 slots.
    digixros: &[XrosReq {
        materials: &[
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["シャウトモン"]),
                ..XrosMaterialSpec::EMPTY
            },
            XrosMaterialSpec {
                name: crate::NameRequirement::Exact(&["スターモンズ"]),
                ..XrosMaterialSpec::EMPTY
            },
        ],
        cost_reduction: 1,
        distinct_numbers: false,
        distinct_names: false,
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] 1 of your opponent's Digimon gets -3000 DP for the turn. Then, if DigiXrosing with 2 cards, delete 1 of your opponent's Digimon with 2000 DP or less.",
                "【登場時】このターンの間、相手のデジモン1体をDP-3000。その後、2枚デジクロスしていたとき、DP2000以下の相手のデジモン1体を消滅させる。",
                "【登場時】此回合內，對方1隻數碼寶貝的DP值-3000。之後，2張卡片進行數碼合體時，消滅對方1隻DP值2000以下的數碼寶貝。",
                "【登场时】本回合中，对方1只数码宝贝的DP-3000。此后，当进行了2张卡牌的数码合体时，消灭对方1只DP不高于2000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "＜Material Save 1＞ (When this Digimon would be deleted, you may place 1 card in this Digimon's DigiXros requirements from this Digimon's digivolution cards under 1 of your Tamers.)",
                "≪マテリアルセーブ1≫（このデジモンが消滅するとき、このデジモンのデジクロス条件にある進化元のカード1枚を自分のテイマー1体の下に置ける）",
                "《儲存資料1》（此數碼寶貝將消滅時，可將在此數碼寶貝的數碼合體條件中的1張進化元卡放置在我方1隻馴獸師下面）",
                "《素材保存1》（当此数码宝贝将要被消灭时，可以将此数码宝贝的数码合体条件中的1张进化源卡牌置于我方1张驯兽师的下方）",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WouldBeDeletedSelf,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| material_save_1(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SHOUTMON: CardDef = CardDef {
        number: "T-SH",
        name: "シャウトモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static STARMONS: CardDef = CardDef {
        number: "T-ST",
        name: "スターモンズ",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::XROS_HEART],
        ..CardDef::EMPTY
    };
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OS",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A bigger opponent (5000 DP) that survives the -3000 debuff (2000 DP > 0) — so a hard play's
    // debuff alone does NOT remove it via the §17-1-3-1 "0 DP → deleted" rule.
    static OPP_BIG: CardDef = CardDef {
        number: "T-OB",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // also_named: matches [Shoutmon] and [Starmons] by name, plus its printed name.
    #[test]
    fn alias_names() {
        assert!(
            crate::test_name_is(&CARD, "シャウトモン"),
            "alias [Shoutmon]"
        );
        assert!(
            crate::test_name_is(&CARD, "スターモンズ"),
            "alias [Starmons]"
        );
        assert!(
            crate::test_name_is(&CARD, "シャウトモン+スターソード"),
            "printed name still matches"
        );
    }

    // DigiXros -1 with BOTH materials → cost 5 − 2 = 3; [On Play] -3000 then (2 cards) delete a ≤2000.
    #[test]
    fn digixros_two_materials_debuffs_and_deletes() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &STARMONS, &OPP_SMALL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-009".into()];
        g.players[0].battle.push(inst(1, &["T-SH"]));
        g.players[0].battle.push(inst(2, &["T-ST"]));
        // Two opponent Digimon ≤2000: one for the -3000 debuff, one for the delete.
        g.players[1].battle.push(inst(10, &["T-OS"]));
        g.players[1].battle.push(inst(11, &["T-OS"]));
        let before_mem = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        // Both opponents are ≤2000, so both picks (the -3000 debuff THEN the ≤2000 delete) offer
        // {10, 11}. Disambiguate the two `ChooseDigimon` steps by order: the first is the debuff
        // (target iid 10), the second is the delete (target iid 11).
        let mut digimon_picks = 0u32;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    digimon_picks += 1;
                    let target = if digimon_picks == 1 { 10 } else { 11 };
                    e.answer_choice(Answer::Iids(vec![target]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            before_mem - c.memory,
            3,
            "DigiXros -1 ×2 materials: 5 − 2 = 3 paid"
        );
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 11),
            "≤2000 opponent deleted (2 materials)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            0,
            "the other opponent got -3000"
        );
    }

    // The "Then" runs on the board the -3000 left: the opponent's only Digimon starts at 5000 DP and
    // is deletable ONLY because this effect's own first half pushed it to 2000. Reverting the
    // two-step split leaves the delete pick reading the pre-debuff DP, so it offers nothing.
    #[test]
    fn the_delete_sees_the_dp_its_own_debuff_left() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &STARMONS, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-009".into()];
        g.players[0].battle.push(inst(1, &["T-SH"]));
        g.players[0].battle.push(inst(2, &["T-ST"]));
        g.players[1].battle.push(inst(10, &["T-OB"])); // 5000 DP, the only opponent Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DigiXros {
            player: 0,
            hand_idx: 0,
            materials: vec![
                crate::XrosMaterialData::Battle(1),
                crate::XrosMaterialData::Battle(2),
            ],
        });
        let mut digimon_picks = 0u32;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(digimon_picks, 2, "the debuff pick, then the delete pick");
        assert!(
            e.committed().players[1].battle.iter().all(|i| i.iid != 10),
            "5000 − 3000 = 2000 ≤ 2000, so the Then deleted it"
        );
    }

    // A hard play (0 DigiXros materials) does the -3000 but NOT the delete clause.
    #[test]
    fn hard_play_only_debuffs_no_delete() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &STARMONS, &OPP_SMALL, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-009".into()];
        // The debuff target is the 5000-DP Bigmon (iid 10): -3000 → 2000 DP, so it SURVIVES (not
        // killed by the §17-1-3-1 "0 DP → deleted" rule). iid 11 is untouched. A hard play's count is
        // 0 (not 2), so the "delete ≤2000" clause must NOT run — both opponents stay.
        g.players[1].battle.push(inst(10, &["T-OB"]));
        g.players[1].battle.push(inst(11, &["T-OS"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // No delete: both opponents survive (only the -3000 happened).
        assert_eq!(
            c.players[1].battle.len(),
            2,
            "hard play does not run the 2-card delete clause"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            2000,
            "the debuffed opponent survives at 5000 − 3000"
        );
    }

    fn play_material_fact_survives_an_earlier_pending(digixros: bool) {
        static OBSERVER: CardDef = CardDef {
            number: "T-XROS-OBSERVER",
            name: "Material observer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            effects: &[Effect::new(
                When::WhenPlayed,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        let [play] = ctx.event.plays() else {
                            return Ok(crate::OutcomeData::Nothing);
                        };
                        let iid = &play.iid;
                        let iid = iid.clone();
                        if digivolution_card_count(ctx.game, &iid) == 2 {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::TrashDigivolutionAt {
                                    iid: iid.clone(),
                                    stack_indices: vec![0, 1]
                                        .into_iter()
                                        .map(|position| {
                                            crate::SelectedUnderCardData::test_selected(
                                                iid.clone(),
                                                position,
                                            )
                                        })
                                        .collect(),
                                    count: None,
                                },
                            ]))
                        } else {
                            Ok(crate::OutcomeData::Sequence(vec![
                                crate::OpData::PlaceUnderAsDigivolution {
                                    source: ctx.game.test_reference(1),
                                    host: iid.clone(),
                                },
                                crate::OpData::PlaceUnderAsDigivolution {
                                    source: ctx.game.test_reference(2),
                                    host: iid,
                                },
                            ]))
                        }
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &STARMONS, &OPP_BIG, &OBSERVER]);
        let mut g = Game::new();
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT11-009".into()];
        g.players[0].battle.push(inst(1, &["T-SH"]));
        g.players[0].battle.push(inst(2, &["T-ST"]));
        g.players[0].battle.push(inst(3, &["T-XROS-OBSERVER"]));
        g.players[1].battle.push(inst(10, &["T-OB"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(if digixros {
            Action::DigiXros {
                player: 0,
                hand_idx: 0,
                materials: vec![
                    crate::XrosMaterialData::Battle(1),
                    crate::XrosMaterialData::Battle(2),
                ],
            }
        } else {
            Action::PlayFromHand { player: 0, idx: 0 }
        });
        let mut observer_first = false;
        let mut picks = 0;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChoosePendingEffect { options } => {
                    let selected = options.iter().position(|o| o.card == "T-XROS-OBSERVER");
                    observer_first |= selected.is_some();
                    e.answer_choice(Answer::Number(selected.unwrap_or(options.len()) as i32))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(observer_first, "the material change must precede On Play");
                    assert_eq!(options, vec![10]);
                    let before = e.decision().unwrap().clone();
                    e = Engine::restore(e.snapshot(), &reg);
                    assert_eq!(e.decision(), Some(&before));
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![999])),
                        StepResult::AwaitDecision
                    );
                    assert_eq!(e.decision(), Some(&before));
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .find(|i| i.iid == 30)
                            .unwrap()
                            .stack()
                            .len(),
                        if digixros { 1 } else { 3 }
                    );
                    picks += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(observer_first);
        assert_eq!(
            picks,
            if digixros { 2 } else { 1 },
            "only the actual two-material play receives the delete clause"
        );
        assert_eq!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            !digixros
        );
        assert_eq!(e.committed().memory, if digixros { 7 } else { 5 });
    }

    #[test]
    fn two_actual_materials_still_count_after_an_earlier_effect_trashes_them() {
        play_material_fact_survives_an_earlier_pending(true);
    }

    #[test]
    fn a_hard_play_does_not_become_digixros_when_an_earlier_effect_adds_sources() {
        play_material_fact_survives_an_earlier_pending(false);
    }

    static TAMER9: CardDef = CardDef {
        number: "T-TM9",
        name: "Tamermon9",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static DELETER9: CardDef = CardDef {
        number: "T-DEL9",
        name: "Deletermon9",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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

    // <Material Save 1>: WouldBeDeletedSelf — with both DigiXros materials underneath and a Tamer
    // in play, deleting this Digimon offers saving 1 of the DigiXros materials under the Tamer.
    #[test]
    fn material_save_places_a_digixros_material_under_tamer() {
        let reg = Registry::new(vec![&CARD, &SHOUTMON, &STARMONS, &TAMER9, &DELETER9]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0]
            .battle
            .push(inst(1, &["T-SH", "T-ST", "BT11-009"]));
        g.players[0].battle.push(inst(2, &["T-TM9"]));
        g.players[0].battle.push(inst(3, &["T-DEL9"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(crate::card_test_choices::first_complete_selection(
                    &e.decision().unwrap().kind,
                )),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "Shoutmon + Star Sword left the field"
        );
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("tamer");
        assert!(
            tamer.stack().iter().any(|x| x == "T-SH" || x == "T-ST"),
            "a DigiXros material was saved under the Tamer"
        );
    }
}
