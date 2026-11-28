//! BT21-078 WereGarurumon（ワーガルルモン） — Digimon / Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine /
//!   [Beastkin]·[ADVENTURE].
//! Digivolve: Purple Lv.4: Cost 3. [Special Digivolution Condition] [Digivolve] Lv.4 w/[Garurumon] in
//!   name or w/[ADVENTURE] trait: Cost 3.
//! [Effect]
//!   [On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. If your Tamers
//!     have 2 or more total colors, add 1 to this effect's level maximum.
//!   [Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have
//!     the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon
//!     may attack.
//! [Inherited]
//!   ＜Alliance＞
//! [Security] (none)
//! Q&A: Q4588 — the ＜Alliance＞ grant is MANDATORY (must give to 1 of your Digimon). Q4589 — the granter
//!   and the attacker may be different Digimon. Q4590 — the "then" attack MAY be declined. Q4732 — the
//!   "then" attack is processed EVEN IF the "if [ADVENTURE]" condition isn't met (the trigger is any of
//!   your other Digimon being played/digivolving; only the grant is [ADVENTURE]-gated).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt21_078::DELETE_PICK;
/// Whether the controller's battle-area Tamers span 2 or more distinct colours.
fn tamers_two_or_more_colours(ctx: &Ctx) -> bool {
    let mut colours: Vec<Color> = Vec::new();
    {
        for inst in ctx.game.battle(ctx.controller) {
            if top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_tamer()) {
                for c in ctx.game.effective_colors(ctx.registry, &inst.iid()) {
                    if !colours.contains(&c) {
                        colours.push(c);
                    }
                }
            }
        }
    }
    colours.len() >= 2
}

fn on_play_delete(ctx: &Ctx) -> RunResult {
    let cap = if tamers_two_or_more_colours(ctx) {
        5
    } else {
        4
    };
    // "Delete 1 of your opponent's level 4-or-lower (cap) Digimon" — mandatory (forced when present).
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(cap),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT21-078",
    name: "ワーガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Garurumon] in name OR w/[ADVENTURE] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            name: Some("ガルルモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            traits: &["アドベンチャー"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::ADVENTURE],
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
                "[On Play] [When Digivolving] Delete 1 of your opponent's level 4 or lower Digimon. If your Tamers have 2 or more total colors, add 1 to this effect's level maximum.",
                "【登場時】【進化時】Lv.4以下の相手のデジモン1体を消滅させる。自分のテイマーの色合計が2色以上なら、この効果のLv.上限+1。",
                "【登場時】【進化時】消滅對方1隻Lv.4以下的數碼寶貝。若我方馴獸師合計有2種顏色以上時，此效果的Lv.上限+1。",
                "【登场时】【进化时】消灭对方1只等级不高于Lv.4的数码宝贝。若我方驯兽师的颜色合计为2种或更多，则此效果的Lv.数值上限+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When your other Digimon are played or digivolve, if any of them have the [ADVENTURE] trait, 1 of your Digimon gains ＜Alliance＞ for the turn. Then, 1 of your Digimon may attack.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが登場/進化したとき、そのデジモンが特徴に「アドベンチャー」を持つなら、ターン終了まで、自分のデジモン1体は≪連携≫を得る。その後、自分のデジモン1体でアタックできる。",
                "【我方回合】［每回合1次］我方其他數碼寶貝登場/進化時，若該數碼寶貝擁有「大冒險」特徵，在回合結束前，我方1隻數碼寶貝獲得《聯手》。之後，可以使用我方1隻數碼寶貝進行攻擊。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝登场/进化时，若该数码宝贝拥有“大冒险”特征，则直到回合结束为止，我方的1只数码宝贝获得《联协》效果。此后，可以用我方的1只数码宝贝进行攻击。",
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
                run: |ctx| on_play_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_delete(ctx),
            },
        ),
        Effect::new(
            When::WhenPlayedOrYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| {
                    adventure_ally_alliance_then_attack(
                        ctx,
                        &crate::card_query::catalog::bt21_078::TRAIT_EXACT_1,
                    )
                },
            },
        ),
    ],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Alliance)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURP4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static ADV: CardDef = CardDef {
        number: "T-ADV",
        name: "Advmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(0),
        traits: &[crate::TypeTrait::ADVENTURE],
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn digivolve_lines_ok() {
        assert!(CARD.digivolve.iter().all(|r| r.colors.len() <= 1));
        assert!(CARD.digivolve.iter().any(|r| r.name == Some("ガルルモン")));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アドベンチャー"])
        );
    }

    // [On Play]: with fewer than 2 Tamer colours, delete only a ≤Lv4 opponent Digimon (not the Lv.5).
    #[test]
    fn on_play_deletes_le4_only_without_two_tamer_colours() {
        let reg = Registry::new(vec![&CARD, &PURP4, &OPP4, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"], false)); // digivolve source
        g.players[0].hand = vec!["BT21-078".into()];
        g.players[0].deck = vec!["T-P4".into(); 2];
        g.players[1].battle.push(inst(2, &["T-OPP5"], false)); // Lv.5 — NOT a legal target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_choice = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    saw_choice = true;
                    // no legal ≤Lv4 target present → the delete pick must offer nothing
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(!saw_choice, "no ≤Lv4 opponent Digimon → no delete pick");
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "the Lv.5 survives"
        );
    }

    // Q1728: current Tamer colors include colors gained by effects.
    #[test]
    fn a_tamer_recoloured_by_effect_raises_the_level_cap() {
        static PURPLE_TAMER: CardDef = CardDef {
            number: "T-PT",
            name: "Purpletamer",
            card_type: CardType::Tamer,
            colors: &[Color::Purple],
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PURP4, &PURPLE_TAMER, &OPP5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"], false));
        let mut tamer = inst(3, &["T-PT"], false); // printed mono-PURPLE
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(tamer);
        g.players[0].hand = vec!["BT21-078".into()];
        g.players[0].deck = vec!["T-P4".into(); 2];
        g.players[1].battle.push(inst(2, &["T-OPP5"], false)); // Lv.5 — legal only at cap 5
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Number(2), Answer::Iids(vec![2])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "the Tamer is purple+red NOW ⇒ 2 colours ⇒ cap 5 ⇒ the Lv.5 was deleted"
        );
    }

    // [On Play]: a ≤Lv4 opponent Digimon is deleted (mandatory) — driven via an actual PlayFromHand
    // (effect[1]'s Digivolve-driven variant is exercised separately below).
    #[test]
    fn on_play_deletes_le4_target() {
        let reg = Registry::new(vec![&CARD, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT21-078".into()];
        g.players[1].battle.push(inst(2, &["T-OPP4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤Lv4 target was deleted on play"
        );
    }

    // [When Digivolving]: the identical body driven via Action::Digivolve — separate effect slot [1].
    #[test]
    fn when_digivolving_deletes_le4_target() {
        let reg = Registry::new(vec![&CARD, &PURP4, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-P4"], false));
        g.players[0].hand = vec!["BT21-078".into()];
        g.players[0].deck = vec!["T-P4".into(); 2];
        g.players[1].battle.push(inst(2, &["T-OPP4"], false));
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 2),
            "the ≤Lv4 target was deleted"
        );
    }

    // [Your Turn]: playing another [ADVENTURE] Digimon → grant ＜Alliance＞ to a Digimon (mandatory).
    #[test]
    fn other_adventure_play_grants_alliance() {
        let reg = Registry::new(vec![&CARD, &ADV, &PURP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT21-078"], false)); // the observer
        g.players[0].hand = vec!["T-ADV".into()]; // the [ADVENTURE] Digimon to play (the trigger)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 1, .. } => {
                    e.answer_choice(Answer::Iids(vec![1]))
                } // grant to WereGarurumon
                DecisionKind::ChooseDigimon { min: 0, .. } => e.answer_choice(Answer::Iids(vec![])), // decline the "then" attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Alliance),
            "granted ＜Alliance＞"
        );
    }
    #[test]
    fn alliance_lands_before_attack_and_non_adventure_still_attacks() {
        let reg = Registry::new(vec![&CARD, &ADV, &PURP4, &OPP4]);
        for adventure in [false, true] {
            for accept in [false, true] {
                let mut g = Game::new();
                g.phase = Phase::Main;
                g.turn_count = 5;
                g.memory = 2;
                g.next_iid = 30;
                g.players[0].battle =
                    vec![inst(1, &["BT21-078"], false), inst(2, &["T-P4"], false)];
                g.players[0].hand = vec![if adventure { "T-ADV" } else { "T-P4" }.into()];
                g.players[1].battle.push(inst(10, &["T-OPP4"], true));
                g.players[1].deck = vec!["T-OPP4".into(); 2];
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
                let mut saw_gate = false;
                for _ in 0..30 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().unwrap().clone();
                    r = match d.kind.selection_kind().clone() {
                        DecisionKind::ChooseDigimon { min: 1, .. } => {
                            e.answer_choice(Answer::Iids(vec![2]))
                        }
                        DecisionKind::ChooseDigimon {
                            min: 0, options, ..
                        } => {
                            assert!(!saw_gate, "attack is the only optional step");
                            saw_gate = true;
                            assert_eq!(
                                crate::has_keyword(e.game(), &reg, 2, Property::Alliance),
                                adventure
                            );
                            assert_eq!(e.game().memory, if adventure { 2 } else { -2 });
                            e = Engine::restore(e.snapshot(), &reg);
                            assert!(options.contains(&1));
                            assert!(!options.contains(&30));
                            e.answer_choice(Answer::Iids(if accept { vec![1] } else { vec![] }))
                        }
                        DecisionKind::ChooseDigimon { options, .. } => {
                            assert!(options.contains(&1));
                            assert!(!options.contains(&30), "newly played Digimon has no Rush");
                            e.answer_choice(Answer::Iids(vec![1]))
                        }
                        DecisionKind::ChooseMode { target_iids, .. } => {
                            let idx = target_iids.iter().position(|iid| *iid == Some(10)).unwrap();
                            e.answer_choice(Answer::Number(idx as i32))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected {other:?}"),
                    };
                }
                assert!(saw_gate);
                assert_eq!(r, StepResult::Idle);
                assert_eq!(
                    e.committed().players[1].battle.iter().any(|i| i.iid == 10),
                    !accept
                );
                assert_eq!(
                    e.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 1)
                        .unwrap()
                        .suspended,
                    accept
                );
                assert!(
                    !e.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == 2)
                        .unwrap()
                        .suspended
                );
            }
        }
    }
    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Alliance);
    }
}
