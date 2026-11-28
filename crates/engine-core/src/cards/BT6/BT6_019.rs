//! BT6-019 Gabumon（ガブモン） — Blue Digimon, Lv.3, DP 2000, play cost 3, Rookie, [Reptile], Data.
//! Digivolve: Blue Lv.2: Cost 0.
//! Effect: [All Turns][Once Per Turn] When you play a Tamer with [Matt Ishida] in its name, gain 1
//!         memory.
//! Inherited: [When Attacking][Once Per Turn] If this Digimon is [Gabumon - Bond of Friendship], you
//!            may unsuspend it.
//! Security: (none)
//!
//! - effect[1] inherited `[When Attacking]`: if the CARRYING instance's top is named "Gabumon -
//!   Bond of Friendship" (alias-aware), a labeled yes/no to unsuspend the carrier (the printed "you
//!   may"). `[Once Per Turn]`.
//!
//! References: Q1412.

use crate::card_query::catalog::bt6_019 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt6_019::UNSUSPEND_GATE;

fn on_matt_tamer_played_trigger(ctx: &Ctx) -> bool {
    ctx.event.tamer_plays().any(|play| {
        let &CardPlayFacts {
            player, ref iid, ..
        } = play.receipt();
        if player != ctx.controller {
            return false; // "when YOU play a Tamer"
        }
        if !top_card_def(ctx.game, ctx.registry, iid)
            .is_some_and(|d| d.matches_name(&query::NAME_CONTAINS_1))
        {
            return false;
        }
        true
    })
}

fn on_matt_tamer_played(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

fn inherited_may_unsuspend(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If this Digimon is [Gabumon - Bond of Friendship]" — the carrier's top card name.
    if !top_card_def(ctx.game, ctx.registry, &me)
        .is_some_and(|d| d.matches_name(&query::NAME_EXACT_2))
    {
        return Ok(Outcome::Nothing);
    }
    if !ctx.activation_gate(&UNSUSPEND_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::Unsuspend { iid: me }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT6-019",
    name: "ガブモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(2),
        cost: 0,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::REPTILE],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] If this Digimon is [Gabumon - Bond of Friendship], you may unsuspend it.",
                "【アタック時】［ターンに1回］このデジモンが「ガブモン-友情の絆-」のとき、このデジモンをアクティブにできる。",
                "【攻擊時】［每回合1次］此數碼寶貝在「加布獸-友情的羈絆-」時，此數碼寶貝可置為活動狀態。",
                "【攻击时】[每回合1次]当此数码宝贝为“加布兽 -友情之纽带-”时，可以将此数码宝贝转换为活跃状态。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns][Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns][Once Per Turn] When you play a Tamer with [Matt Ishida] in its name, gain 1 memory.",
                "【お互いのターン】［ターンに1回］名称に「石田ヤマト」を含む自分のテイマーが登場したとき、メモリーを+1する。",
                "【雙方回合】［每回合1次］我方名稱包含「石田大和」的馴獸師登場時，記憶體+1。",
                "【双方的回合】[每回合1次]当我方名称中包含“石田大和”的驯兽师登场时，内存值+1。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: Some(EffectCondition::AtTrigger(on_matt_tamer_played_trigger)),
                run: |ctx| on_matt_tamer_played(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_may_unsuspend(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static MATT: CardDef = CardDef {
        number: "T-MATT",
        name: "石田ヤマト",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A Lv.7 "Gabumon - Bond of Friendship" top for the inherited box.
    static BOND: CardDef = CardDef {
        number: "T-BOND",
        name: "ガブモン-友情の絆-",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(14),
        ..CardDef::EMPTY
    };
    static VICT: CardDef = CardDef {
        number: "T-VICT",
        name: "Victimon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }
    fn memory_p0(g: &Game) -> i32 {
        crate::memory_from(g, 0)
    }

    #[test]
    fn gains_memory_when_you_play_matt() {
        let reg = Registry::new(vec![&CARD, &MATT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Deep on p0's side so paying the 2-cost Tamer (and gaining 1) never flips the turn — the
        // BT4-084 pattern; the +1 is isolated by the no-Gabumon control below.
        g.memory = 10;
        g.next_iid = 10; // bump past the pre-placed Gabumon (iid 1) so the played Tamer gets a fresh iid
        g.players[0].battle.push(stack_of(1, &["BT6-019"], false));
        g.players[0].hand = vec!["T-MATT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        let with = memory_p0(e.committed());

        let reg2 = Registry::new(vec![&CARD, &MATT]);
        let mut g2 = Game::new();
        g2.turn = 0;
        g2.phase = Phase::Main;
        g2.turn_count = 1;
        g2.memory = 10;
        g2.players[0].hand = vec!["T-MATT".into()];
        let mut e2 = Engine::new(g2, &reg2);
        assert_eq!(
            e2.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            with,
            memory_p0(e2.committed()) + 1,
            "Matt play gains +1 with Gabumon out"
        );
    }

    #[test]
    fn inherited_may_unsuspend_when_bond_top() {
        let reg = Registry::new(vec![&CARD, &BOND, &VICT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // Attacker = Bond of Friendship over Gabumon; a suspended target to attack.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT6-019", "T-BOND"], false));
        g.players[1].battle.push(stack_of(10, &["T-VICT"], true));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            }),
            StepResult::AwaitDecision
        );
        let d = e.decision().expect("the unsuspend yes/no");
        assert!(matches!(d.kind, DecisionKind::YesNo));
        assert_eq!(e.answer_choice(Answer::Bool(true)), StepResult::Idle);
        let atk = e.committed().players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker survives");
        assert!(!atk.suspended, "unsuspended via the inherited box");
    }
}
