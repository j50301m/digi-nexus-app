//! BT13-036 Liollmon（レオルモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vaccine, [Holy Beast].
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [Your Turn][Once Per Turn] When a card is removed from your security stack, gain 1 memory.
//! Inherited: [When Attacking][Once per Turn] If there're 6 or fewer total cards in both players'
//!            security stacks, 1 of your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - inherited `[When Attacking][Once per Turn]`: the BT13 Kudamon-line shared box (= BT13-034).
//!
//! References: §13-1-6.

use crate::cards::card_bt13_034::kudamon_inherited_minus2000;
use crate::cards::prelude::*;

fn on_security_removed(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "your security stack" only
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-036",
    name: "レオルモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once per Turn] If there're 6 or fewer total cards in both players' security stacks, 1 of your opponent’s Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]お互いのセキュリティ合計が6枚以下なら、このターンの間、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若雙方安全區卡片合計6張以下，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若双方的安防卡牌合计不多于6张，则本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When a card is removed from your security stack, gain 1 memory.",
                "【自分のターン】[ターンに1回]自分のセキュリティが減ったとき、メモリー+1。",
                "【我方回合】［每回合1次］我方安全區卡片減少時，記憶體+1。",
                "【我方的回合】[每回合1次]当我方的安防卡牌减少时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| kudamon_inherited_minus2000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An attacker whose security check removes a card from p1's (defender's) security — but THAT is
    // the opponent's security, so the trigger should NOT fire. We test our own removal instead.
    static SECDIG: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        // [Main] trash the top card of YOUR OWN security (a removal from your stack).
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop {
                            player: ctx.controller,
                            n: 1,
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

    // [Your Turn] when a card leaves YOUR security, gain 1 memory.
    #[test]
    fn own_security_removal_gains_memory() {
        let reg = Registry::new(vec![&CARD, &SECDIG, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-036"])); // Liollmon top, [Your Turn] reactor live
        g.players[0].battle.push(inst(2, &["T-SEC"])); // its [Main] trashes p0's own security top
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let before = e.committed().memory;
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().memory - before,
            1,
            "gained 1 memory from own security removal"
        );
        assert_eq!(e.committed().players[0].security.len(), 1);
    }

    // Inherited [When Attacking][Once Per Turn] (box #1, the shared BT13-034 Kudamon-line box):
    // total security ≤6 → the attacked opponent gets -2000 DP for the turn.
    #[test]
    fn inherited_minus2000_when_six_or_fewer_security() {
        static TOP36: CardDef = CardDef {
            number: "T-TOP36",
            name: "T-TOP36",
            card_type: CardType::Digimon,
            colors: &[Color::Yellow],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(5),
            ..CardDef::EMPTY
        };
        static OPP36: CardDef = CardDef {
            number: "T-OPP36",
            name: "T-OPP36",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(9),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &TOP36, &OPP36]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-036", "T-TOP36"]));
        let mut opp = inst(9, &["T-OPP36"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // total 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(9),
            },
            &[Answer::Iids(vec![9])],
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            7000,
            "-2000 from 9000"
        );
    }
}
