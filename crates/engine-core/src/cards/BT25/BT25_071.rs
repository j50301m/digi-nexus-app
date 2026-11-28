//! BT25-071 Orochimon（オロチモン） — Digimon / Black / Lv.5 / DP 6000 / play 7 / Ultimate / Virus /
//!   [Dark Dragon]/[Titan]/[TS].
//! Digivolve: Black Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[TS] trait: Cost 3
//! [Effect]
//!   [On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't attack until
//!     their turn ends.
//!   [All Turns] [Once Per Turn] When this Digimon suspends, reveal the top 3 cards of your deck.
//!     You may play 1 play cost 4 or lower [TS] trait Digimon card among them without paying the
//!     cost. Return the rest to the bottom of the deck.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon suspends, reveal the top 3 cards of your deck.
//!     You may play 1 play cost 4 or lower [TS] trait Digimon card among them without paying the
//!     cost. Return the rest to the bottom of the deck.
//! [Security] (none)
//! Q&A: (no official Q&A)
//!
//! §15-14-1: printed and inherited suspend effects retain separate per-slot uses.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_071::NO_ATTACK_PICK;
use crate::decision::prompt::catalog::bt25_071::PLAY_GATE;

/// `[On Play]`/`[When Digivolving]`: 1 opponent Digimon or Tamer can't attack until their turn
/// ends (mandatory; none → skip).
fn lock_attack(ctx: &Ctx) -> RunResult {
    let opp = ctx.controller ^ 1;
    // "Digimon or Tamers" — the card-type union the AND-only `Filter` can't express.
    let cands: Vec<Iid> = ctx
        .game
        .battle(opp)
        .filter(|i| {
            top_card_def(ctx.game, ctx.registry, i.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .map(|i| i.iid())
        .collect();
    let dur = until_their_turn_end(ctx);
    match ctx
        .pick_from_iids_prompt(cands, 1, 1, &NO_ATTACK_PICK)?
        .first()
    {
        Some(target) => Ok(Outcome::Sequence(vec![Op::Restrict {
            iid: target.clone(),
            restriction: Restriction::Attack,
            duration: dur,
        }])),
        None => Ok(Outcome::Nothing),
    }
}

/// A play cost 4 or lower [TS] trait Digimon card.
fn le_cost4_ts_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.is_play_cost_at_most(4)
        && crate::card_query::catalog::bt25_071::TRAIT_EXACT_1.matches(&d)
}

/// `[All Turns][OPT]` (printed AND inherited): when THIS Digimon suspends, reveal 3; may play 1
/// play cost ≤4 [TS] Digimon card free; the rest to the deck bottom.
fn when_this_suspends_reveal_play(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::DeckBottom,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let mut ops = Vec::new();
            // Reveal is mandatory; only the play can be declined.
            if reveal.iter().any(le_cost4_ts_digimon)
                && let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            le_cost4_ts_digimon,
                            0,
                            1,
                            &PLAY_GATE,
                        ),
                    )?
                    .first()
            {
                ops.push(Op::PlayRevealedCard {
                    batch: batch.clone(),
                    offset,
                    trigger_on_play: true,
                    enters_suspended: false,
                });
            }
            ops.push(Op::ReturnRevealed {
                batch,
                to_top_offsets: Vec::new(),
            });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT25-071",
    name: "オロチモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[TS] trait: Cost 3.
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["TS"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_DRAGON,
        crate::TypeTrait::TITAN,
        crate::TypeTrait::TS,
    ],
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
                "[On Play] [When Digivolving] 1 of your opponent's Digimon or Tamers can't attack until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン/テイマー1体はアタックできない。",
                "【登場時】【進化時】在對方回合結束前，對方1隻數碼寶貝/馴獸師無法攻擊。",
                "【登场时】【进化时】直到对方的回合结束为止，对方的1只数码宝贝/驯兽师无法进行攻击。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, reveal the top 3 cards of your deck. You may play 1 play cost 4 or lower [TS] trait Digimon card among them without paying the cost. Return the rest to the bottom of the deck.",
                "【お互いのターン】[ターン1回]このデジモンがレストしたとき、自分のデッキの上から3枚オープンする。その中の特徴「TS」を持つ登場コスト4以下のデジモンカード1枚をコストを支払わず登場できる。残りはデッキの下に戻す。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方卡組最上面翻開3張卡片。其中1張擁有「TS」特徵登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。其餘卡片放回卡組下面。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“TS”特征且登场费用不高于4的数码宝贝卡牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターン1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When this Digimon suspends, reveal the top 3 cards of your deck. You may play 1 play cost 4 or lower [TS] trait Digimon card among them without paying the cost. Return the rest to the bottom of the deck.",
                "【お互いのターン】[ターン1回]このデジモンがレストしたとき、自分のデッキの上から3枚オープンする。その中の特徴「TS」を持つ登場コスト4以下のデジモンカード1枚をコストを支払わず登場できる。残りはデッキの下に戻す。",
                "【雙方回合】［每回合1次］此數碼寶貝休息時，從我方卡組最上面翻開3張卡片。其中1張擁有「TS」特徵登場消耗值4以下的數碼寶貝卡不需耗費消耗值即可登場。其餘卡片放回卡組下面。",
                "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张拥有“TS”特征且登场费用不高于4的数码宝贝卡牌。剩余的卡牌放回到卡组最下方。",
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
                run: |ctx| lock_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| lock_attack(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_this_suspends_reveal_play(ctx),
            },
        ),
        // [Inherited] — the same box, per-slot OPT key.
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| when_this_suspends_reveal_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A ≤cost-4 [TS] hand of the reveal box.
    static TS4: CardDef = CardDef {
        number: "T-TS4",
        name: "Tsfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    // A [TS] card OVER the cost line — never playable by the box.
    static TS5: CardDef = CardDef {
        number: "T-TS5",
        name: "Tsfivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPPTAMER: CardDef = CardDef {
        number: "T-OTAMER",
        name: "Oppmon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g
    }

    // [On Play]: the opponent's TAMER is a legal target and gets the can't-attack lock.
    #[test]
    fn on_play_locks_an_opponent_tamer() {
        let reg = Registry::new(vec![&CARD, &OPPTAMER, &FILL]);
        let mut g = base();
        g.players[0].hand = vec!["BT25-071".into()];
        g.players[1].battle.push(inst(10, &["T-OTAMER"], false));
        g.players[1].battle.push(inst(11, &["T-FILL"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&10) && options.contains(&11),
                        "the Tamer AND the Digimon are offered"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 10, Restriction::Attack),
            "the opponent Tamer got the can't-attack lock"
        );
        assert!(
            !crate::state::restriction_active(c, &reg, 11, Restriction::Attack),
            "the unpicked Digimon is unrestricted"
        );
    }

    // [When Digivolving] (effect index 1): digivolving into Orochimon also locks an opponent.
    #[test]
    fn when_digivolving_locks_an_opponent() {
        static SRC4: CardDef = CardDef {
            number: "T-SRC4",
            name: "Src4mon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(4),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC4, &OPPTAMER, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC4"], false));
        g.players[0].hand = vec!["BT25-071".into()];
        g.players[1].battle.push(inst(10, &["T-OTAMER"], false));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        assert!(
            crate::state::restriction_active(c, &reg, 10, Restriction::Attack),
            "the opponent Tamer got the can't-attack lock"
        );
    }

    // [All Turns][OPT]: Orochimon's own attack declaration suspends it → reveal 3, play the ≤4
    // [TS] card free (the cost-5 one is not offered), the rest go to the deck BOTTOM.
    #[test]
    fn attack_suspend_reveals_and_plays_ts_free_rest_to_bottom() {
        let reg = Registry::new(vec![&CARD, &TS4, &TS5, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-071"], false));
        // Deck tail = top: reveal order = T-TS4, T-TS5, T-FILL.
        g.players[0].deck = vec!["T-FILL".into(), "T-TS5".into(), "T-TS4".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-TS4".to_string()],
                        "only the ≤cost-4 [TS] Digimon is offered"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TS4")),
            "the [TS] card was played for free"
        );
        assert_eq!(c.memory, 10, "no cost paid");
        // The 2 unplayed reveals returned to the deck BOTTOM (Vec head).
        assert_eq!(c.players[0].deck.len(), 2);
        assert!(
            c.players[0].deck.iter().any(|d| d == "T-TS5")
                && c.players[0].deck.iter().any(|d| d == "T-FILL"),
            "the rest returned to the deck"
        );
    }

    // [Once Per Turn]: a second suspend of the same Orochimon in one turn does not re-fire.
    #[test]
    fn second_suspend_same_turn_is_swallowed() {
        let reg = Registry::new(vec![&CARD, &TS4, &FILL]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["BT25-071"], false));
        g.players[0].deck = vec!["T-TS4".into(); 6];
        g.players[1].security = vec![SecCard::down("T-FILL".into()); 2];
        let mut e = Engine::new(g, &reg);
        // First attack: fires the box (decline the play — pick nothing).
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut fired = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { min: 0, .. }
                    if e.decision().expect("decision").prompt.label.as_ref()
                        == Some(&PLAY_GATE) =>
                {
                    fired += 1;
                    e.answer_choice(Answer::Indices(if false { vec![0] } else { vec![] }))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(fired, 1, "the box fired on the first suspend");
        // Manually unsuspend, then attack again the same turn: no second reveal offer.
        let mut c2 = e.committed().clone();
        if let Some(i) = c2.players[0].battle.iter_mut().find(|i| i.iid == 1) {
            i.suspended = false;
        }
        let mut e = Engine::new(c2, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            if matches!(
                e.decision().expect("d").kind,
                DecisionKind::ChooseCards { .. } | DecisionKind::YesNo
            ) && e.decision().expect("decision").prompt.label.as_ref() == Some(&PLAY_GATE)
            {
                panic!("[Once Per Turn] spent — no second reveal");
            }
            r = e.answer_choice(Answer::Bool(true));
        }
    }

    // Inherited box (buried Orochimon): the host's suspend fires the same reveal-play.
    #[test]
    fn inherited_box_fires_when_host_suspends() {
        let reg = Registry::new(vec![&CARD, &TS4, &TS5, &FILL]);
        let mut g = base();
        // Orochimon buried under a bigger top.
        g.players[0]
            .battle
            .push(inst(1, &["BT25-071", "T-TS5"], false));
        g.players[0].deck = vec!["T-TS4".into(), "T-TS4".into(), "T-TS4".into()];
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().is_some_and(|t| t == "T-TS4")),
            "the inherited box played the revealed [TS] card"
        );
    }

    #[test]
    fn owned_suspend_reveal_precedes_choice_and_restores_for_both_slots() {
        for inherited in [false, true] {
            for accept in [false, true] {
                let reg = Registry::new(vec![&CARD, &TS4, &TS5, &FILL]);
                let mut g = base();
                let stack = if inherited {
                    vec!["BT25-071", "T-TS5"]
                } else {
                    vec!["BT25-071"]
                };
                g.players[0].battle.push(inst(1, &stack, false));
                g.players[0].deck = vec![
                    "T-FILL".into(),
                    "T-FILL".into(),
                    "T-TS5".into(),
                    "T-TS4".into(),
                ];
                g.players[1].security = vec![SecCard::down("T-FILL".into())];
                let mut e = Engine::new(g, &reg);
                let mut r = e.act(Action::Attack {
                    attacker: 1,
                    target: crate::AttackTargetData::Player,
                });
                let mut saw_gate = false;
                let mut saw_pick = false;
                for _ in 0..20 {
                    if r != StepResult::AwaitDecision {
                        break;
                    }
                    let d = e.decision().expect("decision").clone();
                    r = match d.kind.selection_kind().clone() {
                        DecisionKind::OrderCards {
                            constraints,
                            selected,
                            ..
                        } => e.answer_choice(Answer::Indices(
                            constraints
                                .complete_order(&selected, &selected)
                                .expect("valid default order"),
                        )),
                        DecisionKind::ChooseCards {
                            options, min, max, ..
                        } if d.prompt.label.as_ref() == Some(&PLAY_GATE) => {
                            saw_gate = true;
                            saw_pick = true;
                            assert_eq!((min, max), (0, 1));
                            assert_eq!(options.len(), 1);
                            assert_eq!(e.game().players[0].deck, ["T-FILL"]);
                            assert_eq!(e.game().players[0].battle.len(), 1);
                            assert_eq!(d.prompt.revealed.len(), 3);
                            assert!(e.events().iter().any(|event| matches!(event,
                                ClientEvent::Revealed { player: 0, cards } if cards == &["T-TS4", "T-TS5", "T-FILL"]
                            )));
                            e = Engine::restore(e.snapshot(), &reg);
                            e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                        }
                        DecisionKind::ChooseCards {
                            options, min, max, ..
                        } => {
                            saw_pick = true;
                            assert!(accept);
                            assert_eq!((min, max), (1, 1));
                            assert_eq!(options, ["T-TS4"]);
                            e.answer_choice(Answer::Indices(vec![0]))
                        }
                        DecisionKind::ChoosePendingEffect { options } => {
                            e.answer_choice(Answer::Number(options.len() as i32))
                        }
                        other => panic!("unexpected decision: {other:?}"),
                    };
                }
                assert_eq!(r, StepResult::Idle);
                assert!(saw_gate);
                assert!(saw_pick);
                let c = e.committed();
                assert_eq!(c.memory, 10);
                assert_eq!(c.players[0].battle.len(), 1 + usize::from(accept));
                assert_eq!(c.players[0].deck.len(), if accept { 3 } else { 4 });
                assert_eq!(
                    c.players[0].deck.last().map(|card| card.as_str()),
                    Some("T-FILL")
                );
            }
        }
    }

    #[test]
    fn owned_suspend_reveals_non_candidates_and_returns_every_card() {
        let reg = Registry::new(vec![&CARD, &TS5, &FILL]);
        for count in [0, 3] {
            let mut g = base();
            g.players[0].battle.push(inst(1, &["BT25-071"], false));
            g.players[0].deck = vec!["T-TS5".into(); count];
            g.players[1].security = vec![SecCard::down("T-FILL".into())];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            for _ in 0..10 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e
                    .decision()
                    .expect("decision")
                    .kind
                    .selection_kind()
                    .clone()
                {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("no playable card, no optional question: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(e.committed().players[0].deck.len(), count);
            assert_eq!(e.committed().players[0].battle.len(), 1);
            assert_eq!(e.events().iter().filter(|event| matches!(event,
                ClientEvent::Revealed { player: 0, cards } if cards == &["T-TS5", "T-TS5", "T-TS5"]
            )).count(), usize::from(count > 0));
        }
    }

    #[test]
    fn static_shape() {
        assert_eq!(CARD.digivolve.len(), 2);
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["TS"] && r.level == Some(4) && r.cost == 3)
        );
        assert!(le_cost4_ts_digimon(&crate::LiveCard::loose(&TS4)));
        assert!(
            !le_cost4_ts_digimon(&crate::LiveCard::loose(&TS5)),
            "cost 5 is over the line"
        );
        assert!(
            !le_cost4_ts_digimon(&crate::LiveCard::loose(&FILL)),
            "no [TS] trait"
        );
    }
}
