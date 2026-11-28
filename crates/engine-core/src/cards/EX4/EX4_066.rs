//! EX4-066 Adze Beast Blade and Shining Dragon Bullet（釿の獣刃と赫き竜弾） — Option / Blue·Red / play cost 3.
//! [Effect]
//!   [Main] Activate 1 of the effects below.
//!   ・If you have [CresGarurumon] in play, 1 of your [Agumon] or [Greymon] may digivolve into
//!     [BlitzGreymon] in your hand, ignoring digivolution requirements and without paying the cost.
//!   ・If you have [BlitzGreymon] in play, 1 of your [Gabumon] or [Garurumon] may digivolve into
//!     [CresGarurumon] in your hand, ignoring digivolution requirements and without paying the cost.
//! [Security] [Security] You may play 1 [Gabumon] or [Agumon] from your hand or trash without paying
//!   the cost. Then, add this card to your hand.
//! (no official Q&A)

use crate::card_query::catalog::ex4_066 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_066::MODE_PROMPT;
// Mode labels matching the card's two bullet lines (EN/JA/zh-Hant/zh-Hans).
use crate::decision::prompt::catalog::ex4_066::MODE_LINE_A;
use crate::decision::prompt::catalog::ex4_066::MODE_LINE_B;
use crate::decision::prompt::catalog::ex4_066::SEC_GATE;
use crate::decision::prompt::catalog::ex4_066::SRC_PICK;
use crate::decision::prompt::catalog::ex4_066::TGT_PICK;

fn is_cres(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::NAME_EXACT_1)
}
fn is_blitz(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::NAME_EXACT_2)
}
fn agumon_or_greymon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_1) || d.matches_name(&query::NAME_EXACT_GREYMON)
}
fn gabumon_or_garurumon(d: &FieldCard<'_>) -> bool {
    d.matches_name(&query::PRINTED_2) || d.matches_name(&query::NAME_EXACT_GARURUMON)
}
fn gabumon_or_agumon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && (query::PRINTED_2.matches(&d) || query::PRINTED_1.matches(&d))
}

/// Sources on the controller's field whose top card passes `src_pred`.
fn sources(ctx: &Ctx, src_pred: fn(&FieldCard<'_>) -> bool) -> Vec<Iid> {
    ctx.all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|i| top_card_def(ctx.game, ctx.registry, i).is_some_and(|d| src_pred(&d)))
        .collect()
}

/// In-hand Digimon cards named `into_name`.
fn hand_targets(ctx: &Ctx, into_name: &crate::NameRef) -> Vec<usize> {
    ctx.game
        .own_hand()
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            ctx.registry.get(c).is_some_and(|d| {
                d.printed_card_type() == CardType::Digimon && into_name.matches(&d)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// Resolve one digivolution line: pick a source + the in-hand result → free ignore-reqs digivolve.
fn resolve_line(
    ctx: &Ctx,
    src_pred: fn(&FieldCard<'_>) -> bool,
    into_name: &crate::NameRef,
) -> RunResult {
    let srcs = sources(ctx, src_pred);
    let tgts = hand_targets(ctx, into_name);
    if srcs.is_empty() || tgts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(source) = ctx
        .pick_from_iids_prompt(srcs, 0, 1, &SRC_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    let hand_index = if tgts.len() == 1 {
        tgts[0]
    } else {
        let opts: Vec<CardId> = tgts
            .iter()
            .filter_map(|&i| ctx.game.own_hand().get(i).cloned())
            .collect();
        match ctx.pick_from_cards_prompt(opts, 1, 1, &TGT_PICK)?.first() {
            Some(&pos) => match tgts.get(pos) {
                Some(&hi) => hi,
                None => return Ok(Outcome::Nothing),
            },
            None => return Ok(Outcome::Nothing),
        }
    };
    Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromHand {
        controller: ctx.controller,
        target: source,
        hand_index,
        payment: Payment::WithoutPaying,
        requirements: crate::effect_evolution::catalog::ex4_066::IGNORE_ALL.mode(),
        lines: LineScope::PrintedRequirements,
        line_cost_cap: None,
    }]))
}

fn main_effect(ctx: &Ctx) -> RunResult {
    let a = controls_field_card(ctx.game, ctx.registry, ctx.controller, is_cres);
    let b = controls_field_card(ctx.game, ctx.registry, ctx.controller, is_blitz);
    match (a, b) {
        (false, false) => Ok(Outcome::Nothing),
        (true, false) => resolve_line(
            ctx,
            agumon_or_greymon,
            &crate::card_query::catalog::ex4_066::NAME_EXACT_2,
        ),
        (false, true) => resolve_line(
            ctx,
            gabumon_or_garurumon,
            &crate::card_query::catalog::ex4_066::NAME_EXACT_1,
        ),
        (true, true) => {
            if ctx.pick_mode_prompt(&[&MODE_LINE_A, &MODE_LINE_B], &MODE_PROMPT)? == 0 {
                resolve_line(
                    ctx,
                    agumon_or_greymon,
                    &crate::card_query::catalog::ex4_066::NAME_EXACT_2,
                )
            } else {
                resolve_line(
                    ctx,
                    gabumon_or_garurumon,
                    &crate::card_query::catalog::ex4_066::NAME_EXACT_1,
                )
            }
        }
    }
}

fn security(ctx: &ActivationCtx) -> RunResult {
    let play = play_one_card_from_zones_gated(
        ctx,
        &[Zone::Hand, Zone::Trash],
        gabumon_or_agumon,
        &SEC_GATE,
    )?;
    let mut ops = match play {
        Outcome::Sequence(o) => o,
        _ => Vec::new(),
    };
    ops.push(Op::ReturnThisSecurityCard); // "Then, add this card to your hand."
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-066",
    name: "釿の獣刃と赫き竜弾",
    card_type: CardType::Option,
    colors: &[Color::Blue, Color::Red],
    play_cost: CardNumber::new(3),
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
                "[Main] Activate 1 of the effects below. ・If you have [CresGarurumon] in play, 1 of your [Agumon] or [Greymon] may digivolve into [BlitzGreymon] in your hand, ignoring digivolution requirements and without paying the cost. ・If you have [BlitzGreymon] in play, 1 of your [Gabumon] or [Garurumon] may digivolve into [CresGarurumon] in your hand, ignoring digivolution requirements and without paying the cost.",
                "【メイン】以下の効果から1つを発揮する。・自分の「クーレスガルルモン」がいるなら、自分の「アグモン」か「グレイモン」1体を手札の「ブリッツグレイモン」に進化条件を無視してコストを支払わずに進化できる。・自分の「ブリッツグレイモン」がいるなら、自分の「ガブモン」か「ガルルモン」1体を手札の「クーレスガルルモン」に進化条件を無視してコストを支払わずに進化できる。",
                "【主要】發揮以下其中1種効果。・若場上存在我方的「偃月加魯魯獸」，我方1隻「亞古獸」或「暴龍獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「電光暴龍獸」。・若場上存在我方的「電光暴龍獸」，我方1隻「加布獸」或「加魯魯獸」可無視進化條件，不需耗費消耗值即可進化成手牌中的「偃月加魯魯獸」。",
                "【主要】选择以下的1个效果发动。\n・若我方的场上存在“偃月加鲁鲁兽”，则可以将我方的1只“亚古兽”或“暴龙兽”无视进化条件不支付费用进化成手牌中的“电光暴龙兽”。\n・若我方的场上存在“电光暴龙兽”，则可以将我方的1只“加布兽”或“加鲁鲁兽”无视进化条件不支付费用进化成手牌中“偃月加鲁鲁兽”。",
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
                "[Security] You may play 1 [Gabumon] or [Agumon] from your hand or trash without paying the cost. Then, add this card to your hand.",
                "【セキュリティ】自分の手札かトラッシュから、「ガブモン」か「アグモン」1枚をコストを支払わずに登場できる。その後、このカードを手札に加える。",
                "【安全區】從我方的手牌或廢卡區中，1張「加布獸」或「亞古獸」不需耗費消耗值即可登場。之後，將這張卡片加入手牌。",
                "【安防】可以从我方的手牌或废弃区中，不支付费用登场1张“加布兽”或“亚古兽”。此后，此卡牌加入手牌。",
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

    static AGUMON: CardDef = CardDef {
        number: "T-AGU",
        name: "アグモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static CRES: CardDef = CardDef {
        number: "T-CRES",
        name: "クーレスガルルモン",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLITZ: CardDef = CardDef {
        number: "T-BLITZ",
        name: "ブリッツグレイモン",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    // [Main] line A: with [CresGarurumon] in play, Agumon digivolves into [BlitzGreymon] (free, no reqs).
    #[test]
    fn line_a_agumon_digivolves_into_blitz() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &CRES, &BLITZ, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].hand = vec!["EX4-066".into(), "T-BLITZ".into()];
        g.players[0].battle.push(inst(1, "T-AGU")); // the source (red — also colour req)
        g.players[0].battle.push(inst(2, "T-CRES")); // [CresGarurumon] in play → line A available
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![1])); // pick Agumon as the source (single target auto)
        }
        let c = e.committed();
        let src = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("on field");
        assert_eq!(
            src.stack(),
            vec!["T-AGU", "T-BLITZ"],
            "Agumon digivolved into BlitzGreymon for free"
        );
    }

    // [Security]: play a [Gabumon]/[Agumon] for free, then add this card to hand.
    #[test]
    fn security_plays_agumon_and_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &AGUMON, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, "T-AGU")); // p0 attacker
        g.players[1].security = vec!["EX4-066".into()];
        g.players[1].trash = vec!["T-AGU".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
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
            c.players[1].hand.iter().any(|x| x == "EX4-066"),
            "the Option was added to hand"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-AGU".to_string()]),
            "a [Agumon] was played from trash for free"
        );
    }

    #[test]
    fn native_single_line_can_be_declined_after_option_payment() {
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
                .push(Instance::new(1, vec!["ST1-03".into()]));
            game.players[player]
                .battle
                .push(Instance::new(2, vec!["EX4-049".into()]));

            game.players[player].hand = vec!["EX4-066".into(), "EX4-051".into()];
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
                Some(DecisionKind::ChooseDigimon { min: 0, max: 1, .. })
            ));
            assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            let state = engine.committed();
            assert_eq!(state.memory, if player == 0 { 7 } else { -7 });
            assert!(
                state.players[player]
                    .trash
                    .iter()
                    .any(|card| card == "EX4-066")
            );
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "EX4-051")
            );
            assert!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .is_some_and(|instance| instance
                        .stack_top()
                        .is_some_and(|card| card == "ST1-03"))
            );
        }
    }

    #[test]
    fn met_board_condition_does_not_require_a_mode_target() {
        let registry = crate::card_registry();
        for player in 0..2 {
            let mut game = Game::new();
            game.turn = player;
            game.phase = Phase::Main;
            game.turn_count = 4;
            game.memory = if player == 0 { 10 } else { -10 };
            game.next_iid = 100;
            for seat in &mut game.players {
                seat.deck = vec!["ST1-03".into(); 12];
                seat.security = vec![SecCard::down("ST1-03".into()); 2];
            }
            game.players[player].battle = vec![
                Instance::new(1, vec!["ST1-03".into()]),
                Instance::new(2, vec!["EX4-049".into()]),
                Instance::new(3, vec!["EX4-051".into()]),
            ];
            game.players[player].hand = vec!["EX4-066".into(), "EX4-051".into()];
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                engine.act(Action::UseOption {
                    player,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(
                matches!(engine.decision().map(|decision| decision.kind.selection_kind()),
            Some(DecisionKind::ChooseMode { labels, .. }) if labels.len() == 2)
            );
            assert_eq!(engine.answer_choice(Answer::Number(1)), StepResult::Idle);
            let state = engine.committed();
            assert!(
                state.players[player]
                    .trash
                    .iter()
                    .any(|card| card == "EX4-066")
            );
            assert!(
                state.players[player]
                    .hand
                    .iter()
                    .any(|card| card == "EX4-051")
            );
            assert_eq!(
                state.players[player]
                    .battle
                    .iter()
                    .find(|instance| instance.iid == 1)
                    .unwrap()
                    .stack_top()
                    .map(String::as_str),
                Some("ST1-03")
            );
            assert_eq!(crate::memory_from(state, player), 7);
        }
    }
}
