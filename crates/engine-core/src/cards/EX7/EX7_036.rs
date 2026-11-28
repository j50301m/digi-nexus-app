//! EX7-036 Zephagamon（ゼファーガモン） — Green Digimon, Lv.6, DP 12000, play cost 12, Mega, Data,
//!   [Magic Knight]/[Vortex Warriors]/[LIBERATOR].
//! Digivolve: Green Lv.5: Cost 4.
//! [Effect]
//!   ＜Security A. +1＞
//!   ＜Vortex＞ (At the end of your turn, this Digimon may attack an opponent's Digimon. With this
//!     effect, it can attack the turn it was played.)
//!   [When Digivolving] [When Attacking] Suspend 1 Digimon. If this effect suspended your Digimon,
//!     return 1 of your opponent's suspended Digimon to the bottom of the deck.
//!   (Rule) Trait: Has [Bird Dragon] Type.
//! [Inherited] (none)
//! [Security] (none)
//!
//! References: §1-3-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_036::RETURN_PICK;
use crate::decision::prompt::catalog::ex7_036::SUSPEND_PICK;

/// `[When Digivolving]`/`[When Attacking]`: suspend 1 Digimon (either side); if it suspended YOUR
/// Digimon, return 1 of the opponent's suspended Digimon to the deck bottom.
fn suspend_then_return(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::any_digimon(), false, &SUSPEND_PICK)? else {
        return Ok(Outcome::Nothing);
    };
    let yours = effect_suspends_your_digimon(ctx, target.clone());
    Ok(Outcome::then_sequence(
        vec![Op::Suspend { iid: target }],
        move |ctx, applied| {
            if !yours || !applied.took_effect(0) {
                return Ok(Outcome::Nothing);
            }
            Ok(
                match ctx.pick_digimon_prompt(
                    Filter::opponent_digimon().suspended(true),
                    false,
                    &RETURN_PICK,
                )? {
                    Some(ret) => Outcome::Sequence(vec![Op::ReturnToDeckBottom {
                        iid: ret,
                        top: false,
                    }]),
                    None => Outcome::Nothing,
                },
            )
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "EX7-036",
    name: "ゼファーガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::MAGIC_KNIGHT,
        crate::TypeTrait::VORTEX_WARRIORS,
        crate::TypeTrait::LIBERATOR,
    ],
    rule_traits: &["鳥竜型"],
    properties: &[Property::SecurityAttack(1), Property::Vortex],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving] [When Attacking]",
            "【進化時】【アタック時】",
            "【進化時】【攻擊時】",
            "【进化时】【攻击时】",
        )),
        text: PromptText::new(
            "[When Digivolving] [When Attacking] Suspend 1 Digimon. If this effect suspended your Digimon, return 1 of your opponent's suspended Digimon to the bottom of the deck.",
            "【進化時】【アタック時】デジモン1体をレストさせる。この効果で自分のデジモンがレストしたなら、レスト状態の相手のデジモン1体をデッキの下に戻す。",
            "【進化時】【攻擊時】使1隻數碼寶貝休息。若我方數碼寶貝因此效果休息，將對方1隻休息狀態的數碼寶貝放回卡組下面。",
            "【进化时】【攻击时】将1只数码宝贝转换为休息状态。若通过此效果将我方的数码宝贝转换为休息状态，则将对方1只休息状态的数码宝贝放回到其卡组最下方。",
        ),
    }],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_return(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| suspend_then_return(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MINE: CardDef = CardDef {
        number: "T-MINE",
        name: "Minemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static NO_SUSPEND: CardDef = CardDef {
        number: "T-NOSUS",
        name: "Nosusmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Restrict(Restriction::Suspend)]
            }),
        }],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // A green Lv.5 to digivolve Zephagamon onto (printed line: Green Lv.5, cost 4).
    static GREEN5: CardDef = CardDef {
        number: "T-G5",
        name: "Green5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: suspending YOUR Digimon returns 1 of the opponent's SUSPENDED Digimon
    // to the bottom of their deck.
    #[test]
    fn suspending_your_digimon_returns_opponent_suspended() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE, &GREEN5]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G5"], false)); // the digivolve host
        g.players[0].battle.push(inst(2, &["T-MINE"], false)); // YOUR unsuspended Digimon
        g.players[1].battle.push(inst(3, &["T-FOE"], true)); // opponent's SUSPENDED Digimon
        g.players[0].hand = vec!["EX7-036".into()];
        g.players[0].deck = vec!["T-MINE".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2]), Answer::Iids(vec![3])],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 2 && i.suspended),
            "your Digimon was suspended by the effect"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 3),
            "the opponent's suspended Digimon left the field"
        );
        assert_eq!(
            c.players[1].deck.first().map(|card| card.as_str()),
            Some("T-FOE"),
            "…to the BOTTOM of their deck (index 0 = bottom, tail = top)"
        );
    }

    // [When Attacking] + REVERT-PROOF gate: suspending the OPPONENT's Digimon triggers no return,
    // so the effect asks exactly ONE question (a second scripted answer would go unspent).
    #[test]
    fn suspending_opponent_returns_nothing() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX7-036"], false));
        g.players[1].battle.push(inst(3, &["T-FOE"], false)); // unsuspended, so suspendable
        g.players[1].battle.push(inst(4, &["T-FOE"], true)); // the attack target
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(4),
            },
            &[Answer::Iids(vec![3])],
        );
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.iid == 3 && i.suspended),
            "the opponent's Digimon was suspended"
        );
        assert!(
            c.players[1].deck.is_empty(),
            "no return when the effect suspended the OPPONENT's Digimon"
        );
    }

    #[test]
    fn a_barred_own_suspend_does_not_offer_a_return() {
        let reg = Registry::new(vec![&CARD, &MINE, &FOE, &NO_SUSPEND, &GREEN5]);
        let mut g = base_game();
        g.memory = 8;
        g.players[0].battle.push(inst(1, &["T-G5"], false));
        g.players[0].battle.push(inst(2, &["T-NOSUS"], false));
        g.players[1].battle.push(inst(3, &["T-FOE"], true));
        g.players[0].hand = vec!["EX7-036".into()];
        g.players[0].deck = vec!["T-MINE".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![2])],
        );
        assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 3));
    }
}
