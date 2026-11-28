//! BT16-061 DoruGreymon（ドルグレモン） — Digimon / Black,Purple / Lv.5 / DP 7000 / play 7 / Ultimate / Data
//! Traits: Beast Dragon · X-Antibody · SoC
//! Digivolve: Black,Purple Lv.4: Cost 4.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[Dorugamon] in name or w/[SoC] trait: Cost 3.
//! [Effect]
//!   ＜Collision＞ (During this Digimon's attack, all of your opponent's Digimon gain ＜Blocker＞,
//!     and the opponent blocks if able.)
//!   [All Turns] When an attack target is switched, this Digimon with an [SoC] trait Tamer card in
//!     its digivolution cards may digivolve into a Digimon card with the [Beast Dragon], [Undead] or
//!     [SoC] trait in the hand without paying the cost.
//! [Inherited] [All Turns] [Once Per Turn] When this Digimon deletes another Digimon, you may play 1
//!     card with the [X Antibody] or [SoC] trait and a play cost of 5 or less from your trash without
//!     paying the cost.
//! [Security] (none)
//!
//! References: Q2649.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt16_061::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt16_061::DIGIVOLVE_TARGET;
use crate::decision::prompt::catalog::bt16_061::PLAY_GATE;
use crate::decision::prompt::catalog::bt16_061::PLAY_PICK;

/// Whether THIS Digimon's digivolution cards contain a Tamer with the [SoC] trait.
fn soc_tamer_in_stack(ctx: &Ctx, me: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&me) else {
        return false;
    };
    inst.under_cards(ctx.registry).any(|(_, d)| {
        d.printed_card_type() == CardType::Tamer
            && crate::card_query::catalog::bt16_061::TRAIT_EXACT_1.matches(&d)
    })
}

/// A hand Digimon with the [Beast Dragon], [Undead] or [SoC] trait.
fn beast_dragon_undead_or_soc(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (crate::card_query::catalog::bt16_061::TRAIT_EXACT_2.matches(&d)
            || crate::card_query::catalog::bt16_061::TRAIT_EXACT_3.matches(&d)
            || crate::card_query::catalog::bt16_061::TRAIT_EXACT_1.matches(&d))
}

/// `[All Turns]` `When::TargetSwitched`: free-digivolve into a hand trait-Digimon (reqs kept, Q2649).
fn on_target_switched(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };

    // "this Digimon with an [SoC] trait Tamer card in its digivolution cards" — the gating condition.
    if !soc_tamer_in_stack(ctx, me.clone()) {
        return Ok(Outcome::Nothing);
    }
    // The hand slots this Digimon may reach — the engine's own enumeration, narrowed to the
    // [Beast Dragon]/[Undead]/[SoC] traits this effect prints (Q2649: only the COST is waived).
    let cands: Vec<usize> = ctx.effect_digivolve_candidates(
        &me,
        CardZone::Hand,
        &crate::effect_evolution::catalog::bt16_061::RESPECT.mode(),
        LineScope::PrintedRequirements,
        None,
        &|d| beast_dragon_undead_or_soc(d),
    );
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_TARGET)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&hand_index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
            controller: ctx.controller,
            target: me,
            hand_index,
            payment: Payment::WithoutPaying, // "without paying the cost" — Q1740: reqs still apply
            requirements: crate::effect_evolution::catalog::bt16_061::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// A trash card with the [X-Antibody] or [SoC] trait and a printed play cost ≤ 5.
fn x_antibody_or_soc_le5(d: LiveCard<'_>) -> bool {
    d.is_play_cost_at_most(5)
        && (crate::card_query::catalog::bt16_061::TRAIT_EXACT_4.matches(&d)
            || crate::card_query::catalog::bt16_061::TRAIT_EXACT_1.matches(&d))
}

/// Battle and direct effect deletion share the executing Digimon's trigger.
fn inherited_on_delete_play_from_trash(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<usize> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(x_antibody_or_soc_le5))
        .map(|(i, _)| i)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let opts: Vec<CardId> = cands
            .iter()
            .filter_map(|&i| ctx.game.trash(p).get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Trash,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Trash,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT16-061",
    name: "ドルグレモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Purple],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[Dorugamon] in name: Cost 3 (name-contains, alias-aware).
        DigivolveReq {
            level: Some(4),
            name: Some("ドルガモン"),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[SoC] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            traits: &["SoC"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::BEAST_DRAGON,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
    ],
    properties: &[Property::Collision],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When an attack target is switched, this Digimon with an [SoC] trait Tamer card in its digivolution cards may digivolve into a Digimon card with the [Beast Dragon], [Undead] or [SoC] trait in the hand without paying the cost.",
                "【お互いのターン】アタックの対象が変更されたとき、進化元に特徴に「SoC」を持つテイマーカードがあるこのデジモンを手札の特徴に「獣竜型」/「アンデッド型」/「SoC」を持つデジモンカードにコストを支払わずに進化できる。",
                "【雙方回合】攻擊對象變更時，進化元中有擁有「SoC」特徵馴獸師卡的此數碼寶貝不需耗費消耗值即可進化成手牌中擁有「獸龍型」/「不死型」/「SoC」特徵的數碼寶貝卡。",
                "【双方的回合】当攻击对象被变更时，可以不支付费用将进化源中存在拥有“SoC”特征的驯兽师卡牌的此数码宝贝进化成手牌中拥有“兽龙型”/“不死型”/“SoC”特征的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon deletes another Digimon, you may play 1 card with the [X Antibody] or [SoC] trait and a play cost of 5 or less from your trash without paying the cost.",
                "【お互いのターン】[ターンに1回]このデジモンが他のデジモンを消滅させたとき、自分のトラッシュから、特徴に「X抗体」/「SoC」を持つ登場コスト5以下のカード1枚をコストを支払わずに登場できる。",
                "【雙方回合】［每回合1次］此數碼寶貝消滅其他數碼寶貝時，從我方廢卡區中，1張擁有「X抗體」/「SoC」特徵登場消耗值5以下的卡片不需耗費消耗值即可登場。",
                "【双方的回合】[每回合1次]当此数码宝贝消灭其它的数码宝贝时，可以从我方的废弃区中，不支付费用登场1张拥有“X抗体”/“SoC”特征且登场费用不高于5的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::TargetSwitched,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_target_switched(ctx),
            },
        ),
        Effect::new(
            When::WhenDeletesDigimon,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_delete_play_from_trash(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SOC_TAMER: CardDef = CardDef {
        number: "T-SOC",
        name: "SoCTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Purple],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    // A hand Mega [Beast Dragon] whose printed Lv.5 black line accepts DoruGreymon (Lv.5 black) — the
    // free-digivolve target (Dorugoramon-shaped).
    static MEGA_BD: CardDef = CardDef {
        number: "T-MBD",
        name: "ドルゴラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static OPP_BLK: CardDef = CardDef {
        number: "T-OBLK",
        name: "OppBlkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        properties: &[Property::Blocker],
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An [X-Antibody] trait Digimon (cost 5) to sit in the trash for the inherited box.
    static TRASH_X: CardDef = CardDef {
        number: "T-TX",
        name: "ドルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn has_printed_collision() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["BT16-061"], false));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "printed ＜Collision＞"
        );
    }

    // [All Turns] TargetSwitched: DoruGreymon (with an [SoC] Tamer under it) attacks the player; the
    // opp blocks (target switch) → DoruGreymon may free-digivolve into the hand Mega [Beast Dragon].
    #[test]
    fn target_switch_free_digivolves_into_hand_trait_digimon() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &MEGA_BD, &OPP_BLK, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // DoruGreymon (Lv.5 black,purple) with an [SoC] Tamer under it.
        g.players[0]
            .battle
            .push(inst(1, &["T-SOC", "BT16-061"], false));
        g.players[0].hand = vec!["T-MBD".into()]; // the free-digivolve target
        g.players[0].deck = vec!["T-WEAK".into(), "T-WEAK".into()];
        // Opp has a printed Blocker so the §12 block switches the target.
        g.players[1].battle.push(inst(10, &["T-OBLK"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut digivolve_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                digivolve_gate_seen = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10])) // forced/normal block → target switch
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    digivolve_gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // free-digivolve
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            digivolve_gate_seen,
            "the TargetSwitched free-digivolve gate was offered"
        );
        let c = e.committed();
        // iid 1's stack now has the Mega [Beast Dragon] on top (it digivolved).
        let me = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("DoruGreymon instance");
        assert_eq!(
            me.stack_top().map(String::as_str),
            Some("T-MBD"),
            "free-digivolved into the hand Mega"
        );
    }

    /// A [Beast Dragon] printing whose only line wants a RED Lv.5 — this black/purple DoruGreymon
    /// never meets it.
    static MEGA_BD_RED: CardDef = CardDef {
        number: "T-MBDR",
        name: "ドルゴラモンR",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::BEAST_DRAGON],
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };

    // Q2649/Q1740: only the COST is waived. With only the red printing in hand there is nothing to
    // ask about — no gate.
    #[test]
    fn no_hand_card_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &SOC_TAMER, &MEGA_BD_RED, &OPP_BLK, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-SOC", "BT16-061"], false));
        g.players[0].hand = vec!["T-MBDR".into()];
        g.players[0].deck = vec!["T-WEAK".into(), "T-WEAK".into()];
        g.players[1].battle.push(inst(10, &["T-OBLK"], false));
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&DIGIVOLVE_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(!saw_gate, "no hand card it can reach → no gate");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-MBDR"),
            "the red line refuses the black/purple DoruGreymon"
        );
        assert_eq!(c.memory, 5, "nothing was paid");
    }

    // With BOTH printings in hand only the one whose line accepts this DoruGreymon is offered.
    #[test]
    fn the_target_pick_offers_only_the_card_the_line_accepts() {
        let reg = Registry::new(vec![
            &CARD,
            &SOC_TAMER,
            &MEGA_BD,
            &MEGA_BD_RED,
            &OPP_BLK,
            &WEAK,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0]
            .battle
            .push(inst(1, &["T-SOC", "BT16-061"], false));
        g.players[0].hand = vec!["T-MBDR".into(), "T-MBD".into()];
        g.players[0].deck = vec!["T-WEAK".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OBLK"], false));
        let mut e = Engine::new(g, &reg);
        let mut offered: Option<Vec<CardId>> = None;
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            let is_target_pick = d.prompt.label.as_ref() == Some(&DIGIVOLVE_TARGET);
            r = match d.kind.selection_kind() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    if is_target_pick {
                        offered = Some(options.clone());
                    }
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            offered,
            Some(vec!["T-MBD".to_string()]),
            "the red printing is not a legal destination"
        );
    }

    // Inherited [All Turns][OPT] WhenWinningBattle: DoruGreymon deletes a weaker opponent in battle →
    // may free-play an [X-Antibody] ≤cost5 from the trash.
    #[test]
    fn inherited_plays_x_antibody_from_trash_on_battle_delete() {
        let reg = Registry::new(vec![&CARD, &TRASH_X, &WEAK, &MEGA_BD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 40;
        // DoruGreymon buried under a 12000 top so its INHERITED box is live (and it survives the battle).
        g.players[0]
            .battle
            .push(inst(1, &["BT16-061", "T-MBD"], false));
        g.players[0].trash = vec!["T-TX".into()]; // an [X-Antibody] cost-5 card in trash
        // A weaker SUSPENDED opponent the 12000 top deletes in battle and survives.
        g.players[1].battle.push(inst(10, &["T-WEAK"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut play_gate_seen = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e) {
                play_gate_seen = true;
            }
            r = match d.kind.selection_kind() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    play_gate_seen = true;
                    e.answer_choice(Answer::Bool(true)) // play from trash
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(
            play_gate_seen,
            "the WhenWinningBattle play-from-trash gate was offered"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the weaker opponent was deleted in battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-TX")),
            "the [X-Antibody] card was played from the trash for free"
        );
    }
    #[test]
    fn collision_forces_an_unprinted_blocker() {
        crate::persistent_test_support::assert_collision_grants_blocker(&CARD);
    }
}
