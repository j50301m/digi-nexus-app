//! BT22-043 Terriermon（テリアモン） — Digimon / Green·Yellow / Lv.3 / DP 1000 / play 3 / Rookie / Vaccine /
//!   [Beast][CS].
//! Digivolve: Green·Yellow Lv.2: Cost 1 (two single-colour OR lines, §4-24). [Special Digivolution
//!   Condition] [Digivolve] Lv.2 w/[CS] trait: Cost 0.
//! [Effect]
//!   [Your Turn] [Once Per Turn] When effects place Digimon cards with the [CS] trait in this
//!     Digimon's digivolution cards, if you have 1 or fewer Tamers, you may play 1 Tamer card with
//!     the [CS] trait from your hand without paying the cost.
//! [Inherited]
//!   [Main] [Once Per Turn] By placing this [CS] trait Digimon's top stacked card as its bottom
//!     digivolution card, ＜Draw 1＞.
//! [Security] (none)
//! Q&A: Q4895 — after the inherited ＜CS-cycle＞ places the top card at the bottom, if THIS card becomes
//!   the new top, its own [Your Turn] reactor triggers (the moved [CS] Digimon is a [CS] Digimon card
//!   placed in the digivolution cards).
//!
//! - effect[0] the [Your Turn][OPT] `When::WhenUnderPlaced` self-reactor (G1,): the placed
//!   card (`Event::UnderPlaced.placed`) is a [CS] Digimon → if the controller has ≤1 Tamer, a gated
//!   "you may play 1 [CS] Tamer from hand free". `[Once Per Turn]` engine-keyed.
//! - effect[1] the inherited [Main][OPT] ＜CS-cycle＞ (G2/G3,): shared `cs_cycle_draw`, gated
//!   by `cs_cycle_cond_cs` (≥2 stacked cards + carrier is [CS]).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_043::PLAY_TAMER_GATE;
use crate::decision::prompt::catalog::bt22_043::PLAY_TAMER_PICK;

/// [Your Turn][OPT] `When::WhenUnderPlaced`: an effect placed a [CS] Digimon in THIS Digimon's
/// digivolution cards → if you have ≤1 Tamer, you may play 1 [CS] Tamer from hand for free.
fn cs_placed_play_tamer(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::UnderPlaced { placed, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !placed_digimon_has_trait(
        placed,
        ctx.registry,
        &[&crate::card_query::catalog::bt22_043::TRAIT_EXACT_1],
    ) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // "if you have 1 or fewer Tamers" (your battle-area Tamers).
    let tamers = ctx
        .game
        .battle(p)
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count();
    if tamers > 1 {
        return Ok(Outcome::Nothing);
    }
    // Candidate [CS] Tamers in hand.
    let cand: Vec<usize> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Tamer
                    && crate::card_query::catalog::bt22_043::TRAIT_EXACT_1.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect();
    if cand.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_TAMER_GATE, |ctx| {
        let opts: Vec<CardId> = cand
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        let Some(&pos) = ctx
            .for_play(
                p,
                CardZone::Hand,
                ctx.pick_from_cards_prompt(opts, 1, 1, &PLAY_TAMER_PICK),
            )?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some(&index) = cand.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
            payment: Payment::WithoutPaying,
            player: p,
            zone: Zone::Hand,
            index,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-043",
    name: "テリアモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["CS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEAST, crate::TypeTrait::CS],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Main] [Once Per Turn]",
                "【メイン】[ターンに1回]",
                "【主要】［每回合1次］",
                "【主要】[每回合1次]",
            )),
            text: PromptText::new(
                "[Main] [Once Per Turn] By placing this [CS] trait Digimon's top stacked card as its bottom digivolution card, ＜Draw 1＞.",
                "【メイン】[ターンに1回]特徴に「CS」を持つこのデジモンに重ねられているカードを上から1枚このデジモンの進化元の下に置くことで、≪1ドロー≫。",
                "【主要】［每回合1次］將1張疊放在擁有「CS」特徵的此數碼寶貝最上面的卡片放置在此數碼寶貝的進化元下面，並《1抽》。",
                "【主要】[每回合1次]可将重叠在拥有“CS”特征的此数码宝贝最上方的1张卡牌置于此数码宝贝进化源最下方，并《抽1张卡》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When effects place Digimon cards with the [CS] trait in this Digimon's digivolution cards, if you have 1 or fewer Tamers, you may play 1 Tamer card with the [CS] trait from your hand without paying the cost.",
                "【自分のターン】[ターンに1回]このデジモンの進化元に特徴に「CS」を持つデジモンカードが効果で置かれたとき、自分のテイマーが1体以下なら、自分の手札から、特徴に「CS」を持つテイマーカード1枚をコストを支払わずに登場できる。",
                "【我方回合】［每回合1次］擁有「CS」特徵的數碼寶貝卡因效果放置在此數碼寶貝的進化元時，若我方馴獸師在1隻以下，從我方手牌中，1張擁有「CS」特徵的馴獸師卡不需耗費消耗值即可登場。",
                "【我方的回合】[每回合1次]当拥有“CS”特征的数码宝贝卡牌因效果被置于此数码宝贝的进化源中时，若我方场上存在的驯兽师不多于1张，则可以从我方的手牌中，不支付费用登场1张拥有“CS”特征的驯兽师卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| cs_placed_play_tamer(ctx),
            },
        ),
        Effect::staged(
            When::Main,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtActivation(|argument_0| {
                    cs_cycle_cond_cs(
                        argument_0,
                        &crate::card_query::catalog::bt22_043::TRAIT_EXACT_1,
                    )
                })),
                stages: &CS_CYCLE_DRAW_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static CS_TAMER: CardDef = CardDef {
        number: "T-CST",
        name: "CSTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Green],
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    static CS_DIGI: CardDef = CardDef {
        number: "T-CSD",
        name: "CSDigi",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CS],
        ..CardDef::EMPTY
    };
    // A placer whose [Main] places trash card 0 under host iid 1 as a bottom digivolution card.
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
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
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceTrashCardsUnder {
                            order: PlacementOrder::Choose,
                            player: 0,
                            host: ctx.game.test_reference(1),
                            indices: vec![0],
                            below_top: false,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Green] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.level == Some(2) && r.cost == 1)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["CS"] && r.level == Some(2) && r.cost == 0)
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"CS")
        );
    }

    // G1 reactor: an effect places a [CS] Digimon under Terriermon → play a [CS] Tamer from hand free.
    #[test]
    fn cs_place_plays_cs_tamer() {
        let reg = Registry::new(vec![&CARD, &CS_TAMER, &CS_DIGI, &PLACER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT22-043"])); // Terriermon (the host / reactor)
        g.players[0].battle.push(inst(2, &["T-PLC"])); // the placer
        g.players[0].trash = vec!["T-CSD".into()]; // the [CS] Digimon to place under Terriermon
        g.players[0].hand = vec!["T-CST".into()]; // a [CS] Tamer in hand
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
            "the [CS] Tamer was played for free"
        );
    }

    // G2/G3 inherited [Main] ＜CS-cycle＞: activate it via the carrier → top→bottom + ＜Draw 1＞.
    #[test]
    fn inherited_cs_cycle_draws() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Carrier stack: [Terriermon (inherited), CSDigi (top, [CS])] — the [Main] is activatable.
        g.players[0].battle.push(inst(1, &["BT22-043", "T-CSD"]));
        g.players[0].deck = vec!["T-CSD".into(); 3];
        let hand_before = g.players[0].hand.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true)); // accept the CS-cycle gate
        }
        let c = e.committed();
        let stack = &c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host")
            .stack();
        assert_eq!(
            stack.first().map(String::as_str),
            Some("T-CSD"),
            "old top moved to the bottom"
        );
        assert_eq!(
            stack.last().map(String::as_str),
            Some("BT22-043"),
            "Terriermon is the new top"
        );
        assert_eq!(
            c.players[0].hand.len(),
            hand_before + 1,
            "＜Draw 1＞ from the CS-cycle"
        );
    }

    // Q4895: the inherited ＜CS-cycle＞ moves the [CS] top to the bottom; if Terriermon becomes the new
    // top, its OWN [Your Turn] reactor triggers (the moved [CS] Digimon is a [CS] card placed in the
    // digivolution cards) → plays a [CS] Tamer from hand for free.
    #[test]
    fn q4895_cycle_feeds_own_reactor() {
        let reg = Registry::new(vec![&CARD, &CS_DIGI, &CS_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 6;
        g.next_iid = 40;
        // Stack [Terriermon (inherited [Main]), CSDigi ([CS] top)] → cycle makes Terriermon the top.
        g.players[0].battle.push(inst(1, &["BT22-043", "T-CSD"]));
        g.players[0].hand = vec!["T-CST".into()]; // a [CS] Tamer for the reactor to play
        g.players[0].deck = vec!["T-CSD".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 1 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // accept the "play [CS] Tamer" gate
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
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-CST")),
            "the CS-cycle re-triggered Terriermon's [Your Turn] reactor → played the [CS] Tamer free"
        );
    }
}
