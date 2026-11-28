//! BT18-088 Takuya Kanbara & Koji Minamoto（神原拓也＆源輝二） — Tamer / Red·Yellow / play cost 5.
//! Effect: [Security] Play this card without paying the cost.
//!         [Start of Your Turn] If you have 2 or less memory, set it to 3.
//!         [Start of Your Main Phase] You may place up to 1 [Hybrid] trait card with different names
//!           from your trash under this Tamer. For each of your other Tamers, add 2 to the maximum
//!           number this effect may place.
//!         (Rule) Name: Also treated as [Takuya Kanbara]/[Koji Minamoto].
//! Inherited: [End of Your Turn] [Once Per Turn] This Digimon with the [Hybrid] or [Ten Warriors] trait
//!           may attack a player.
//! Security: (the [Security] box above)
//! Q&A: Q3045 — the [Start of Your Main Phase] max scaling is 1 + 2 per OTHER Tamer (so with 1 other
//!      Tamer you place up to 3 different-named [Hybrid] cards). Q3046 — the inherited may-attack can't
//!      be performed during an existing attack (no new attack declaration mid-attack).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_088::ATTACK_GATE;
use crate::decision::prompt::catalog::bt18_088::PLACE_PICK;

/// A [Hybrid]-trait card (the placeable cost predicate).
fn is_hybrid_card(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::bt18_088::TRAIT_EXACT_1.matches(&d)
}

/// "this Digimon with the [Hybrid] or [Ten Warriors] trait" — the carrier-trait gate.
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt18_088::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt18_088::TRAIT_EXACT_2.matches(&d)
}

/// `[Start of Your Turn]`: if memory ≤2, set to 3.
fn start_turn_set_memory(ctx: &Ctx) -> RunResult {
    if ctx.memory_for(ctx.controller) > 2 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::SetMemory {
        player: ctx.controller,
        value: 3,
    }]))
}

/// `[Start of Your Main Phase]`: place up to `1 + 2×(other Tamers)` DIFFERENT-NAMED [Hybrid] cards
/// from trash under THIS Tamer (Q3045).
fn start_main_place_hybrids(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "For each of your OTHER Tamers, add 2 to the maximum" → max = 1 + 2×(other Tamer instances).
    let other_tamers = ctx
        .game
        .battle(p)
        .filter(|i| i.iid() != me)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    let max = 1 + 2 * other_tamers;
    // "[Hybrid] trait card with different names" — the candidate set is the trash [Hybrid] cards
    // DEDUPED by name (first occurrence of each distinct name wins), so the player can only ever pick
    // distinct-named cards (Q3045). Offer up to `max` of them ("up to N" mass pick → label only).
    let mut indices: Vec<usize> = Vec::new();
    let mut opts: Vec<CardId> = Vec::new();
    // "different names" compared as name IDENTITIES: 完全同一名称 makes two cards printing one
    // collision name different names, so the dedup key carries each card's family.
    let mut seen_names: Vec<crate::NameIdentity<'static>> = Vec::new();
    for (i, c) in ctx.game.trash(p).iter().enumerate() {
        let Some(d) = ctx.registry.get(c) else {
            continue;
        };
        let key = d.name_identity();
        if !is_hybrid_card(d) || seen_names.contains(&key) {
            continue;
        }
        seen_names.push(key);
        indices.push(i);
        opts.push(c.clone());
    }
    if opts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let cap = (max.min(opts.len())) as u8;
    let picked =
        ctx.for_ordered_placement(ctx.pick_from_cards_prompt(opts, 0, cap, &PLACE_PICK), &[])?;
    if picked.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // Map the picked positions back to their trash indices (the candidate list is already
    // distinct-named, so no further dedup is needed).
    let chosen: Vec<usize> = picked
        .iter()
        .filter_map(|&pos| indices.get(pos).copied())
        .collect();
    if chosen.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlaceTrashCardsUnder {
        order: PlacementOrder::Selected,
        player: p,
        host: me,
        indices: chosen,
        below_top: false,
    }]))
}

/// Inherited `[End of Your Turn][OPT]`: the carrier — if it has the [Hybrid] or [Ten Warriors] trait —
/// may attack a player (Q3046: not during an existing attack).
fn inherited_eot_attack_player(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of YOUR Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // Q3046: a new attack can't be declared during an existing attack.
    if ctx.game.current_attack().is_some() {
        return Ok(Outcome::Nothing);
    }
    // "This Digimon with the [Hybrid] or [Ten Warriors] trait" — the carrier's effective traits.
    if !top_card_def(ctx.game, ctx.registry, &me).is_some_and(|d| hybrid_or_ten_warriors(&d)) {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&ATTACK_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker: me,
        scope: OptionalAttackScope::Player,
        end_of_turn: true,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT18-088",
    name: "神原拓也＆源輝二",
    card_type: CardType::Tamer,
    colors: &[Color::Red, Color::Yellow],
    play_cost: CardNumber::new(5),
    also_named: &["神原拓也", "源輝二"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If you have 2 or less memory, set it to 3.",
                "【自分のターン開始時】メモリーが2以下なら、3にする。",
                "【我方回合開始時】記憶體在2以下時，會變成3。",
                "【我方的回合开始时】若内存值不多于2，则将内存值变为3。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] You may place up to 1 [Hybrid] trait card with different names from your trash under this Tamer. For each of your other Tamers, add 2 to the maximum number this effect may place.",
                "【自分のメインフェイズ開始時】自分のトラッシュから、特徴に「ハイブリッド体」を持ち、名称の異なるカード1枚までをこのテイマーの下に置ける。他の自分のテイマー1体ごとに、この効果で置ける枚数の上限+2。",
                "【我方主要階段開始時】從我方廢卡區中，可將至多1張擁有「混合體」特徵名稱不同的卡片放置在此馴獸師下面。我方每有1隻其他的馴獸師，以此效果可以放置的張數上限+2。",
                "【我方的主要阶段开始时】可以从我方的废弃区中，将最多1张拥有“混合体”特征且名称不同的卡牌置于此驯兽师的下方。我方的场上每存在1张其他驯兽师，通过此效果可以放置的张数上限+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] This Digimon with the [Hybrid] or [Ten Warriors] trait may attack a player.",
                "【自分のターン終了時】[ターンに1回]特徴に「ハイブリッド体」/「十闘士」を持つこのデジモンでプレイヤーにアタックできる。",
                "【我方回合結束時】［每回合1次］可以使用擁有「混合體」/「十鬥士」特徵的此數碼寶貝攻擊玩家。",
                "【我方的回合结束时】[每回合1次]可以用拥有“混合体”/“十斗士”特征的此数码宝贝攻击玩家。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_turn_set_memory(ctx),
            },
        ),
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_main_place_hybrids(ctx),
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_eot_attack_player(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HYBRID_A: CardDef = CardDef {
        number: "T-HA",
        name: "Agnimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        form: Form::Hybrid,
        traits: &[],
        ..CardDef::EMPTY
    };
    static HYBRID_B: CardDef = CardDef {
        number: "T-HB",
        name: "Wolfmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        form: Form::Hybrid,
        traits: &[],
        ..CardDef::EMPTY
    };
    static OTHER_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "Othertamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CARRIER_HYBRID: CardDef = CardDef {
        number: "T-CH",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        traits: &[],
        form: Form::Hybrid,
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn alias_names() {
        assert!(crate::test_name_is(&CARD, "神原拓也"));
        assert!(crate::test_name_is(&CARD, "源輝二"));
        assert!(crate::test_name_is(&CARD, "神原拓也＆源輝二"));
    }

    // [Start of Your Turn]: ≤2 memory → set to 3.
    #[test]
    fn start_turn_sets_memory_to_three() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Unsuspend;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-088"], false));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            3,
            "memory set to 3 at start of your turn"
        );
    }

    // [Start of Your Main Phase]: with 1 OTHER Tamer, place up to 3 different-named [Hybrid] cards.
    #[test]
    fn start_main_places_up_to_scaled_max_distinct_names() {
        let reg = Registry::new(vec![&CARD, &HYBRID_A, &HYBRID_B, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // one AdvancePhase lands on Main → fires [Start of Your Main Phase]
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-088"], true)); // this Tamer (suspended is fine)
        g.players[0].battle.push(inst(2, &["T-OT"], true)); // 1 OTHER Tamer → max = 1 + 2 = 3
        // Two DISTINCT-named [Hybrid] cards + a duplicate name in trash.
        g.players[0].trash = vec!["T-HA".into(), "T-HB".into(), "T-HA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::AdvancePhase); // Breeding → Main fires [Start of Your Main Phase]
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // pick the two distinct-named [Hybrid] cards (positions 0 and 1).
                DecisionKind::ChooseCards { .. } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices(vec![0, 1]),
                    )
                }
                // Use the default pending order, retaining each gate.
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            3,
            "2 [Hybrid] cards placed under the Tamer (top + 2 under)"
        );
    }

    // Inherited [End of Your Turn][OPT]: a [Hybrid] carrier may attack a player.
    #[test]
    fn inherited_eot_carrier_attacks_player() {
        let reg = Registry::new(vec![&CARD, &CARRIER_HYBRID, &FILLER]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 6;
            g.memory = 3;
            g.next_iid = 50;
            g.players[0]
                .battle
                .push(inst(1, &[CARD.number, CARRIER_HYBRID.number], false));
            g.players[1].battle.push(inst(2, &[FILLER.number], true));
            g.players[1].security = vec![FILLER.number.into(); 2];
            g.players[1].deck = vec![FILLER.number.into(); 3];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Pass);
            let mut offered = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().unwrap().clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert_eq!(d.prompt.label.as_ref(), Some(ATTACK_GATE.text()));
                        offered = true;
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseMode { .. } => {
                        assert_eq!(
                            d.prompt.intent,
                            PickIntent::Breeding,
                            "no enemy target choice"
                        );
                        e.answer_choice(Answer::Number(0))
                    }
                    other => panic!("unexpected question: {other:?}"),
                };
            }
            assert!(offered);
            assert_eq!(r, StepResult::Idle);
            let attacks: Vec<_> = e
                .events()
                .iter()
                .filter_map(|event| match event {
                    ClientEvent::AttackDeclared {
                        attacker,
                        target,
                        switched: false,
                        ..
                    } => Some((attacker, target)),
                    _ => None,
                })
                .collect();
            assert_eq!(attacks.len(), usize::from(accept));
            if accept {
                assert_eq!(attacks[0].0.iid, Some(1));
                assert!(attacks[0].1.is_none());
            }
            assert_eq!(e.game().players[1].security.len(), 2 - usize::from(accept));
            assert!(e.game().players[1].battle.iter().any(|i| i.iid == 2));
        }
    }

    // [Security]: plays this Tamer for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FILL"], false));
        g.players[0].security = vec!["BT18-088".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT18-088")),
            "the Tamer played from security for free"
        );
    }

    // 完全同一名称 (PDF-02): the [Appmon] and non-[Appmon] 「ハックモン」 are DIFFERENT names, so
    // BOTH survive the "different names" dedup and both can be placed. Keying the set by
    // `d.name` offers only one of them.
    #[test]
    fn two_families_of_one_collision_name_are_both_offered() {
        static HUCK_PLAIN: CardDef = CardDef {
            number: "T-HKP",
            name: "ハックモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[],
            form: Form::Hybrid,
            ..CardDef::EMPTY
        };
        static HUCK_APPMON: CardDef = CardDef {
            number: "T-HKA",
            name: "ハックモン",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            traits: &[crate::TypeTrait::APPMON],
            form: Form::Hybrid,
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HUCK_PLAIN, &HUCK_APPMON, &OTHER_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT18-088"], true));
        g.players[0].battle.push(inst(2, &["T-OT"], true)); // 1 other Tamer → max 3
        g.players[0].trash = vec!["T-HKP".into(), "T-HKA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = crate::cards::common::act_with_placement_order(&mut e, Action::AdvancePhase);
        let mut guard = 0;
        let mut offered = 0usize;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { options, .. } => {
                    offered = options.len();
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Indices((0..options.len()).collect()),
                    )
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    crate::cards::common::resume_with_placement_order(
                        &mut e,
                        Answer::Number(options.len() as i32),
                    )
                }
                _ => crate::cards::common::resume_with_placement_order(&mut e, Answer::Bool(true)),
            };
        }
        assert_eq!(offered, 2, "both families are offered");
        let c = e.committed();
        let tamer = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("tamer");
        assert_eq!(
            tamer.stack().len(),
            3,
            "both 「ハックモン」 placed under the Tamer, got {:?}",
            tamer.stack()
        );
    }
}
