//! BT22-067 LordKnightmon（ロードナイトモン） — Digimon / Black·Red / Lv.6 / DP 12000 / play 12 / Mega / Virus /
//!   [Holy Warrior][Royal Knight][CS].
//! Digivolve: Black/Red Lv.5: Cost 4 (the two single-colour OR lines, §4-24).
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] Lv.5 w/[CS] trait: Cost 3 / While you have 3 or
//!     fewer security cards, [Rie Kishibe]: Cost 5
//!   ＜Raid＞ ＜Reboot＞
//!   [On Play] [When Digivolving] 1 of your Digimon gets +3000 DP until your opponent's turn ends.
//!     Then, 1 of your Digimon may attack a player.
//!   [All Turns] [Once Per Turn] When Digimon attack players, reveal the top 3 cards of your deck. You
//!     may play 1 play cost 4 or lower black or red card among them without paying the cost. Trash the
//!     rest.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q4925 a Tamer-source LordKnightmon can't attack the turn it digivolves. Q4926/Q4927 the
//!   [All Turns] box and the ＜Raid＞/§11-2-7 target-switch may interleave (both are legal).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt22_067::ATTACKER_PICK;
use crate::decision::prompt::catalog::bt22_067::BUFF_PICK;
use crate::decision::prompt::catalog::bt22_067::REVEAL_PLAY_PICK;

/// The "[Rie Kishibe]: Cost 5" Tamer-source line condition — "while you have 3 or fewer security
/// cards" (a static security-count read, safe in `digivolve_costs`).
fn rie_line_while_le3_security(c: &PersistentCtx) -> bool {
    c.game.security_len(c.controller) <= 3
}

/// A play cost ≤4 black or red card (any card type — "1 play cost 4 or lower black or red card").
fn le4_black_or_red(d: &impl CardFacts) -> bool {
    d.is_play_cost_at_most(4)
        && (d.printed_colors().contains(&Color::Black) || d.printed_colors().contains(&Color::Red))
}

/// `[On Play]/[When Digivolving]`: +3000 DP to 1 of your Digimon until the opponent's turn ends, then
/// 1 of your Digimon may attack a player.
fn on_play(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "1 of your Digimon gets +3000 DP until your opponent's turn ends" (LordKnightmon itself qualifies).
    if let Some(target) = ctx.pick_digimon_prompt(Filter::your_digimon(), false, &BUFF_PICK)? {
        ops.push(Op::ModifyDp {
            iid: target,
            delta: 3000,
            duration: until_their_turn_end(ctx),
        });
    }
    if ops.is_empty() {
        attack_player(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| attack_player(ctx)))
    }
}

fn attack_player(ctx: &Ctx) -> RunResult {
    let attackers = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Player))
        .collect::<Vec<_>>();
    if attackers.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(attacker) = ctx
        .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
        attacker,
        scope: OptionalAttackScope::Player,
        end_of_turn: false,
    }]))
}

/// `[All Turns][Once Per Turn]` `When::WhenYouAttack`: when a Digimon attacks a PLAYER, reveal top 3,
/// may play 1 ≤4-cost black/red card free, the rest → trash.
fn on_attack_player_reveal(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = &ctx.event
    else {
        return Ok(Outcome::Nothing); // "when Digimon attack PLAYERS"
    };
    Ok(Outcome::reveal(
        ctx.controller,
        3,
        RevealRemainder::Trash,
        |ctx, batch| {
            let reveal = ctx.revealed(&batch.clone());
            let mut ops = Vec::new();
            if reveal.iter().any(le4_black_or_red)
                && let Some(&offset) = ctx
                    .for_play(
                        ctx.controller,
                        CardZone::Deck,
                        pick_cards_from_revealed_where(
                            ctx,
                            &reveal,
                            le4_black_or_red,
                            0,
                            1,
                            &REVEAL_PLAY_PICK,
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
            ops.push(Op::TrashRevealed { batch });
            Ok(Outcome::Sequence(ops))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT22-067",
    name: "ロードナイトモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[CS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            traits: &["CS"],
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
        crate::TypeTrait::CS,
    ],
    // "While you have 3 or fewer security cards, [Rie Kishibe]: Cost 5" — the N4 Tamer-source line.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        kind: DigivolveLineKind::Condition,
        from_name: Some("岸部リエ"),
        from_name_contains: None,
        from_pred: None,
        cost: 5,
        condition: rie_line_while_le3_security,
    }],
    properties: &[Property::Raid, Property::Reboot],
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
                "[On Play] [When Digivolving] 1 of your Digimon gets +3000 DP until your opponent's turn ends. Then, 1 of your Digimon may attack a player.",
                "【登場時】【進化時】相手のターン終了まで、自分のデジモン1体をDP+3000。その後、自分のデジモン1体でプレイヤーにアタックできる。",
                "【登場時】【進化時】在對方回合結束前，我方1隻數碼寶貝的DP值+3000。之後，可以使用我方1隻數碼寶貝攻擊玩家。",
                "【登场时】【进化时】直到对方的回合结束为止，我方1只数码宝贝的DP+3000。此后，可以用我方的1只数码宝贝攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When Digimon attack players, reveal the top 3 cards of your deck. You may play 1 play cost 4 or lower black or red card among them without paying the cost. Trash the rest.",
                "【お互いのターン】[ターンに1回]デジモンがプレイヤーにアタックしたとき、自分のデッキの上から3枚オープンする。その中の黒/赤の登場コスト4以下のカード1枚をコストを支払わずに登場できる。残りは破棄する。",
                "【雙方回合】［每回合1次］數碼寶貝攻擊玩家時，從我方卡組最上面翻開3張卡片。其中1張黑色/紅色登場消耗值4以下的卡片不需耗費消耗值即可登場。廢除其餘卡片。",
                "【双方的回合】[每回合1次]当数码宝贝攻击玩家时，翻开我方卡组最上方的3张卡牌。可以不支付费用登场其中1张登场费用不高于4的黑色/红色卡牌。剩余的卡牌丢弃。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenYouAttack,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_attack_player_reveal(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RIE: CardDef = CardDef {
        number: "T-RIE",
        name: "岸部リエ",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Fivemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A ≤4-cost black card (the reveal-play candidate).
    static BLACK3: CardDef = CardDef {
        number: "T-BLK3",
        name: "Black3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A blue card that must NOT be a candidate.
    static BLUE3: CardDef = CardDef {
        number: "T-BLU3",
        name: "Blue3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn data_lines() {
        assert!(CARD.properties.contains(&Property::Raid));
        assert!(CARD.properties.contains(&Property::Reboot));
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "dual-colour = OR lines"
        );
        assert_eq!(CARD.conditional_digivolve_from.len(), 1);
        assert!(le4_black_or_red(&BLACK3) && !le4_black_or_red(&BLUE3));
    }

    // [On Play]: pick a Digimon → +3000 until opponent's turn ends; decline the optional player attack.
    #[test]
    fn on_play_buffs_and_offers_attack() {
        let reg = Registry::new(vec![&CARD, &LV5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT22-067".into()];
        g.players[1].security = vec!["T-L5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut lk_iid = None;
        while r == StepResult::AwaitDecision && guard < 20 {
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
                    lk_iid = options.first().copied();
                    e.answer_choice(Answer::Iids(lk_iid.into_iter().collect()))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the player attack
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let lk = lk_iid
            .and_then(|iid| c.players[0].battle.iter().find(|i| i.iid == iid))
            .expect("LK");
        assert!(
            lk.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Dp(3000))),
            "LordKnightmon got the +3000 buff"
        );
    }

    // The Rie Kishibe line requires at most three security cards.
    #[test]
    fn rie_conditional_line_gated_by_security() {
        let reg = Registry::new(vec![&CARD, &RIE, &LV5]);
        let base = |sec: usize| {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 10;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-RIE"], false));
            g.players[0].hand = vec!["BT22-067".into()];
            g.players[0].deck = vec!["T-L5".into(); 5];
            g.players[0].security = vec!["T-L5".into(); sec];
            g
        };
        let has_digivolve = |g: &Game| {
            crate::legal_actions(g, &reg)
                .expect("board query settles")
                .iter()
                .any(|a| {
                    matches!(
                        a,
                        Action::Digivolve {
                            target: 1,
                            hand_idx: 0,
                            ..
                        }
                    )
                })
        };
        assert!(
            has_digivolve(&base(3)),
            "≤3 security → [Rie Kishibe]: Cost 5 line offered"
        );
        assert!(!has_digivolve(&base(4)), "≥4 security → line not offered");
    }

    // [All Turns]: when LordKnightmon attacks a player, reveal 3 and play a ≤4-cost black card free.
    #[test]
    fn attack_player_reveals_and_plays_black_card() {
        let reg = Registry::new(vec![&CARD, &BLACK3, &BLUE3, &LV5]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.next_iid = 30;
            // LordKnightmon on the field, able to attack; the deck top is a ≤4-cost black card.
            g.players[0].battle.push(inst(1, &["BT22-067"], false));
            g.players[0].deck = vec!["T-BLU3".into(), "T-BLU3".into(), "T-BLK3".into()]; // top = BLACK3
            g.players[1].security = vec!["T-L5".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 30 {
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
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        assert!(e.game().players[0].deck.is_empty());
                        assert!(e.game().players[0].trash.is_empty());
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Bool(accept))
                    }
                    DecisionKind::ChooseCards { .. } => {
                        e.answer_choice(Answer::Indices(if accept { vec![0] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            assert_eq!(r, StepResult::Idle);
            assert_eq!(c.players[0].trash.len(), if accept { 2 } else { 3 });
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("T-BLK3")),
                accept,
                "the ≤4-cost black card was played only when accepted"
            );
        }
    }
    #[test]
    fn digivolving_buff_lands_before_cross_zero_player_attack() {
        let reg = Registry::new(vec![&CARD, &LV5, &BLUE3]);
        for accept in [false, true] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 2;
            g.next_iid = 30;
            g.players[0].battle.push(inst(1, &["T-L5"], false));
            g.players[0].hand = vec!["BT22-067".into()];
            g.players[0].deck = vec!["T-BLU3".into(); 4];
            g.players[1].security = vec!["T-BLU3".into(); 2];
            g.players[1].deck = vec!["T-BLU3".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            });
            let mut saw_gate = false;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::OrderCards {
                        constraints,
                        selected,
                        ..
                    } => e.answer_choice(Answer::Indices(
                        constraints
                            .complete_order(&selected, &selected)
                            .expect("valid default order"),
                    )),
                    DecisionKind::ChooseDigimon { min: 1, .. } => {
                        e.answer_choice(Answer::Iids(vec![1]))
                    }
                    DecisionKind::ChooseDigimon {
                        options, min: 0, ..
                    } => {
                        assert_eq!(options, vec![1]);
                        assert!(
                            !saw_gate,
                            "no second refusal after selecting the player attack"
                        );
                        saw_gate = true;
                        assert_eq!(e.game().memory, -2);
                        assert_eq!(crate::effective_dp(e.game(), &reg, 1), 15000);
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Iids(if accept { vec![1] } else { vec![] }))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    other => panic!("unexpected {other:?}"),
                };
            }
            assert!(saw_gate);
            assert_eq!(r, StepResult::Idle);
            assert_eq!(
                e.committed().players[1].security.len(),
                if accept { 1 } else { 2 }
            );
            assert_eq!(
                e.committed().players[0].trash.len(),
                if accept { 3 } else { 0 }
            );
            assert_eq!(
                e.events()
                    .iter()
                    .filter(|event| matches!(event, ClientEvent::AttackDeclared { .. }))
                    .count(),
                usize::from(accept)
            );
        }
    }
}
