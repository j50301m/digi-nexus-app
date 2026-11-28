//! BT11-033 MirageGaogamon（ミラージュガオガモン） — Blue Digimon, Lv.6, DP 12000, play cost 12, Mega, Data,
//! [Beast Knight].
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving] Return 1 of your opponent's level 5 or lower Digimon to its owner's
//!           hand. If no Digimon was returned by this effect, your opponent adds the top card of
//!           their security stack to their hand.
//!         [All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, gain 1
//!           memory for every 4 cards in your opponent's hand.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1202, Q2070, §13, §15-15-5.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt11_033::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // MANDATORY: return 1 opponent level-5-or-lower Digimon to its owner's hand.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().max_level(5), false, &RETURN_PICK)?
    else {
        // No eligible target ⇒ "no Digimon was returned" outright.
        return opponent_adds_security_top(ctx);
    };
    // "If no Digimon was returned by this effect" — read from the applied report of the bounce.
    Ok(Outcome::then_sequence(
        vec![Op::ReturnToHand { iid: target }],
        move |ctx, applied| {
            if applied.took_effect(0) {
                Ok(Outcome::Nothing)
            } else {
                opponent_adds_security_top(ctx)
            }
        },
    ))
}

/// The "didn't return" branch: the OPPONENT adds the top card of their security stack to their
/// hand. Top of the security stack = the `Vec` tail (the side a §13 check pops).
fn opponent_adds_security_top(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let sec_len = ctx.game.security_len(opp);
    let Some(top) = sec_len.checked_sub(1) else {
        return Ok(Outcome::Nothing); // no security to add
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: opp,
        zone: CardZone::Security,
        indices: vec![top],
    }]))
}

fn opponent_hand_grew_gain_memory(ctx: &Ctx) -> RunResult {
    let Event::CardAddedToHand { player, count } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // M8 delivers `OpponentCardAddedToHand` only to the hand-grower's opponent → `player` is the
    // controller's opponent; defensively re-check + require ≥1 card actually added.
    if player == ctx.controller || count == 0 {
        return Ok(Outcome::Nothing);
    }
    let opp_hand = ctx.game.hand_len(player);
    let gain = (opp_hand / 4) as i32; // "1 memory for every 4 cards in your opponent's hand"
    if gain == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: gain,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT11-033",
    name: "ミラージュガオガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::BEAST_KNIGHT],
    effect_texts: &[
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
                "[When Digivolving] Return 1 of your opponent's level 5 or lower Digimon to its owner's hand. If no Digimon was returned by this effect, your opponent adds the top card of their security stack to their hand.",
                "【進化時】Lv.5以下の相手のデジモン1体を手札に戻す。この効果で相手のデジモンを戻せなかったとき、相手は、相手のセキュリティを上から1枚手札に加える。",
                "【進化時】將對方1隻Lv.5以下的數碼寶貝放回手牌。以此效果沒有放回對方的數碼寶貝時，對方從對方安全區最上面將1張卡片加入手牌。",
                "【进化时】将对方1只等级不高于Lv.5的数码宝贝放回到其手牌中。当通过此效果没有将对方的数码宝贝放回时，对方将其安防区最上方的1张卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When an effect adds cards to your opponent's hand, gain 1 memory for every 4 cards in your opponent's hand.",
                "【お互いのターン】[ターンに1回]効果で相手の手札が増えたとき、相手の手札4枚ごとに、メモリー+1。",
                "【雙方回合】［每回合1次］對方因效果而增加手牌時，對方每有4張手牌，記憶體+1。",
                "【双方的回合】[每回合1次]当对方的手牌因效果而增加时，对方每持有4张手牌，内存值+1。",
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
            When::OpponentCardAddedToHand,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| opponent_hand_grew_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static LV5: CardDef = CardDef {
        number: "T-L5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-L6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static SECCARD: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: a level-5 opponent is returned (≤Lv5); no security add.
    #[test]
    fn digivolving_returns_lv5_opponent() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV5, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT11-033".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[1].battle.push(inst(10, &["T-L5"], false));
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 10),
            "Lv.5 opponent returned"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "security untouched (a Digimon was returned)"
        );
    }

    // [When Digivolving]: only a Lv.6 opponent (NOT ≤Lv5) → no return → the opponent adds their
    // security top to hand (Q2070: no [Security] activation).
    #[test]
    fn no_return_adds_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &BASE, &LV6, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT11-033".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[1].battle.push(inst(10, &["T-L6"], false)); // Lv.6 — not eligible
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.6 opponent stays"
        );
        assert!(
            c.players[1].security.is_empty(),
            "the security top was moved to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SEC".to_string()),
            "added to the opponent's hand"
        );
    }

    // (§15-15-5, Q1814's family for the return shape): the only ≤Lv.5 target can't be
    // returned by effects — the pick is still mandatory, the bounce is blocked, and "no Digimon was
    // returned by this effect" is read from the applied report ⇒ the opponent adds their security
    // top to hand.
    #[test]
    fn opponent_adds_security_top_when_the_only_target_is_return_immune() {
        static IMMUNE: CardDef = CardDef {
            number: "T-IMM",
            name: "Immunemon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::ReturnByEffects)]
                }),
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &BASE, &IMMUNE, &SECCARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT11-033".into()];
        g.players[0].deck = vec!["T-BASE".into()];
        g.players[1].battle.push(inst(10, &["T-IMM"], false)); // Lv.5 ⇒ forced target, immune
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut picked = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "the immune target is still offered");
                    picked = true;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            picked,
            "the return pick is mandatory even for an immune target"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the immune target stays on the field"
        );
        assert!(
            c.players[1].security.is_empty(),
            "chosen but not returned ⇒ the security top was moved to hand"
        );
        assert!(
            c.players[1]
                .hand
                .iter()
                .any(|card| card.number() == &"T-SEC".to_string()),
            "added to the opponent's hand"
        );
    }

    // effect[1]: an effect grows the opponent's hand to 8 → gain 2 memory (8/4).
    #[test]
    fn opponent_hand_grew_gains_memory_per_four() {
        // a p1 [Main] Digimon that draws 2 → grows p1's hand → OpponentCardAddedToHand on p0.
        static GROWER: CardDef = CardDef {
            number: "T-GROW",
            name: "Growmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(4),
            dp: CardNumber::new(4000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::OnPlay,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                            player: ctx.controller,
                            n: 2,
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        static HC: CardDef = CardDef {
            number: "T-HC",
            name: "Handmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &GROWER, &HC]);
        let mut g = Game::new();
        g.turn = 1; // opponent's (p1's) turn
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 0;
        g.next_iid = 50;
        // p0's MirageGaogamon on the field.
        g.players[0].battle.push(inst(1, &["BT11-033"], false));
        // p1 starts with 6 hand cards; drawing 2 → 8 in hand → 8/4 = 2 memory for p0.
        g.players[1].hand = vec!["T-GROW".into()];
        g.players[1].deck = vec!["T-HC".into(); 8];
        // pad p1's hand so that AFTER playing GROWER (−1) + drawing 2 it lands at 8.
        g.players[1].hand.extend(vec!["T-HC".into(); 6]); // 7 in hand; play GROWER → 6; +2 = 8
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 1, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        // p0 gains 8/4 = 2 memory (its side = positive for p0).
        assert_eq!(
            crate::memory_from(e.committed(), 0),
            2,
            "+1 memory per 4 opponent hand cards"
        );
    }
}
