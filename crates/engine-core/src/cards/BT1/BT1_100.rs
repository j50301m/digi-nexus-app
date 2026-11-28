//! BT1-100 Grace Cross Freezer（グレイスクロスフリーザー） — Blue Option, play cost 4.
//! Effect: [Main] Until the end of your opponent's next turn, their Digimon with no digivolution
//!         cards can't attack.
//! Inherited: (none)
//! Security: [Security] Your opponent's Digimon with no digivolution cards can't attack for the
//!           turn.

use crate::cards::prelude::*;

// "Their Digimon with no digivolution cards can't attack" is a continuous whole-side processing
// with a live qualification (§15-11-2-2): a Digimon entering later without digivolution cards is
// covered, and one that gains a digivolution card can attack again (Q965). So it is an aura read
// on every check, not a buff on the Digimon present now.
fn freeze_no_digivolution(ctx: &Ctx, duration: Duration) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: None,
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: Some(Restriction::Attack),
        max_digivolution_cards: Some(0),
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration,
        immunity: None,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT1-100",
    name: "グレイスクロスフリーザー",
    card_type: CardType::Option,
    colors: &[Color::Blue],
    play_cost: CardNumber::new(4),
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
                "[Main] Until the end of your opponent's next turn, their Digimon with no digivolution cards can't attack.",
                "【メイン】次の相手のターン終了時まで、相手は進化元を持たないデジモンではアタックできない。",
                "【主要】在下一個對方回合結束前，對方未持有進化元卡的數碼寶貝無法攻擊。",
                "【主要】直到下个对方的回合结束时为止，对方没有进化源的数码宝贝无法进行攻击。",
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
                "[Security] Your opponent's Digimon with no digivolution cards can't attack for the turn.",
                "【セキュリティ】このターンの間、相手は進化元を持たないデジモンではアタックできない。",
                "【安全區】此回合內，對方未持有進化元的數碼寶貝無法攻擊。",
                "【安防】本回合中，对方没有进化源的数码宝贝无法进行攻击。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| freeze_no_digivolution(ctx, Duration::UntilEndOfOpponentsNextTurn),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| freeze_no_digivolution(ctx, Duration::ThisTurn),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BDIGI: CardDef = CardDef {
        number: "T-BDG",
        name: "Bluemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BARE: CardDef = CardDef {
        number: "T-BARE",
        name: "Baremon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn main_restricts_only_no_digivolution_digimon() {
        let reg = Registry::new(vec![&CARD, &BDIGI, &BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].hand = vec!["BT1-100".into()];
        g.players[0].battle.push(stack_of(1, &["T-BDG"]));
        g.players[1].battle.push(stack_of(10, &["T-BARE"])); // no under-cards ⇒ restricted
        g.players[1]
            .battle
            .push(stack_of(11, &["T-BARE", "T-BARE"])); // has 1 ⇒ unaffected
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(crate::restriction_active(c, &reg, 10, Restriction::Attack));
        assert!(!crate::restriction_active(c, &reg, 11, Restriction::Attack));
        // §15-11-2-2 / Q965: the qualification is read live — a bare Digimon entering later is
        // covered, one with a digivolution card (gained later or entering with one) is not.
        let mut later = c.clone();
        later.players[1].battle.push(stack_of(60, &["T-BARE"]));
        later.players[1]
            .battle
            .push(stack_of(61, &["T-BARE", "T-BARE"]));
        assert!(crate::restriction_active(
            &later,
            &reg,
            60,
            Restriction::Attack
        ));
        assert!(!crate::restriction_active(
            &later,
            &reg,
            61,
            Restriction::Attack
        ));
    }

    // box1 [Security]: revealed off an attack on p1, "your opponent" reads as the ATTACKER
    // (p0) — p0's own no-digivolution-card Digimon gets restricted for the turn.
    #[test]
    fn security_restricts_the_attacking_sides_bare_digimon() {
        let reg = Registry::new(vec![&CARD, &BDIGI, &BARE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 4;
        g.players[0].battle.push(stack_of(1, &["T-BDG"])); // the attacker
        g.players[0].battle.push(stack_of(2, &["T-BARE"])); // p0's own bare — the target
        g.players[1].security = vec!["BT1-100".into()];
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
        assert!(
            crate::restriction_active(c, &reg, 2, Restriction::Attack),
            "restricted for the turn"
        );
    }
}
