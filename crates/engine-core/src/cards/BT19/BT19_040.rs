//! BT19-040 Sakuyamon（サクヤモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 11 / Mega / Data / [Shaman].
//! Digivolve: Yellow Lv.5: Cost 3.
//! Special Digivolution Condition: [Digivolve] [Sakuyamon: Maid Mode]: Cost 1.
//! [Effect]
//!   [When Digivolving] ＜Draw 2＞. Then, you may use 1 single-color Option card with a use cost of 5 or
//!     less from your hand without paying the cost.
//!   [Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, play 1
//!     [Pipe Fox] Token. (Digimon/yellow/6000 DP/＜Blocker＞)
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q5469 — the "when you use an Option" trigger activates AFTER the used Option's [Main] resolves.
//!   Q5470 — only on an actual USE (a [Security]-effect / non-use activation doesn't count). Q5472/Q5473
//!   — the "use cost of 2 or more" reads the current use cost at declaration, so a card whose pay-cost is reduced to
//!   ≤1 (or used for free) still triggers when its printed use cost is ≥2.
//!
//! - digivolve: the Yellow Lv.5 cost-3 line PLUS the [Special Digivolution Condition] "[Sakuyamon: Maid
//!   Mode]: Cost 1" (`name_exact`, no level/colour gate).
//! - effect[0] `[When Digivolving]`: ＜Draw 2＞ (mandatory) then the optional "use 1 single-color
//!   use-cost ≤5 Option from your HAND, free" (labeled yes/no gate then pick; hand-only, NOT under-Tamer
//!   storage; "without paying the cost" waives only the cost — `option_usable_free` keeps §4-22 colour).
//!   The "Then" half runs as a continuation, on the hand the draw left (Q1494).
//! - effect[1] `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`, BT19-030 shape): when YOU use an
//!   Option with a PRINTED use cost ≥2, play 1 [Pipe Fox] Token (`Op::CreateToken`, registry key
//!   "BT19-PipeFox" — a yellow 6000-DP ＜Blocker＞ token, `cards/BT19/BT19_PipeFox.rs`).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt19_040::USE_PICK;

/// "single-color use cost 5 or lower Option card" — the free-use candidate filter.
fn single_color_option_le5(ctx: &Ctx, d: LiveCard<'_>) -> bool {
    d.is_option_card()
        && d.option_color_count() == 1
        && ctx
            .option_use_cost(ctx.controller, CardZone::Hand, &d)
            .matches(|cost| cost <= 5)
}

/// "you may use 1 [`single_color_option_le5`] Option from YOUR HAND without paying the cost" — the
/// hand-only free-use step (the printed wording is "from your hand"). Pushes into `ops`; empty
/// candidates / decline ⇒ a no-op. `option_usable_free` keeps the §4-22 colour gate (cost-only waiver).
fn use_one_single_color_option_from_hand(ctx: &Ctx, ops: &mut Vec<Op>) -> Result<(), NeedDecision> {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry
                .get(c)
                .is_some_and(|d| single_color_option_le5(ctx, d))
                && ctx.option_usable_free(p, c)
        })
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(());
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx.pick_from_cards_prompt(opts, 0, 1, &USE_PICK)?.first() else {
        return Ok(());
    };
    if let Some(&(hand_index, _)) = cands.get(pos) {
        ops.push(Op::UseOptionFree {
            player: p,
            source: OptionUseSource::Hand(hand_index),
            payment: Payment::WithoutPaying,
            used_to_security: false,
            waive_color: false,
        });
    }
    Ok(())
}

/// `[When Digivolving]`: ＜Draw 2＞, then you may use 1 single-color use-cost ≤5 Option from your hand free.
/// Two steps: "Then" resolves on the hand the draw left (Q1494), so a just-drawn Option is a candidate.
fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::Draw {
            player: ctx.controller,
            n: 2,
        }],
        move |ctx, _applied| {
            let mut ops = Vec::new();
            use_one_single_color_option_from_hand(ctx, &mut ops)?;
            Ok(ops_or_nothing(ops))
        },
    ))
}

/// `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): when YOU use an Option with a printed use
/// cost ≥2, play 1 [Pipe Fox] Token.
fn play_pipe_fox_on_option_used(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "when YOU use"
    }
    // Q5472/Q5473: the "use cost of 2 or more" reads the ORIGINAL/printed use cost, not the paid amount.
    if !facts.use_cost().at_least(2) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::CreateToken {
        player: ctx.controller,
        token: "BT19-PipeFox".to_string(),
        count: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT19-040",
    name: "サクヤモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(11),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Sakuyamon: Maid Mode]: Cost 1 (name-exact).
        DigivolveReq {
            name_exact: Some("サクヤモン：巫女モード"),
            cost: 1,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] ＜Draw 2＞. Then, you may use 1 single-color Option card with a use cost of 5 or less from your hand without paying the cost.",
                "【進化時】≪2ドロー≫。その後、自分の手札から、1色の使用コスト5以下のオプションカード1枚をコストを支払わずに使用できる。",
                "【進化時】《2抽》。之後，從我方手牌中，1張單一顏色消耗值5以下的行動卡不需耗費消耗值即可使用。",
                "【进化时】《抽2张卡》。此后，可以从我方的手牌中，不支付费用使用1张费用不高于5的1色选项卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, play 1 [Pipe Fox] Token. (Digimon/yellow/6000 DP/＜Blocker＞)",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、「管狐」（デジモン・黄・DP6000・≪ブロッカー≫）トークン1体を登場させる。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，使1隻「管狐」（數碼寶貝・黃・DP6000・《格擋》）的指示物登場。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，登场1只“管狐”（数码宝贝·黄色·DP6000·《阻挡者》）的替代卡。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| play_pipe_fox_on_option_used(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The [Pipe Fox] token def (registry key "BT19-PipeFox") — see cards/BT19/BT19_PipeFox.rs.
    use crate::cards::card_bt19_pipefox::CARD as PIPE_FOX;

    static YELLOW5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // A single-color yellow Option, use cost 4, whose [Main] draws 1 — the [When Digivolving] free use.
    static YOPT4: CardDef = CardDef {
        number: "T-YOPT4",
        name: "Yelloption",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A cost-2 single-color yellow Option ([Main] draws 1) — drives the [Your Turn] Pipe Fox trigger.
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Bigopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    // A cost-1 Option — below the ≥2 threshold; must NOT make a token.
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Smallopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        })],
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: ＜Draw 2＞ then use a single-color cost-4 Option free (its [Main] draws 1).
    #[test]
    fn when_digivolving_draws_two_then_uses_option_free() {
        let reg = Registry::new(vec![&CARD, &YELLOW5, &YOPT4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"])); // a Yellow Lv.5 source (also meets §4-22 colour)
        g.players[0].hand = vec!["BT19-040".into(), "T-YOPT4".into()];
        // deck: §8-1-3 draw (1) + ＜Draw 2＞ + the Option's ＜Draw 1＞ = 4 cards available.
        g.players[0].deck = vec!["T-Y5".into(), "T-Y5".into(), "T-Y5".into(), "T-Y5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT4"),
            "the Option was used (now in trash)"
        );
        assert!(
            c.players[0].deck.is_empty(),
            "§8-1-3 + ＜Draw 2＞ + the Option's ＜Draw 1＞ emptied the deck"
        );
    }

    // Q1494: "Then" resolves after ＜Draw 2＞, so an Option that was still in the DECK when the box
    // started is a candidate once the draw put it in hand.
    #[test]
    fn a_just_drawn_option_is_a_candidate_for_the_then_half() {
        let reg = Registry::new(vec![&CARD, &YELLOW5, &YOPT4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"])); // Yellow Lv.5 source (also the §4-22 colour)
        g.players[0].hand = vec!["BT19-040".into()]; // nothing usable in hand yet
        // §8-1-3 draw, then ＜Draw 2＞ brings the Option in; the Option's own ＜Draw 1＞ takes the last.
        g.players[0].deck = vec![
            "T-Y5".into(),
            "T-YOPT4".into(),
            "T-Y5".into(),
            "T-Y5".into(),
        ];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    let pos = options.iter().position(|c| c == "T-YOPT4").unwrap_or(0);
                    e.answer_choice(Answer::Indices(vec![pos]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-YOPT4"),
            "the just-drawn Option was offered and used"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-YOPT4"),
            "it left the hand"
        );
    }

    // [Your Turn][OPT]: using a cost-2 Option plays a [Pipe Fox] Token (yellow 6000 ＜Blocker＞).
    #[test]
    fn option_used_cost2_plays_pipe_fox_token() {
        let reg = Registry::new(vec![&CARD, &YELLOW5, &OPT2, &PIPE_FOX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Sakuyamon on the field (TOP-box [Your Turn] effect is live).
        g.players[0].battle.push(inst(1, &["BT19-040"]));
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[0].deck = vec!["T-Y5".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-PipeFox")),
            "a [Pipe Fox] Token entered the battle area"
        );
    }

    // [Your Turn][OPT]: a cost-1 Option (below ≥2) makes NO token.
    #[test]
    fn option_used_below_cost2_no_token() {
        let reg = Registry::new(vec![&CARD, &YELLOW5, &OPT1, &PIPE_FOX]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT19-040"]));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[0].deck = vec!["T-Y5".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("BT19-PipeFox")),
            "no token for a cost-1 Option"
        );
    }
}
