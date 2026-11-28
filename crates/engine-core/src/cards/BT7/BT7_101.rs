//! BT7-101 Thunder Laser（サンダーレーザー） — Green Option, play cost 1.
//! Effect: [Main] If you have a Digimon with [Hybrid] or [Ten Warriors] in its traits in play,
//!         suspend 1 of your opponent's Digimon.
//! Inherited: (none)
//! Security: [Security] Add this card to its owner's hand.
//!
//! - `[Main]` (`ActiveAt::Hand`): a board gate — "if you have a Digimon with [Hybrid] or [Ten
//!   Warriors] in its traits in play". [Hybrid] here is the TRAIT STRING (read via `base_traits`,
//!   distinct from `Form::Hybrid`). Q1669: the card can still be used with no such Digimon (it
//!   triggers "when you use an Option" effects), but then NO effect occurs. So the gate is checked at
//!   RUN time (not as a legality `condition`), and when unmet the `[Main]` is a no-op. When met,
//!   suspend 1 opponent Digimon (a labeled pick; no candidate ⇒ no-op).
//! - `[Security]`: `Op::ReturnThisSecurityCard` adds the revealed card to its owner's hand.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt7_101::SUSPEND_PICK;

/// "a Digimon with [Hybrid] or [Ten Warriors] in its traits" — the trait-string check (NOT
/// `Form::Hybrid`).
fn hybrid_or_ten_warriors(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt7_101::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt7_101::TRAIT_EXACT_2.matches(&d)
}

/// "you have a [Hybrid]/[Ten Warriors]-trait Digimon in play" — scan the controller's battle area.
fn has_hybrid_or_tw_in_play(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_digimon() && hybrid_or_ten_warriors(&d))
    })
}

fn thunder_laser(ctx: &Ctx) -> RunResult {
    // Q1669: usable even without the Digimon, but then nothing happens.
    if !has_hybrid_or_tw_in_play(ctx) {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT7-101",
    name: "サンダーレーザー",
    card_type: CardType::Option,
    colors: &[Color::Green],
    play_cost: CardNumber::new(1),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to its owner's hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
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
                "[Main] If you have a Digimon with [Hybrid] or [Ten Warriors] in its traits in play, suspend 1 of your opponent's Digimon.",
                "【メイン】特徴に「ハイブリッド体」か「十闘士」を持つ自分のデジモンがいるとき、相手のデジモン1体をレストさせる。",
                "【主要】場上存在我方擁有「混合體」或「十鬥士」特徵的數碼寶貝時，使對方1隻數碼寶貝休息。",
                "【主要】当我方场上存在拥有“混合体”或“十斗士”特征的数码宝贝时，将对方的1只数码宝贝转换为休息状态。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| thunder_laser(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A green Digimon with the [Ten Warriors] trait — satisfies §4-22 (green) AND the gate.
    static TW: CardDef = CardDef {
        number: "T-TW",
        name: "Tenmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::TEN_WARRIORS],
        ..CardDef::EMPTY
    };
    // A plain green Digimon — satisfies §4-22 (green) but NOT the [Hybrid]/[Ten Warriors] gate.
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [Main] with a [Ten Warriors] Digimon in play: suspend 1 opponent Digimon.
    #[test]
    fn main_suspends_with_ten_warriors_in_play() {
        let reg = Registry::new(vec![&CARD, &TW, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-101".into()];
        g.players[0].battle.push(inst(1, &["T-TW"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended
        );
    }

    // Q1669: with only a plain (non-[Hybrid]/[Ten Warriors]) Digimon, the card is still usable but
    // the [Main] does nothing (the foe stays unsuspended).
    #[test]
    fn main_no_effect_without_hybrid_or_tw() {
        let reg = Registry::new(vec![&CARD, &PLAIN, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT7-101".into()];
        g.players[0].battle.push(inst(1, &["T-PLN"]));
        g.players[1].battle.push(inst(10, &["T-FOE"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::UseOption {
            player: 0,
            hand_idx: 0,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![10]));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .unwrap()
                .suspended,
            "no effect"
        );
    }

    // [Security]: the revealed card returns to its owner's hand.
    #[test]
    fn security_returns_to_hand() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-FOE"]));
        g.players[0].security = vec!["BT7-101".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(e.committed().players[0].hand.iter().any(|x| x == "BT7-101"));
    }
}
