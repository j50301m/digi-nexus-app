//! BT8-044 Azulongmon（チンロンモン） — Yellow/Blue Digimon, Lv.6, DP 11000, play cost 12, Mega,
//! [Holy Dragon]/[Four Great Dragons]/[Four Sovereigns], Data.
//! Digivolve: Yellow/Blue Lv.5: Cost 3.
//! Effect: [When Attacking] You may trash the top card of your security stack to gain 2 memory.
//!         [Your Turn][Once Per Turn] When one of your other Digimon digivolves, you may unsuspend
//!           it.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1732, §15-7, §8-1-2-1.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_044::TRASH_SEC_GATE;
use crate::decision::prompt::catalog::bt8_044::UNSUSPEND_GATE;

const WHEN_ATTACKING_TRASH_SECURITY_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let has_security = ctx.game.security_len(ctx.controller) > 0;
        if !has_security {
            return false;
        }

        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&TRASH_SEC_GATE),
        payment: CostPlan::One(CostPart::TrashSecurityTop {
            opponent: false,
            count: 1,
        }),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::GainMemory {
                player: ctx.controller,
                delta: 2,
            }]))
        }),
    }),
};

fn on_other_digivolve_unsuspend(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn] only
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Digivolved { iid: dv, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "one of your OTHER Digimon" — Q1732: NOT this Digimon itself (even when YOU digivolve a
    // suspended Digimon INTO Azulongmon, `dv == me` and this box does not fire).
    if dv == me {
        return Ok(Outcome::Nothing);
    }
    // Single optional "you may unsuspend it": labeled yes/no gate, then unsuspend the digivolved one.
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: dv }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-044",
    name: "チンロンモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow, Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    // oracle: "YellowBlue 3 from Lv.5" — a Lv.5 source of EITHER colour (§8-1-2-1 OR).
    digivolve: &[
        DigivolveReq {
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
        },
        DigivolveReq {
            colors: &[Color::Blue],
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
        },
    ],
    traits: &[
        crate::TypeTrait::HOLY_DRAGON,
        crate::TypeTrait::FOUR_GREAT_DRAGONS,
        crate::TypeTrait::FOUR_SOVEREIGNS,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] You may trash the top card of your security stack to gain 2 memory.",
                "【アタック時】自分のセキュリティを上から1枚破棄することで、メモリー+2。",
                "【攻擊時】從我方安全區最上面廢除1張卡片，記憶體+2。",
                "【攻击时】可丢弃我方安防区最上方的1张卡牌，并使内存值+2。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When one of your other Digimon digivolves, you may unsuspend it.",
                "【自分のターン】[ターンに1回]他の自分のデジモンが進化したとき、そのデジモンをアクティブにできる。",
                "【我方回合】［每回合1次］我方其他的數碼寶貝進化時，該數碼寶貝可置為活動狀態。",
                "【我方的回合】[每回合1次]当我方的其它数码宝贝进化时，可以将该数码宝贝转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &WHEN_ATTACKING_TRASH_SECURITY_STAGES,
            },
        ),
        Effect::new(
            When::WhenYouDigivolve,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_other_digivolve_unsuspend(ctx),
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
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE5: CardDef = CardDef {
        number: "T-B5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A Lv.4 → Lv.5 (yellow) base + the Lv.5 to digivolve onto it (the OTHER-Digimon digivolve probe).
    static BASE3: CardDef = CardDef {
        number: "T-B3",
        name: "Base3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV4: CardDef = CardDef {
        number: "T-L4",
        name: "Lv4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        digivolve: &[DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        }],
        ..CardDef::EMPTY
    };
    // A Lv.6 to DIGIVOLVE Azulongmon's base into (for the Q1732 self-exclusion test it is Azulongmon).

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Attacking]: yes → trash own security top, gain 2 memory.
    #[test]
    fn when_attacking_trashes_security_for_two_memory() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-044"], false)); // attacker
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
        ];
        g.players[1].security = vec![SecCard::down("T-FILL".into())]; // 1 → checked, no battle
        let start = crate::memory_from(&g, 0);
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        // The [When Attacking] gate.
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(TRASH_SEC_GATE.text().clone())
        );
        r = e.answer_choice(Answer::Bool(true));
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false)); // any other prompt: decline
        }
        let c = e.committed();
        assert_eq!(c.players[0].security.len(), 1, "own security top trashed");
        assert_eq!(crate::memory_from(c, 0) - start, 2, "gained 2 memory");
    }

    // [When Attacking] with an EMPTY security stack: the gate is not offered (cost unpayable).
    #[test]
    fn when_attacking_no_gate_with_empty_security() {
        let reg = Registry::new(vec![&CARD, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-044"], false));
        g.players[0].security = vec![]; // empty → no cost to pay
        g.players[1].security = vec![SecCard::down("T-FILL".into())];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle,
            "no gate offered with an empty security stack"
        );
        assert_eq!(crate::memory_from(e.committed(), 0), 0, "no memory gained");
    }

    // [Your Turn][OPT]: digivolving ANOTHER of your Digimon → you may unsuspend that (suspended) one.
    #[test]
    fn other_digivolve_unsuspends_it() {
        let reg = Registry::new(vec![&CARD, &BASE3, &LV4, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT8-044"], false)); // Azulongmon
        g.players[0].battle.push(inst(2, &["T-B3"], true)); // a suspended yellow Lv.3 base (OTHER)
        g.players[0].hand = vec!["T-L4".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        // Digivolve the OTHER Digimon (iid 2) into the Lv.4 (cost 2) → Azulongmon's box fires.
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 2,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        assert_eq!(
            e.decision().and_then(|d| d.prompt.label.clone()),
            Some(UNSUSPEND_GATE.text().clone())
        );
        r = e.answer_choice(Answer::Bool(true));
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .unwrap()
                .suspended,
            "the just-digivolved OTHER Digimon was unsuspended"
        );
    }

    // Q1732: digivolving a SUSPENDED Digimon INTO Azulongmon itself does NOT trigger the box (it is
    // not "your OTHER Digimon").
    #[test]
    fn digivolving_into_self_does_not_fire_q1732() {
        // A Lv.5 base under nothing → digivolve Azulongmon (the CARD) onto it; the digivolved
        // instance IS Azulongmon, so `dv == self` and the box is excluded.
        let reg = Registry::new(vec![&CARD, &BASE5, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-B5"], true)); // a suspended yellow/blue Lv.5 base
        g.players[0].hand = vec!["BT8-044".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        // Digivolve Azulongmon onto the suspended base (cost 3). The box keys on "OTHER", and the
        // digivolved instance is Azulongmon itself → no unsuspend prompt.
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1
            }),
            StepResult::Idle,
            "digivolving INTO Azulongmon does not fire its own [Your Turn] box (Q1732)"
        );
        assert!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .unwrap()
                .suspended,
            "the Digimon stays suspended — the box did not unsuspend self (Q1732)"
        );
    }
}
