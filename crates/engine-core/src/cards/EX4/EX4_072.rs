//! EX4-072 Digital Translator（デジタルトランスレーター） — Option / White / play cost 3.
//! (Rule) Name: also treated as having [Plug-In] in its name.
//! [Effect]
//!   While you have a Tamer, you can ignore this card's color requirements.
//!   [Main] Choose 1 of your [Gallantmon], [Sakuyamon] or [MegaGargomon]. From your hand, ignoring
//!     digivolution requirements and without paying the cost, it may digivolve into a level 6 Digimon
//!     card with a different name that includes the chosen Digimon's name.
//! [Security] [Security] Return 1 Digimon card from your trash to your hand, and add this card to
//!   your hand.
//! Q&A: Q3515 — "a different name that includes the chosen Digimon's name" = a Lv.6 Digimon card
//!   whose name PARTIALLY contains the chosen Digimon's name (e.g. [WarGreymon] → [BlackWarGreymon],
//!   an ILLUSTRATIVE pre-errata example of the substring rule). Q3516/Q3517 — [Sakuyamon] ⇄ EX4-030
//!   [Kuzuhamon] (Kuzuhamon is alias-treated as [Sakuyamon], so the alias-aware substring links them
//!   BOTH ways). Q3518 — the (Rule) always treats this card as having [Plug-In] in its name.

use crate::card_query::catalog::ex4_072 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_072::RETURN_PICK;
use crate::decision::prompt::catalog::ex4_072::SRC_PICK;
use crate::decision::prompt::catalog::ex4_072::TGT_PICK;

/// A [Gallantmon]/[Sakuyamon]/[MegaGargomon] (name-exact, alias-aware — Kuzuhamon is [Sakuyamon]).
fn translator_source(d: &impl CardFacts) -> bool {
    d.matches_name(&query::NAME_EXACT_GALLANTMON)
        || d.matches_name(&query::NAME_EXACT_SAKUYAMON)
        || d.matches_name(&query::NAME_EXACT_3)
}

fn main_effect(ctx: &Ctx) -> RunResult {
    // "Choose 1 of your [Gallantmon]/[Sakuyamon]/[MegaGargomon]".
    let srcs: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| translator_source(&d)))
        .collect();
    if srcs.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let src = match srcs.as_slice() {
        [only] => only.clone(),
        _ => match ctx
            .pick_from_iids_prompt(srcs, 1, 1, &SRC_PICK)?
            .into_iter()
            .next()
        {
            Some(s) => s,
            None => return Ok(Outcome::Nothing),
        },
    };
    // "a level 6 Digimon card in your hand with a DIFFERENT name that INCLUDES the chosen Digimon's
    // name" (alias-aware substring on the candidate; "different name" = shares NO current name,
    // §2-3-1 alias-aware on both sides). Hand cards are loose — their print is their identity.
    let targets: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon
                    && d.printed_level().equal_to(6)
                    && !ctx.game.shares_name_with_card(ctx.registry, &src, d)
                    && ctx
                        .game
                        .candidate_name_contains_source_name(ctx.registry, &src, &d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let options: Vec<CardId> = targets
        .iter()
        .filter_map(|&index| ctx.game.own_hand().get(index).cloned())
        .collect();
    let Some(&hand_index) = ctx
        .pick_from_cards_prompt(options, 0, 1, &TGT_PICK)?
        .first()
        .and_then(|&choice| targets.get(choice))
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: src,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::ex4_072::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn security(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let mut ops: Vec<Op> = Vec::new();
    // "Return 1 Digimon card from your trash to your hand" (mandatory when one exists).
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| d.printed_card_type() == CardType::Digimon)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if !cands.is_empty() {
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        if let Some(&pos) = ctx
            .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
            .first()
            && let Some((idx, _)) = cands.get(pos)
        {
            ops.push(Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices: vec![*idx],
            });
        }
    }
    ops.push(Op::ReturnThisSecurityCard); // "add this card to your hand"
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-072",
    name: "デジタルトランスレーター",
    card_type: CardType::Option,
    colors: &[Color::White],
    play_cost: CardNumber::new(3),
    also_having: &["プラグイン"],
    color_waiver: Some(tamer_color_waiver),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Choose 1 of your [Gallantmon], [Sakuyamon] or [MegaGargomon]. From your hand, ignoring digivolution requirements and without paying the cost, it may digivolve into a level 6 Digimon card with a different name that includes the chosen Digimon's name.",
                "【メイン】自分の「デュークモン」/「サクヤモン」/「セントガルゴモン」1体を選ぶ。自分の手札から、選んだデジモンと同じ名称を含み、名称の異なるLv.6のデジモンカードに進化条件を無視してコストを支払わずに進化できる。",
                "【主要】選擇自己的一隻「紅蓮騎士獸」／「沙古牙獸」／「撒多格杜獸」。可以從自己的手牌中，選擇一張名稱包含所選數碼獸名稱、且名稱不同的Lv.6數碼獸卡，無視進化條件並無需支付進化費用進行進化。[規則]此卡片也可視為名稱包含「外掛程式」的卡片",
                "【主要】选择我方1只Lv.6的数码宝贝，可以无视进化条件不支付费用，将被选中的数码宝贝进化成我方手牌中包含其相同名称，且与其卡牌名称不同的Lv.6数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "security-box",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Return 1 Digimon card from your trash to your hand, and add this card to your hand.",
                "【セキュリティ】自分のトラッシュから、デジモンカード1枚を手札に戻し、このカードを手札に加える。",
                "【安全區】從我方廢卡區中，將1張數碼寶貝卡放回手牌，並將這張卡片加入手牌。",
                "【安防】从我方的废弃区中，将1张数码宝贝卡牌放回到手牌中，且此卡牌加入手牌。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_effect(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A Lv.6 [Gallantmon] source.
    static GALLANTMON: CardDef = CardDef {
        number: "T-GAL",
        name: "デュークモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // A Lv.6 [Gallantmon (X Antibody)] in hand (name includes "Gallantmon", different name).
    static GALLANTMON_X: CardDef = CardDef {
        number: "T-GALX",
        name: "デュークモンX抗体",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        also_having: &["デュークモン"],
        ..CardDef::EMPTY
    };
    // A Lv.6 [Kuzuhamon] (having-form [Sakuyamon], §2-3-4-4) — a valid TARGET for a [Sakuyamon]
    // source (Q3516: Yes) but NOT a choosable source for the exact [Sakuyamon] reference (Q3517: No).
    static KUZUHAMON: CardDef = CardDef {
        number: "T-KUZU",
        name: "クズハモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        also_having: &["サクヤモン"],
        ..CardDef::EMPTY
    };
    static SAKUYAMON: CardDef = CardDef {
        number: "T-SAKU",
        name: "サクヤモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        // A battle-area Digimon needs a printed DP, else §17-1-3-2-1 rule-trashes it as "DP-less".
        dp: CardNumber::new(1000),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main]: Gallantmon digivolves (free, no reqs) into Gallantmon (X Antibody). Waiver via a Tamer.
    #[test]
    fn gallantmon_digivolves_into_gallantmon_x() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &GALLANTMON_X, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-072".into(), "T-GALX".into()];
        g.players[0].battle.push(inst(1, "T-GAL")); // Gallantmon source
        g.players[0].battle.push(inst(2, "T-TAM")); // Tamer → colour waiver
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Indices(vec![0])],
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            src.stack(),
            vec!["T-GAL", "T-GALX"],
            "Gallantmon → Gallantmon (X Antibody) for free"
        );
    }

    // Q3517: a [Kuzuhamon] (alias [Sakuyamon]) source digivolves into [Sakuyamon] (alias match).
    #[test]
    fn kuzuhamon_not_choosable_as_sakuyamon_source() {
        let reg = Registry::new(vec![&CARD, &KUZUHAMON, &SAKUYAMON, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-072".into(), "T-SAKU".into()];
        g.players[0].battle.push(inst(1, "T-KUZU")); // Kuzuhamon (alias Sakuyamon) source
        g.players[0].battle.push(inst(2, "T-TAM"));
        g.players[0].deck = vec!["T-FILL".into(); 2];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        // Q3517: "No, you can't." — the having-form [Sakuyamon] grant never satisfies the exact
        // [Sakuyamon] choose-reference (§2-3-4-4), so Kuzuhamon is not a source and nothing stacks.
        assert_eq!(
            src.stack(),
            vec!["T-KUZU"],
            "Kuzuhamon is not choosable as a [Sakuyamon] source"
        );
    }

    // A non-[Gallantmon]/[Sakuyamon]/[MegaGargomon] Lv.6 source is NOT a valid source.
    #[test]
    fn non_qualifying_source_no_digivolve() {
        let reg = Registry::new(vec![&CARD, &SAKUYAMON, &GALLANTMON_X, &TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-072".into(), "T-GALX".into()];
        g.players[0].battle.push(inst(1, "T-SAKU")); // Sakuyamon IS a source, but the target doesn't match
        g.players[0].battle.push(inst(2, "T-TAM"));
        // GALLANTMON_X includes "Gallantmon", not "Sakuyamon" → no valid target for a Sakuyamon source.
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .stack(),
            vec!["T-SAKU"],
            "no digivolve (no target including the source's name)"
        );
    }

    // [Security]: return a Digimon from trash to hand, and add this card to hand.
    #[test]
    fn security_returns_trash_digimon_and_adds_self() {
        let reg = Registry::new(vec![&CARD, &GALLANTMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, "T-FILL")); // p0 attacker
        g.players[1].security = vec!["EX4-072".into()];
        g.players[1].trash = vec!["T-GAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].hand.iter().any(|x| x == "T-GAL"),
            "returned the trash Digimon to hand"
        );
        assert!(
            c.players[1].hand.iter().any(|x| x == "EX4-072"),
            "added this card to hand"
        );
    }

    #[test]
    fn native_digivolution_can_be_declined_after_required_source() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in 0..2 {
                game.players[seat].deck = vec!["ST1-03".into(); 12];
                game.players[seat].security = vec!["ST1-03".into(); 2];
            }
            game.players[player]
                .battle
                .push(Instance::new(1, vec!["ST7-09".into()]));
            game.players[player]
                .battle
                .push(Instance::new(2, vec!["ST1-12".into()]));

            game.players[player].hand = vec!["EX4-072".into(), "BT9-017".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::UseOption {
                    player,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(matches!(
                engine
                    .decision()
                    .map(|decision| decision.kind.selection_kind()),
                Some(DecisionKind::ChooseCards { min: 0, max: 1, .. })
            ));
            assert_eq!(
                engine.answer_choice(Answer::Indices(vec![])),
                StepResult::Idle
            );
            let state = engine.committed();
            assert_eq!(state.memory, if player == 0 { 7 } else { -7 });
            assert!(
                state.players[player]
                    .trash
                    .iter()
                    .any(|card| card == "EX4-072")
            );
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "BT9-017")
            );
            assert!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .is_some_and(|instance| instance
                        .stack_top()
                        .is_some_and(|card| card == "ST7-09"))
            );
        }
    }
}
