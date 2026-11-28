//! EX11-013 Sangomon（サンゴモン） — Digimon / Blue / Lv.3 / DP 1000 / play cost 3 / Rookie / Data /
//!   [Mollusk]/[LIBERATOR].
//! Digivolve: Blue Lv.2: Cost 0.
//! [Effect]
//!   [When Moving] [On Play] If you have 7 or fewer cards in your hand, ＜Draw 1＞.
//!   (Rule) Trait: Has [Aquatic] Type.
//! [Inherited Effect]
//!   [End of Attack] [Once Per Turn] Gain 1 memory.
//! [Security] (none)
//! (no official Q&A for this card)
//!
//! - effect[0]/[1] `[When Moving]`/`[On Play]` (shared body): if the controller has ≤7 hand cards,
//!   ＜Draw 1＞ (mandatory, no gate; reads the LIVE hand — EX8-020 idiom). >7 cards ⇒ nothing.
//! - inherited `[End of Attack][Once Per Turn]` (`When::EndOfAttack`, `ActiveAt::Inherited`, OPT):
//!   the carrier's attack ended → gain 1 memory (mandatory, no target).
//! - `(Rule) Trait: [Aquatic]` → `rule_traits: ["水棲型"]` (§4-23; a rule name, not a printed type).

use crate::cards::prelude::*;

/// `[When Moving]`/`[On Play]`: if ≤7 hand cards, ＜Draw 1＞ (mandatory).
fn draw_if_hand_ok(ctx: &Ctx) -> RunResult {
    let hand_ok = ctx.game.hand_len(ctx.controller) <= 7;
    if !hand_ok {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Draw {
        player: ctx.controller,
        n: 1,
    }]))
}

/// Inherited `[End of Attack][Once Per Turn]`: gain 1 memory.
fn inherited_gain_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX11-013",
    name: "サンゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::MOLLUSK, crate::TypeTrait::LIBERATOR],
    rule_traits: &["水棲型"],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack] [Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack] [Once Per Turn] Gain 1 memory.",
                "【アタック終了時】[ターンに1回]メモリー+1。",
                "【攻擊結束時】［每回合1次］記憶體+1。",
                "【攻击结束时】[每回合1次]内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Moving] [On Play]",
                "【移動時】【登場時】",
                "【移動時】【登場時】",
                "【移动时】【登场时】",
            )),
            text: PromptText::new(
                "[When Moving] [On Play] If you have 7 or fewer cards in your hand, ＜Draw 1＞.",
                "【移動時】【登場時】自分の手札が7枚以下なら、≪1ドロー≫。",
                "【移動時】【登場時】若我方手牌在7張卡片以下，《1抽》。",
                "【移动时】【登场时】若我方持有的手牌不多于7张，则《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenMoving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_if_hand_ok(ctx),
            },
        ),
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| draw_if_hand_ok(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_gain_memory(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC2: CardDef = CardDef {
        number: "T-S2",
        name: "Src2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FIL",
        name: "Fillermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // A Tamer whose `[Main]` moves the first eligible breeding-area Digimon to the battle area —
    // the `[When Moving]` test idiom (mirrors EX11-007's `MOVER`).
    static MOVER: CardDef = CardDef {
        number: "T-MOVER",
        name: "Movermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::MoveBreedingToBattle {
                            player: ctx.controller,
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
    fn printed_shape() {
        assert_eq!(CARD.level, 3);
        assert_eq!(CARD.dp, 1000);
        assert_eq!(CARD.attribute.as_trait(), ["データ種"]);
        assert!(CARD.rule_traits.contains(&"水棲型"));
        assert_eq!(CARD.digivolve.len(), 1);
        assert_eq!(CARD.digivolve[0].cost, 0);
    }

    // [On Play] engine-driven: with ≤7 hand cards (post-play) → draws 1.
    #[test]
    fn on_play_engine_draws_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // above the play cost (3)
        g.next_iid = 30;
        g.players[0].hand = vec!["EX11-013".into()]; // 0 left after playing ≤ 7
        g.players[0].deck = vec!["T-FIL".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(c.players[0].hand, vec!["T-FIL".to_string()], "drew 1 card");
        assert!(
            c.players[0].deck.is_empty(),
            "the deck's only card was drawn"
        );
    }

    // The other side of the same gate, one card over the line: 8 in hand once Sangomon has left it,
    // so ＜Draw 1＞ is skipped. The deck is deliberately STOCKED — an empty deck would make "no card
    // was drawn" true for a reason that has nothing to do with the hand-size condition.
    #[test]
    fn no_draw_when_hand_full() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5; // above the play cost (3)
        g.next_iid = 30;
        let mut hand = vec!["EX11-013".to_string()];
        hand.extend(std::iter::repeat_n("T-FIL".to_string(), 8)); // 8 remain after playing → > 7
        g.players[0].hand = (hand).into_iter().map(Into::into).collect();
        g.players[0].deck = vec!["T-FIL".into(); 5];
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        let c = e.committed();
        assert_eq!(
            c.players[0].hand.len(),
            8,
            "8 > 7, so the hand was not topped up"
        );
        assert_eq!(
            c.players[0].deck.len(),
            5,
            "and the stocked deck was never touched"
        );
    }

    // [When Moving] engine-driven: promoting Sangomon from breeding to battle also checks the ≤7
    // hand-size gate and draws.
    #[test]
    fn when_moving_engine_draws_when_hand_small() {
        let reg = Registry::new(vec![&CARD, &MOVER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30;
        g.players[0].breeding.push(inst(1, &["EX11-013"]));
        g.players[0].battle.push(inst(2, &["T-MOVER"]));
        g.players[0].deck = vec!["T-FIL".into()]; // hand starts empty (0 ≤ 7)
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, Action::ActivateMain { iid: 2 }, &[]);
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "Sangomon moved to the battle area"
        );
        assert_eq!(c.players[0].hand, vec!["T-FIL".to_string()], "drew 1 card");
    }

    // Inherited [End of Attack][OPT] engine-driven: gain 1 memory once the attack this Digimon is
    // buried under ends. The security card's DP is far below the attacker's so the check resolves
    // without any further decision.
    #[test]
    fn inherited_engine_gains_memory_at_end_of_attack() {
        let reg = Registry::new(vec![&CARD, &FILLER, &SRC2]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // below the clamp ceiling (10), so the +1 gain is observable
        g.next_iid = 30;
        // Sangomon buried under a stronger top (2000 DP) — the attacking instance.
        g.players[0].battle.push(inst(1, &["EX11-013", "T-FIL"]));
        // A weak lone security card (1000 DP ≪ 2000) so the attacker wins the check outright.
        g.players[1].security = vec!["T-S2".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert_eq!(
            c.memory, 6,
            "the inherited box gained 1 memory when the attack ended"
        );
    }
}
