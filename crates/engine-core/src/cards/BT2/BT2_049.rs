//! BT2-049 Puppetmon（ピノッキモン） — Green Digimon, Lv.6, DP 10000, play cost 11, Mega, [Puppet], Virus.
//! Digivolve: Green Lv.5: Cost 3.
//! Effect: [On Play] Suspend 1 of your opponent's Digimon. During your opponent's next unsuspend
//!         phase, none of your opponent's Digimon can unsuspend.
//!         [When Attacking] Gain 1 memory.
//! Inherited: (none)
//! Security: (none)
//! The whole-side lock applies only during the next unsuspend phase (Q1019–1021).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_049::SUSPEND_PICK;

fn on_play(ctx: &Ctx) -> RunResult {
    if let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)? {
        return Ok(Outcome::then_sequence(
            vec![Op::Suspend { iid }],
            |ctx, _| lock_opponents(ctx),
        ));
    }
    lock_opponents(ctx)
}

fn lock_opponents(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::SetNextUnsuspendPhaseLock {
        max_dp: None,
        digimon_only: true,
        player: 1 - ctx.controller,
    }]))
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-049",
    name: "ピノッキモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(10000),
    play_cost: CardNumber::new(11),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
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
    }],
    traits: &[crate::TypeTrait::PUPPET],
    effect_texts: &[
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
                "[When Attacking] Gain 1 memory.",
                "【アタック時】メモリーを+1する。",
                "【攻擊時】記憶體+1。",
                "【攻击时】内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Suspend 1 of your opponent's Digimon. During your opponent's next unsuspend phase, none of your opponent's Digimon can unsuspend.",
                "【登場時】相手のデジモン1体をレストさせる。次の相手のアクティブフェイズでは、相手のデジモン全てはアクティブにならない。",
                "【登場時】使對方1隻數碼寶貝休息。在下一個對方活動階段時，對方全體數碼寶貝無法為活動狀態。",
                "【登场时】将对方的1只数码宝贝转换为休息状态。下个对方的激活阶段中，对方无法将任何数码宝贝转换为活跃状态。",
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

    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: suspend a chosen foe, then lock ALL of the opponent's Digimon from unsuspending —
    // the lock survives the handover into the opponent's unsuspend phase.
    #[test]
    fn on_play_suspends_and_locks_all_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 11;
        g.next_iid = 10;
        g.players[0].hand = vec!["BT2-049".into()]; // played → fires [On Play]
        g.players[0].security = vec!["T-FOE".into()];
        g.players[1].battle = vec![inst(2, &["T-FOE"]), inst(3, &["T-FOE"])];
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // suspend foe iid 2
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .is_some_and(|i| i.suspended)
        );
        assert_eq!(
            player_view(c, 0, &reg)
                .expect("board query settles")
                .field_effects
                .len(),
            1
        );
        assert!(
            !crate::state::restriction_active(c, &reg, 2, Restriction::Unsuspend),
            "effects can unsuspend outside the named phase"
        );
        // Hand to the opponent: their unsuspend phase can't unsuspend the suspended foe.
        let mut r = e.act(Action::Pass);
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("foe")
                .suspended,
            "the lock held through the opponent's unsuspend phase"
        );
    }

    // [When Attacking]: gain 1 memory.
    #[test]
    fn when_attacking_gains_memory() {
        let reg = Registry::new(vec![&CARD, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.next_iid = 10;
        g.players[0].battle.push(inst(1, &["BT2-049"]));
        g.players[1].security = vec!["T-FOE".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(c.memory >= 1, "[When Attacking] gained 1 memory");
    }
}
