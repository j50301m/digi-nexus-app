//! EX1-021 MetalGarurumon（メタルガルルモン） — Blue Digimon, Lv.6, DP 12000, play cost 11, Mega, [Cyborg], Data.
//! Digivolve: Blue Lv.5: Cost 4.
//! Effect: [When Digivolving] Gain 1 memory for every 4 cards in your hand.
//!         [When Attacking] If you have 8 or more cards in your hand and a Tamer in play, return 1 of
//!         your opponent's Digimon with an [On Deletion] effect to the bottom of its owner's deck.
//!         Trash all of the digivolution cards of that Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q3207, Q3208.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_021::RETURN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let hand_len = ctx.game.hand_len(ctx.controller);
    let gain = (hand_len / 4) as i32;
    if gain == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: gain,
    }]))
}

fn controls_tamer(ctx: &Ctx) -> bool {
    ctx.game
        .battle(ctx.controller)
        .any(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let hand_len = ctx.game.hand_len(ctx.controller);
    if hand_len < 8 || !controls_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    // Mandatory: 1 opponent Digimon WITH an [On Deletion] effect (no candidate ⇒ no-op).
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().has_on_deletion(true),
        false,
        &RETURN_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ReturnToDeckBottom {
        iid: target,
        top: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX1-021",
    name: "メタルガルルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(11),
    attribute: Attribute::Data,
    traits: &[crate::TypeTrait::CYBORG],
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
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
                "[When Digivolving] Gain 1 memory for every 4 cards in your hand.",
                "【進化時】自分の手札4枚ごとに、メモリーを+1する。",
                "【進化時】我方手牌每有4張卡片，記憶體+1。",
                "【进化时】我方每持有4张手牌，内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] If you have 8 or more cards in your hand and a Tamer in play, return 1 of your opponent's Digimon with an [On Deletion] effect to the bottom of its owner's deck. Trash all of the digivolution cards of that Digimon.",
                "【アタック時】自分の手札が8枚以上のとき、自分のテイマーがいるなら、【消滅時】効果を持つ相手のデジモン1体をデッキの下に戻す。そのデジモンの持つ進化元は破棄する。",
                "【攻擊時】我方手牌8張以上時，場上若存在我方馴獸師，將對方1隻持有【消滅時】効果的數碼寶貝放回卡組下面。廢除該數碼寶貝所持有的進化元。",
                "【攻击时】当我方持有8张或更多的手牌时，若我方的场上存在驯兽师，将对方1只拥有【消灭时】效果的数码宝贝放回到其卡组最下方。丢弃该数码宝贝的所有进化源。",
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
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    static TAMER: CardDef = CardDef {
        number: "T-TAMER",
        name: "Tamermon",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        ..CardDef::EMPTY
    };
    // An opponent Digimon WITH a printed [On Deletion] box (eligible target).
    static HAS_OD: CardDef = CardDef {
        number: "T-OD",
        name: "Deathmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        effects: &[Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(crate::OutcomeData::Nothing),
            },
        )],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with NO [On Deletion] (NOT eligible).
    static NO_OD: CardDef = CardDef {
        number: "T-NOOD",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TAMER, &HAS_OD, &NO_OD])
    }

    // [When Attacking]: 8+ hand + a Tamer → the [On Deletion] Digimon is returned to deck bottom;
    // the plain one is never a candidate.
    #[test]
    fn returns_only_on_deletion_target() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-021"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = (0..8)
            .map(|_| "T-NOOD".to_string())
            .map(Into::into)
            .collect(); // 8 cards
        g.players[1].battle.push(inst(3, &["T-OD"]));
        g.players[1].battle.push(inst(4, &["T-NOOD"]));
        g.players[1].deck = vec!["T-NOOD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            // The only [On Deletion] candidate is iid 3; forced pick (single option).
            r = e.answer_choice(Answer::Iids(vec![3]));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the [On Deletion] Digimon was returned to deck"
        );
        assert!(
            c.players[1].deck.first().is_some_and(|x| x == "T-OD"),
            "it went to the BOTTOM of the deck (Vec front)"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 4),
            "the plain Digimon (no [On Deletion]) is untouched"
        );
    }

    // The [When Attacking] does nothing without 8+ hand.
    #[test]
    fn no_return_without_eight_cards() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-021"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = (0..5)
            .map(|_| "T-NOOD".to_string())
            .map(Into::into)
            .collect(); // only 5
        g.players[1].battle.push(inst(3, &["T-OD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 3),
            "no return with fewer than 8 cards in hand"
        );
    }

    // Load-bearing for the `has_on_deletion` filter: 8+ hand + a Tamer, but the ONLY opponent Digimon
    // have NO [On Deletion] effect → the mandatory pick has no candidate → the effect is a no-op.
    // (Reverting the `has_on_deletion(true)` filter makes both plain Digimon eligible; the forced
    // resume would then return one and this assertion fails.)
    #[test]
    fn no_return_when_no_on_deletion_target() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 5;
        g.next_iid = 20;
        g.players[0].battle.push(inst(1, &["EX1-021"]));
        g.players[0].battle.push(inst(2, &["T-TAMER"]));
        g.players[0].hand = (0..8)
            .map(|_| "T-NOOD".to_string())
            .map(Into::into)
            .collect(); // 8 cards
        g.players[1].battle.push(inst(3, &["T-NOOD"])); // no [On Deletion]
        g.players[1].battle.push(inst(4, &["T-NOOD"])); // no [On Deletion]
        g.players[1].deck = vec!["T-NOOD".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // If the filter were absent, a mandatory pick would appear here; answer it to prove the
        // effect still shouldn't have offered one (the assertion below is the real check).
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![3])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 3)
                && c.players[1].battle.iter().any(|i| i.iid == 4),
            "no opponent Digimon is returned when none has an [On Deletion] effect"
        );
    }

    // [When Digivolving]: 5 cards in hand → gain exactly 1 memory (Q3207).
    #[test]
    fn digivolving_gains_one_per_four_hand_cards() {
        let reg = reg();
        let mut g = Game::new();
        g.turn = 0;
        g.turn_count = 2;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 20;
        // Source Lv.5 to digivolve into MetalGarurumon (Blue Lv.5 → cost 4).
        g.players[0].battle.push(inst(1, &["T-LV5"]));
        g.players[0].hand = vec!["EX1-021".into()];
        // 4 more cards so hand is 5 at [When Digivolving] time (after EX1-021 leaves hand → 4? the
        // trigger reads the hand AFTER the digivolve card is placed: 5 cards remain here).
        g.players[0]
            .hand
            .extend((0..4).map(|_| ("T-NOOD".to_string()).into()));
        // digivolve requires a Lv.5 blue source.
        // (T-LV5 defined below via a dedicated registry.)
        let reg2 = Registry::new(vec![&CARD, &TAMER, &HAS_OD, &NO_OD, &LV5]);
        let mut e = Engine::new(g, &reg2);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            target: 1,
            hand_idx: 0,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        // memory before digivolve 0; pay 4 → -4; gain floor(4/4)=1 → -3. Hand at trigger = 4 remaining
        // (the 4 T-NOOD) → gain 1.
        assert_eq!(
            e.committed().memory,
            -3,
            "paid 4 to digivolve, gained 1 from 4 hand cards"
        );
        let _ = reg;
    }

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
}
