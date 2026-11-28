//! EX8-031 Renamon (X Antibody)（レナモンX抗体） — Digimon / Yellow / Lv.3 / DP 2000 / play 4 / Rookie / Data /
//!   [Beastkin]/[X Antibody].
//! Digivolve: Yellow Lv.2: Cost 0.
//!   PLUS [Special Digivolution Condition] [Digivolve] [Renamon]: Cost 0.
//! [Effect]
//!   [On Play] [When Digivolving] Return 1 Option card with [Plug-In] in its name from your trash to
//!     the hand.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, 1 of your
//!     opponent's Digimon gets -2000 DP for the turn.
//! [Security] (none)
//! Q&A (Q5511–Q5515): the "when you use an Option" trigger fires AFTER the used Option's [Main]
//!   (Q5511) and ONLY on a genuine USE — a [Security] resolution / §4-22 "activation without using"
//!   never emits it (Q5512). Q5514/Q5515: the ≥2 check reads the ORIGINAL/printed use cost — a
//!   cost-REDUCTION (or a free use) of an originally-≥2 Option still triggers.
//!
//! - digivolve: printed Yellow Lv.2 cost-0 line + the named special "[Renamon]: Cost 0" — a bare
//!   bracket = EXACT name (`name_exact: Some("レナモン")`, alias-aware, matched via `name_is`). It
//!   references the PLAIN [Renamon]: "(X Antibody)" is part of this card's own printed name (JA
//!   「レナモンX抗体」, one unbracketed name) and §2-3-1-4 covers `ACE` only, so this card is NOT also
//!   named [Renamon] and carries no `also_named`.
//! - effect[0] `[On Play][When Digivolving]`: MANDATORY return of 1 Option-with-[Plug-In]-in-name card
//!   from the trash to the hand (`Op::MoveToHand{ zone: Trash }`; fizzles if no candidate). Not a "you
//!   may" — so no gate, just a labeled pick when ≥2 candidates (single candidate still asks so the
//!   player sees which is returned).
//! - inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): when YOU use an Option with a
//!   printed use cost ≥2, 1 opponent Digimon gets -2000 DP this turn (`Op::ModifyDp`). Scoped by the
//!   `Event::OptionUsed { player, card }`: own side + the used card's current use cost ≥2 (Q5514).
//!   BT17-038 / BT10-032 idiom.

use crate::card_query::catalog::ex8_031 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_031::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex8_031::RETURN_TRASH;

/// "1 Option card with [Plug-In] in its name": an Option whose NAME contains "Plug-In" (§2-3-1-3).
fn plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && d.matches_option_name(&query::PRINTED_1)
}

/// `[On Play][When Digivolving]`: return 1 [Plug-In]-name Option from trash to hand (mandatory).
fn return_plug_in(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(plug_in_option))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some((idx, _)) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_TRASH)?
        .first()
        .and_then(|&j| cands.get(j).cloned())
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![idx],
    }]))
}

/// Inherited `[Your Turn][Once Per Turn]` (`When::WhenOptionUsed`): a cost-≥2 Option use by YOU
/// gives 1 opponent Digimon -2000 DP for the turn.
fn inherited_option_used_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "when YOU use" — own side only
    }
    // Q5514/Q5515: read the used card's ORIGINAL/printed use cost (a reduction/free use of an
    // originally-≥2 Option still triggers).
    if !facts.use_cost().at_least(2) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::ModifyDp {
                iid,
                delta: -2000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "EX8-031",
    name: "レナモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Renamon]: Cost 0 (bare-bracket exact name).
        DigivolveReq {
            cost: 0,
            name_exact: Some("レナモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::BEASTKIN, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn] [Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn] [Once Per Turn] When you use Option cards with a use cost of 2 or more, 1 of your opponent's Digimon gets -2000 DP for the turn.",
                "【自分のターン】[ターンに1回]自分が使用コスト2以上のオプションカードを使用したとき、ターン終了まで、相手のデジモン1体をDP-2000。",
                "【我方回合】［每回合1次］我方使用消耗值2以上的行動卡時，在回合結束前，對方1隻數碼寶貝的DP值-2000。",
                "【我方的回合】[每回合1次]当我方使用费用为2或更高的选项卡牌时，直到回合结束为止，对方的1只数码宝贝DP-2000。",
            ),
        },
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
                "[On Play] [When Digivolving] Return 1 Option card with [Plug-In] in its name from your trash to the hand.",
                "【登場時】【進化時】自分のトラッシュから、名称に「プラグイン」を含むオプションカード1枚を手札に戻す。",
                "【登場時】【進化時】從我方廢卡區中，將1張名稱包含「外掛程式」的行動卡放回手牌。",
                "【登场时】【进化时】从我方的废弃区中，将1张名称中包含“插件”的选项卡牌放回到手牌中。",
            ),
        },
    ],
    effects: &[
        // `[On Play][When Digivolving]` — two effect entries (no combined `When` variant; the EX7-009
        // idiom), both non-OPT so a single play/digivolve event fires exactly one of them.
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_plug_in(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| return_plug_in(ctx),
            },
        ),
        Effect::new(
            When::WhenOptionUsed,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_option_used_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PLUG: CardDef = CardDef {
        number: "T-PLUG",
        name: "プラグイン S",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static JUNK: CardDef = CardDef {
        number: "T-JUNK",
        name: "Junkopt",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    // A yellow Option (use cost 2 ≥ 2), [Main] draws 1 — the cost≥2 trigger source for the
    // inherited [Your Turn] debuff box.
    static OPT2: CardDef = CardDef {
        number: "T-OPT2",
        name: "Costtwo",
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
    static OPT1: CardDef = CardDef {
        number: "T-OPT1",
        name: "Costone",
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
    // A Lv.3 top so Renamon's INHERITED box is live (under-card).
    static TOP: CardDef = CardDef {
        number: "T-TOP",
        name: "キュウビモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: return the [Plug-In] Option from trash to hand (mandatory), leaving the junk Option.
    #[test]
    fn on_play_returns_plug_in() {
        let reg = Registry::new(vec![&CARD, &PLUG, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX8-031".into()];
        g.players[0].trash = vec!["T-JUNK".into(), "T-PLUG".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLUG"),
            "the [Plug-In] Option returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-JUNK"),
            "the junk Option stayed in trash"
        );
    }

    // Box coverage: effect[1] `[When Digivolving]` — the same return body on the other
    // trigger. The base is a plain Yellow Lv.2 (NOT named [Renamon]) so only the printed line
    // matches and no line choice is raised.
    #[test]
    fn when_digivolving_returns_plug_in() {
        static Y2: CardDef = CardDef {
            number: "T-Y2",
            name: "Yellowtwomon",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(2),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &PLUG, &JUNK, &Y2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-Y2"]));
        g.players[0].hand = vec!["EX8-031".into()];
        g.players[0].deck = vec!["T-Y2".into(); 2]; // §8-1-3 digivolve draw
        g.players[0].trash = vec!["T-JUNK".into(), "T-PLUG".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Indices(vec![0])], // the only [Plug-In] candidate
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-PLUG"),
            "the [Plug-In] Option returned to hand"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-JUNK"),
            "the junk Option stayed in trash"
        );
    }

    // [On Play] with no [Plug-In] Option in trash → fizzles (no return).
    #[test]
    fn on_play_fizzles_without_candidate() {
        let reg = Registry::new(vec![&CARD, &JUNK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX8-031".into()];
        g.players[0].trash = vec!["T-JUNK".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(e.committed().players[0].hand.is_empty(), "nothing returned");
    }

    // Inherited [Your Turn][OPT]: using a cost-2 Option gives 1 opponent Digimon -2000 DP this turn.
    #[test]
    fn inherited_cost2_option_debuffs_opponent() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &OPT2]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-031", "T-TOP"])); // Renamon under a Lv.4 top
        g.players[0].hand = vec!["T-OPT2".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            e.committed().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-2000))),
            "-2000 DP applied to the opponent's Digimon"
        );
    }

    // The inherited box does NOT fire for a cost-1 Option (below ≥2).
    #[test]
    fn inherited_no_debuff_below_cost2() {
        let reg = Registry::new(vec![&CARD, &TOP, &FOE, &OPT1]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX8-031", "T-TOP"]));
        g.players[0].hand = vec!["T-OPT1".into()];
        g.players[1].battle.push(inst(10, &["T-FOE"]));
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
        assert!(
            !e.committed().players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(-2000))),
            "no debuff for a cost-1 Option"
        );
    }
}
