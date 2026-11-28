//! EX2-024 Sakuyamon（サクヤモン） — Yellow Digimon, Lv.6, DP 11000, play cost 12, Mega, [Shaman], Data.
//! Digivolve: Yellow Lv.5: Cost 3.
//! Effect:
//!   [When Digivolving] Unsuspend 1 of your Digimon, and for each Tamer you have in play, return 1
//!             Option card with [Plug-In] in its name from your trash to your hand.
//!   [Your Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon
//!             gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//! (ja) 【進化時】自分のデジモン1体をアクティブにし、自分のテイマー1体ごとに、自分のトラッシュから、
//!      名称に「プラグイン」を含むオプションカード1枚を手札に戻す。【自分のターン】自分が使用コスト2以上の
//!      オプションカードを使用したとき、このターンの間、相手のデジモン1体をDP-3000。
//!
//! - box0 `[When Digivolving]`: two clauses in one box. (i) "Unsuspend 1 of your Digimon" — a
//!   mandatory pick (`Op::Unsuspend`; skipped only if you have no Digimon, though the just-digivolved
//!   Sakuyamon always qualifies). (ii) "for each Tamer you have in play, return 1 [Plug-In] Option
//!   from trash to hand" — count the controller's field Tamers (top-card is a Tamer) and return up
//!   to that many DISTINCT matching Options from the trash (`Op::MoveToHand { Trash }`); capped by
//!   how many actually sit in the trash.
//! - box1 `[Your Turn]` (PRINTED, NOT inherited, NO [Once Per Turn]) = `When::WhenOptionUsed` (N4
//!   broadcast) + `ActiveAt::Top`: gated `[Your Turn]` + "you use" + the used Option's ORIGINAL use
//!   cost ≥ 2 (Q3318/Q3319: printed cost) → a MANDATORY pick of 1 opponent Digimon →
//!   `Op::ModifyDp { -3000, ThisTurn }`. A `[Security]` resolution / ＜Delay＞ activation is not a
//!   "use" (Q3318).

use crate::card_query::catalog::ex2_024 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex2_024::DEBUFF_PICK;
use crate::decision::prompt::catalog::ex2_024::RETURN_PICK;
use crate::decision::prompt::catalog::ex2_024::UNSUSPEND_PICK;

fn plug_in_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && d.matches_option_name(&query::PRINTED_1)
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    // (i) Unsuspend 1 of your Digimon (mandatory when any exists).
    let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &UNSUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: target }],
        move |ctx, _| {
            // (ii) Read Tamers and the Plug-In trash pool after the unsuspend resolves.
            let tamer_count = ctx
                .game
                .battle(p)
                .filter(|i| {
                    top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer())
                })
                .count();
            let cands: Vec<(usize, CardId)> = ctx
                .game
                .trash(p)
                .iter()
                .enumerate()
                .filter(|(_, c)| ctx.registry.get(c).is_some_and(plug_in_option))
                .map(|(i, c)| (i, c.clone()))
                .collect();
            let cap = tamer_count.min(cands.len()).min(u8::MAX as usize) as u8;
            if cap == 0 {
                return Ok(Outcome::Nothing);
            }
            let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
            // "return 1 … for each Tamer" — a fixed count (min of Tamers and available matches).
            let picks = ctx.pick_from_cards_prompt(opts, cap, cap, &RETURN_PICK)?;
            let indices: Vec<usize> = picks
                .iter()
                .filter_map(|&pos| cands.get(pos).map(|(i, _)| *i))
                .collect();
            if indices.is_empty() {
                return Ok(Outcome::Nothing);
            }
            Ok(Outcome::Sequence(vec![Op::MoveToHand {
                player: p,
                zone: CardZone::Trash,
                indices,
            }]))
        },
    ))
}

fn on_option_used_debuff(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Event::OptionUsed { player, facts, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller {
        return Ok(Outcome::Nothing); // "you use"
    }
    if facts.use_cost().absent_or(|c| c < 2) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX2-024",
    name: "サクヤモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::SHAMAN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When you use an Option card with a cost of 2 or more, 1 of your opponent's Digimon gets -3000 DP for the turn.",
                "【自分のターン】自分が使用コスト2以上のオプションカードを使用したとき、このターンの間、相手のデジモン1体をDP-3000。",
                "【我方回合】我方使用消耗值2以上的行動卡時，在這個回合，對方1隻數碼寶貝的DP值-3000。",
                "【我方的回合】当我方使用费用为2或更高的选项卡牌时，本回合中，对方1只数码宝贝的DP-3000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Unsuspend 1 of your Digimon, and for each Tamer you have in play, return 1 Option card with [Plug-In] in its name from your trash to your hand.",
                "【進化時】自分のデジモン1体をアクティブにし、自分のテイマー1体ごとに、自分のトラッシュから、名称に「プラグイン」を含むオプションカード1枚を手札に戻す。",
                "【進化時】將我方1隻數碼寶貝置為活動狀態，每有1隻我方的馴獸師，從我方廢卡區中，將1張名稱包含「外掛程式」的行動卡放回手牌。",
                "【进化时】将我方的1只数码宝贝转换为活跃状态，且我方的场上每存在1张驯兽师，从我方废弃区中将1张名称中包含“插件”的选项卡牌放回到手牌中。",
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
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_option_used_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TAOMON: CardDef = CardDef {
        number: "T-TAO",
        name: "タオモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static RIKA: CardDef = CardDef {
        number: "T-RIKA",
        name: "牧野留姫",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static PLUGIN: CardDef = CardDef {
        number: "T-PLUG",
        name: "アメジストプラグインα",
        card_type: CardType::Option,
        colors: &[Color::Yellow],
        play_cost: CardNumber::new(2),
        effects: &[Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |_| Ok(crate::OutcomeData::Nothing),
        })],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g
    }

    // [When Digivolving]: unsuspend a suspended Digimon, and (1 Tamer in play) return 1 [Plug-In]
    // Option from the trash.
    #[test]
    fn when_digivolving_unsuspends_and_returns_per_tamer() {
        let reg = Registry::new(vec![&CARD, &TAOMON, &RIKA, &PLUGIN, &FILLER]);
        let mut g = base();
        // Taomon (the digivolve target) plus a suspended ally, plus 1 Tamer in play.
        g.players[0].battle.push(on_field(1, &["T-TAO"])); // digivolves into Sakuyamon
        let mut ally = on_field(2, &["T-FILL"]);
        ally.suspended = true;
        g.players[0].battle.push(ally);
        g.players[0].battle.push(on_field(3, &["T-RIKA"])); // 1 Tamer in play
        g.players[0].hand = vec!["EX2-024".into()];
        g.players[0].trash = vec!["T-PLUG".into(), "T-FILL".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let d = e.decision().expect("d");
            let label = d.prompt.label.clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if label.as_ref() == Some(&UNSUSPEND_PICK) => {
                    e.answer_choice(Answer::Iids(vec![2])) // unsuspend the suspended ally
                }
                DecisionKind::ChooseCards { .. } if label.as_ref() == Some(&RETURN_PICK) => {
                    e.answer_choice(Answer::Indices(vec![0])) // return the Plug-In Option
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the ally was unsuspended"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-PLUG".to_string()),
            "the Plug-In Option returned to hand"
        );
    }

    // With NO Tamer in play, the per-Tamer return returns nothing (cap 0), but the unsuspend still runs.
    #[test]
    fn when_digivolving_no_tamer_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &TAOMON, &PLUGIN, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, &["T-TAO"]));
        g.players[0].hand = vec!["EX2-024".into()];
        g.players[0].trash = vec!["T-PLUG".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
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
                .any(|card| card.number() == &"T-PLUG".to_string()),
            "no Tamer → the Option stays in trash"
        );
    }

    #[test]
    fn when_digivolving_returns_one_option_per_tamer_up_to_two() {
        let reg = Registry::new(vec![&CARD, &TAOMON, &RIKA, &PLUGIN, &FILLER]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, &["T-TAO"]));
        let mut ally = on_field(2, &["T-FILL"]);
        ally.suspended = true;
        g.players[0].battle.push(ally);
        g.players[0].battle.push(on_field(3, &["T-RIKA"]));
        g.players[0].battle.push(on_field(4, &["T-RIKA"]));
        g.players[0].hand = vec!["EX2-024".into()];
        g.players[0].trash = vec!["T-PLUG".into(), "T-PLUG".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut saw_return_pick = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChooseCards { .. } => {
                    assert_eq!(
                        e.decision().unwrap().prompt.label.as_ref(),
                        Some(RETURN_PICK.text())
                    );
                    saw_return_pick = true;
                    assert!(
                        !e.game().players[0].battle[1].suspended,
                        "ally unsuspended before return selection"
                    );
                    assert_eq!(e.game().players[0].trash, vec!["T-PLUG".to_string(); 2]);
                    assert_eq!(e.game().players[0].hand, vec!["T-FILL".to_string()]);
                    e.answer_choice(Answer::Indices(vec![0, 1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_ne!(r, StepResult::AwaitDecision, "decision loop finished");
        assert!(saw_return_pick);
        assert!(!e.committed().players[0].battle[1].suspended);
        assert_eq!(e.committed().players[0].trash.len(), 0);
        assert_eq!(e.committed().players[0].hand.len(), 3);
    }

    // box1 [Your Turn]: using a cost-2 Option debuffs 1 opponent Digimon by 3000.
    #[test]
    fn debuffs_on_cost2_option() {
        let reg = Registry::new(vec![&CARD, &PLUGIN, &FOE]);
        let mut g = base();
        g.players[0].battle.push(on_field(1, &["EX2-024"]));
        g.players[0].hand = vec!["T-PLUG".into()];
        g.players[1].battle.push(on_field(2, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 2),
            2000,
            "5000 − 3000 debuff"
        );
    }
}
