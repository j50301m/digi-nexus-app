//! EX11-069 Yuuki（ユウキ） — Tamer / Purple + Red / play cost 4 / [LIBERATOR].
//! [Effect]
//!   [Start of Your Main Phase] [On Play] By trashing 1 card in your hand, gain 1 memory.
//!   [Your Turn] [Once Per Turn] When one of your Digimon attacks, if you have 4 or fewer cards in your
//!     hand, it may digivolve into a [Dark Dragon] or [Evil Dragon] trait Digimon card in the trash with
//!     the digivolution cost reduced by 1.
//!   [End of All Turns] If you have 4 or fewer cards in your hand, by suspending this Tamer, you may
//!     return 1 [Evil], [Dark Dragon] or [Evil Dragon] trait card from your trash to the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//! Q&A:
//!   Q5939 — a [Security]-played copy of Yuuki (from a defending security check at the END of the
//!     opponent's turn) does NOT then get to activate its [End of All Turns] box: once the turn has
//!     ended, an [End of All Turns] trigger no longer fires (it triggers AT the turn's end).
//!
//! - effect[5] `[Security]`: play this Tamer for free.
//!
//! References: §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex11_069::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::ex11_069::DIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex11_069::RETURN_GATE;
use crate::decision::prompt::catalog::ex11_069::RETURN_PICK;
use crate::decision::prompt::catalog::ex11_069::TRASH_GATE;
use crate::decision::prompt::catalog::ex11_069::TRASH_PICK;

fn dark_or_evil_dragon(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_069::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_069::TRAIT_EXACT_2.matches(&d)
}

/// [Evil], [Dark Dragon] or [Evil Dragon] trait (the [End of All Turns] return pool).
fn evil_family(d: LiveCard<'_>) -> bool {
    crate::card_query::catalog::ex11_069::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::ex11_069::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::ex11_069::TRAIT_EXACT_2.matches(&d)
}

/// `[Start of Your Main Phase]`/`[On Play]` shared body: by trashing 1 hand card, gain 1 memory.
static TRASH_FOR_MEMORY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.own_hand().is_empty() {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_GATE),
        payment: CostPlan::One(CostPart::TrashHand {
            accept: |_, _| true,
            count: CostCardCount::Exact(1),
            auto_single: false,
            prompt: &TRASH_PICK,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: p,
                delta: 1,
            }]))
        }),
    }),
};

/// `[Your Turn] [Once Per Turn]` `When::WhenYouAttack`: when a friendly Digimon attacks and you have
/// ≤4 hand cards, it may digivolve into a [Dark Dragon]/[Evil Dragon] trash card (cost -1).
fn attack_trigger(ctx: &Ctx) -> bool {
    if ctx.game.turn() != ctx.controller {
        return false;
    }
    let Event::Attacking { iid: attacker, .. } = &ctx.event else {
        return false;
    };
    let attacker = attacker.clone();
    find_instance(ctx.game, attacker).is_some_and(|(p, _)| p == ctx.controller)
}

fn on_attack_digivolve(ctx: &ActivationCtx) -> RunResult {
    let Event::Attacking { iid: attacker, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let p = ctx.controller;
    // "if you have 4 or fewer cards in your hand".
    if ctx.game.hand_len(ctx.controller) > 4 {
        return Ok(Outcome::Nothing);
    }
    // Trash candidates: the [Dark Dragon]/[Evil Dragon] Digimon cards the attacker can go into.
    let cands: Vec<(usize, CardId)> = ctx
        .effect_digivolve_candidates(
            &attacker,
            CardZone::Trash,
            &crate::effect_evolution::catalog::ex11_069::RESPECT.mode(),
            LineScope::PrintedRequirements,
            None,
            &|d| d.printed_card_type() == CardType::Digimon && dark_or_evil_dragon(d),
        )
        .into_iter()
        .filter_map(|i| ctx.game.trash(p).get(i).cloned().map(|c| (i, c)))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some(&pick) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &DIGIVOLVE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((trash_index, _)) = cands.get(pick).cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: p,
            target: attacker,
            trash_index,
            payment: Payment::PrintedCost { discount: 1 },
            requirements: crate::effect_evolution::catalog::ex11_069::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// The [Evil]/[Dark Dragon]/[Evil Dragon] cards in your trash, with their trash indices.
fn return_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(evil_family))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[End of All Turns]` shared body: if ≤4 hand, by suspending this Tamer, you may return 1
/// [Evil]/[Dark Dragon]/[Evil Dragon] trash card to hand.
const END_OF_ALL_TURNS_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        if ctx.game.hand_len(ctx.controller) > 4 {
            return false; // "if you have 4 or fewer cards in your hand"
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" (fail-closed).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) {
            return false;
        }
        // "you may return 1 [Evil]/[Dark Dragon]/[Evil Dragon] trash card to hand" — the whole return is
        // optional (the suspend is its cost). §15-7-5: whether the trash holds one is read after the cost.

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&RETURN_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            let p = ctx.controller;

            // §15-7-2 / §15-8-3-7: the trash is read, and chosen from, on the post-cost board.
            let cands = return_candidates(ctx);
            if cands.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            let Some((trash_index, _)) = ctx
                .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
                .first()
                .and_then(|&pick| cands.get(pick).cloned())
            else {
                return Ok(Outcome::Nothing);
            };
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![trash_index],
            }]))
        }),
    }),
};

pub static CARD: CardDef = CardDef {
    number: "EX11-069",
    name: "ユウキ",
    card_type: CardType::Tamer,
    colors: &[Color::Purple, Color::Red],
    play_cost: CardNumber::new(4),
    traits: &[crate::TypeTrait::LIBERATOR],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[5],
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
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase] [On Play]",
                "【自分のメインフェイズ開始時】【登場時】",
                "【我方主要階段開始時】【登場時】",
                "【我方的主要阶段开始时】【登场时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] [On Play] By trashing 1 card in your hand, gain 1 memory.",
                "【自分のメインフェイズ開始時】【登場時】自分の手札1枚を破棄することで、メモリー+1。",
                "【我方主要階段開始時】【登場時】廢除我方手牌1張，記憶體+1。",
                "【我方的主要阶段开始时】【登场时】可丢弃我方的1张手牌，并使内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3, 4],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of All Turns]",
                "【お互いのターン終了時】",
                "【雙方回合結束時】",
                "【双方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of All Turns] If you have 4 or fewer cards in your hand, by suspending this Tamer, you may return 1 [Evil], [Dark Dragon] or [Evil Dragon] trait card from your trash to the hand.",
                "【お互いのターン終了時】自分の手札が4枚以下なら、このテイマーをレストさせることで、自分のトラッシュから、特徴に「小悪魔型」/「魔竜型」/「邪竜型」を持つカード1枚を手札に戻せる。",
                "【雙方回合結束時】若我方手牌在4張卡片以下，使此馴獸師休息，從我方廢卡區中，可將1張擁有「小惡魔型」/「魔龍型」/「邪龍型」特徵的卡片放回手牌。",
                "【双方的回合结束时】若我方持有的手牌不多于4张，则可将此驯兽师转换为休息状态，并可以从我方的废弃区中，将1张拥有“小恶魔型”/“魔龙型”/“邪龙型”特征的卡牌放回到手牌中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When one of your Digimon attacks, if you have 4 or fewer cards in your hand, it may digivolve into a [Dark Dragon] or [Evil Dragon] trait Digimon card in the trash with the digivolution cost reduced by 1.",
                "【自分のターン】[ターンに1回]自分のデジモンがアタックしたとき、自分の手札が4枚以下なら、そのデジモンをトラッシュの特徴に「魔竜型」/「邪竜型」を持つカードに支払う進化コスト-1で進化できる。",
                "【我方回合】［每回合1次］我方數碼寶貝攻擊時，若我方手牌在4張卡片以下，該數碼寶貝可以耗費進化消耗值-1進化成廢卡區中擁有「魔龍型」/「邪龍型」特徵的卡片。",
                "【我方的回合】[每回合1次]当我方的数码宝贝进行攻击时，若我方持有的手牌不多于4张，则可以将该数码宝贝以需支付的进化费用-1进化成废弃区中拥有“魔龙型”/“邪龙型”特征的卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_FOR_MEMORY_STAGES,
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_FOR_MEMORY_STAGES,
            },
        ),
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1, // [Once Per Turn]
                condition: Some(EffectCondition::AtTrigger(attack_trigger)),
                run: |ctx| on_attack_digivolve(ctx),
            },
        ),
        Effect::staged(
            When::EndOfTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_ALL_TURNS_STAGES,
            },
        ),
        Effect::staged(
            When::EndOfOpponentTurn,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &END_OF_ALL_TURNS_STAGES,
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.4 attacker that a [Dark Dragon] Lv.5 trash card can digivolve from.
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackermon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Dark Dragon] Lv.5 trash card that digivolves from a Lv.4 (cost 4).
    static DARKDRAGON: CardDef = CardDef {
        number: "T-DD",
        name: "DarkDragmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        }],
        traits: &[crate::TypeTrait::DARK_DRAGON],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::EVIL],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn dual_color() {
        assert_eq!(CARD.colors, &[Color::Purple, Color::Red]);
    }

    // [Start of Your Main Phase] (effect index 0): the same trash-1-for-memory body on the phase hook.
    #[test]
    fn start_of_main_trashes_hand_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing out of Breeding opens Main
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-069"], false));
        g.players[0].hand = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::AdvancePhase,
            &[Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))],
        );
        let c = e.committed();
        assert_eq!(
            c.players[0].trash,
            vec!["T-FILL".to_string()],
            "the hand card paid the cost"
        );
        assert!(c.players[0].hand.is_empty());
        assert_eq!(c.memory, 4, "gained 1 memory");
        assert_eq!(c.phase, Phase::Main);
    }

    // [End of All Turns] on the OPPONENT's turn (effect index 4): the same return body, fired when
    // the opponent hands the turn over.
    #[test]
    fn end_of_opponent_turn_returns_evil_trash_card() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn — it is theirs to end
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = -3; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-069"], false)); // Yuuki, unsuspended
        g.players[0].trash = vec!["T-FILL".into()]; // an [Evil] trait trash card
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Pass,
            &[
                Answer::Bool(true),
                Answer::Indices(vec![0]),
                // The handover opens YOUR turn, so effect[0]'s [Start of Your Main Phase] gate asks
                // next — decline it so this test only observes the end-of-opponent-turn box.
                Answer::Bool(false),
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0].trash.is_empty(),
            "the [Evil] trash card left the trash"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "…and is in hand"
        );
        assert_eq!(c.turn, 0, "the turn really did change hands");
        // The suspend cost WAS paid, but this window sits at the end of THEIR turn — your own
        // Unsuspend phase follows immediately and stands Yuuki back up, so the board can only show
        // the return. (The paid suspend is asserted by `end_of_turn_returns_evil_trash_card`, whose
        // window is on your own turn.)
    }

    // [Security] (effect index 5): the checked Tamer plays itself for free. Its own [On Play] finds
    // an empty hand, so it adds nothing.
    #[test]
    fn security_plays_free() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-VIEW axis: player 1 acts → negative
        g.next_iid = 30;
        g.players[1].battle.push(inst(9, &["T-FILL"], false));
        g.players[0].security = vec![SecCard::down("EX11-069".into())];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 9,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX11-069")),
            "Yuuki entered play for free from security"
        );
        assert!(c.players[0].security.is_empty(), "the check consumed it");
        assert_eq!(c.memory, -5, "free play — no memory moved");
    }

    // [On Play]: trash 1 hand card → gain 1 memory.
    #[test]
    fn on_play_trashes_hand_and_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-069".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 }); // play Yuuki
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "a hand card was trashed"
        );
        // memory: 10 - 4 (play Yuuki) + 1 (gain) = 7.
        assert_eq!(c.memory, 7, "gained 1 memory");
    }

    // [Your Turn][OPT]: an attacker with ≤4 hand digivolves into a [Dark Dragon] trash card (cost -1).
    #[test]
    fn attack_digivolves_from_trash_dark_dragon() {
        let reg = Registry::new(vec![&CARD, &ATTACKER, &DARKDRAGON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // enough for the -1 digivolve (line cost 4 → 3)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-069"], false)); // Yuuki
        g.players[0].battle.push(inst(2, &["T-ATK"], false)); // the attacker
        g.players[0].hand = vec!["T-FILL".into()]; // ≤4 hand
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[0].trash = vec!["T-DD".into()]; // the [Dark Dragon] digivolve target
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let atk = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("attacker survives");
        assert_eq!(
            atk.stack_top().map(String::as_str),
            Some("T-DD"),
            "digivolved into the [Dark Dragon] trash card"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"T-DD".to_string()),
            "the trash card left the trash"
        );
    }

    // §15-7-5 (裁決 99): the trash card to return is the BENEFIT, so an empty trash does not close
    // the gate — the suspend is still offered and still paid.
    #[test]
    fn the_gate_is_offered_with_nothing_to_return() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-069"], false)); // Yuuki (unsuspended)
        g.players[0].hand = vec![]; // ≤4 hand
        g.players[0].trash = vec![]; // nothing to return
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&RETURN_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&RETURN_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the suspend cost was offered as a labeled gate");
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Yuuki suspended — the cost really was paid"
        );
    }

    // [End of All Turns]: with ≤4 hand, suspend Yuuki → return an [Evil] trash card to hand.
    #[test]
    fn end_of_turn_returns_evil_trash_card() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX11-069"], false)); // Yuuki (unsuspended)
        g.players[0].hand = vec![]; // ≤4 hand
        g.players[0].trash = vec!["T-FILL".into()]; // an [Evil] trait trash card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass); // pass to end the turn → [End of All Turns] fires
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string()),
            "the [Evil] trash card returned to hand"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.suspended),
            "Yuuki suspended as the cost"
        );
    }
}
