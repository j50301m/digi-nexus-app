//! BT2-036 Gatomon（テイルモン） — Yellow Digimon, Lv.4, DP 3000, play cost 5, Champion, [Holy Beast], Vaccine.
//! Digivolve: Yellow Lv.3: Cost 2.
//! Effect: [On Play] If you have a purple Digimon in play, 1 of your opponent's Digimon gets
//!         -4000 DP for the turn.
//!         [Your Turn] When one of your other Digimon is deleted, this Digimon gets +3000 DP
//!         for the turn.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_036::DEBUFF_PICK;

fn on_play_debuff(ctx: &Ctx) -> RunResult {
    // "If you have a purple Digimon in play" — any friendly purple field Digimon.
    if ctx
        .all_digimons(Filter::your_digimon().color(Color::Purple))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEBUFF_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -4000,
        duration: Duration::ThisTurn,
    }]))
}

fn when_other_deleted_buff_self(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // [Your Turn] AND the deleted Digimon was YOURS and is not THIS card ("one of your OTHER").
    if ctx.game.turn() != ctx.controller
        || !ctx.event.deletions().iter().any(|m| {
            m.owner == ctx.controller
                && ctx.self_iid.clone() != Some(m.iid.clone())
                && m.facts.as_ref().is_some_and(|f| f.is_digimon)
        })
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: me,
        delta: 3000,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-036",
    name: "テイルモン",
    card_type: CardType::Digimon,
    form: Form::Champion,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(4),
    dp: CardNumber::new(3000),
    play_cost: CardNumber::new(5),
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
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Your Turn]",
                "【自分のターン】",
                "【我方回合】",
                "【我方的回合】",
            )),
            text: PromptText::new(
                "[Your Turn] When one of your other Digimon is deleted, this Digimon gets +3000 DP for the turn.",
                "【自分のターン】他の自分のデジモンが消滅したとき、このターンの間、このデジモンのDPを+3000する。",
                "【我方回合】我方其他數碼寶貝消滅時，在這個回合，此數碼寶貝的DP值+3000。",
                "【我方的回合】当我方的其它数码宝贝被消灭时，本回合中，此数码宝贝的DP+3000。",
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
                "[On Play] If you have a purple Digimon in play, 1 of your opponent's Digimon gets -4000 DP for the turn.",
                "【登場時】紫の自分のデジモンがいるとき、このターンの間、相手のデジモン1体のDPを-4000する。",
                "【登場時】場上存在我方紫色數碼寶貝時，在這個回合，對方1隻數碼寶貝的DP值-4000。",
                "【登场时】当我方的场上存在紫色数码宝贝时，本回合中，对方1只数码宝贝的DP-4000。",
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
                run: |ctx| on_play_debuff(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_other_deleted_buff_self(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE: CardDef = CardDef {
        number: "T-PUR",
        name: "Purplemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static SMALL: CardDef = CardDef {
        number: "T-SML",
        name: "Smallmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BIG: CardDef = CardDef {
        number: "T-BIG",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [On Play] with a purple Digimon in play debuffs a chosen opponent by -4000.
    #[test]
    fn on_play_debuffs_with_purple_digimon() {
        let reg = Registry::new(vec![&CARD, &PURPLE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].battle.push(stack_of(2, &["T-PUR"], false)); // purple in play
        g.players[0].hand = vec!["BT2-036".into()];
        g.players[1].battle.push(stack_of(3, &["T-OPP"], false)); // 5000 to debuff
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 3),
            1000,
            "5000 − 4000 = 1000"
        );
    }

    #[test]
    fn on_play_no_debuff_without_purple() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 5;
        g.players[0].hand = vec!["BT2-036".into()];
        g.players[1].battle.push(stack_of(3, &["T-OPP"], false));
        let mut e = Engine::new(g, &reg);
        // No purple → the gate fails → no pick → the play resolves straight to Idle.
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 3),
            5000,
            "unchanged"
        );
    }

    // [Your Turn] when another of YOUR Digimon dies, Gatomon gets +3000. Gatomon (3000) is on the
    // field; a friendly attacker (2000) attacks a suspended 5000 and dies → Gatomon → 6000.
    #[test]
    fn other_digimon_deleted_buffs_self() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT2-036"], false)); // Gatomon
        g.players[0].battle.push(stack_of(2, &["T-SML"], false)); // 2000 attacker (will die)
        g.players[1].battle.push(stack_of(3, &["T-BIG"], true)); // 5000 suspended
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            6000,
            "3000 + 3000"
        );
    }

    #[test]
    fn opponent_deletion_does_not_buff_self() {
        let reg = Registry::new(vec![&CARD, &SMALL, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0].battle.push(stack_of(1, &["BT2-036"], false)); // Gatomon
        g.players[0].battle.push(stack_of(2, &["T-BIG"], false)); // 5000 attacker
        g.players[1].battle.push(stack_of(3, &["T-SML"], true)); // 2000 suspended (will die)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 1),
            3000,
            "opponent died → no buff"
        );
    }
}
