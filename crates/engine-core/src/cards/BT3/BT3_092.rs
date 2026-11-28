//! BT3-092 MaloMyotismon（ベリアルヴァンデモン） — Purple Digimon, Lv.6, DP 12000, play cost 13, Mega, [Demon Lord], Virus.
//! Digivolve: Purple Lv.5: Cost 5.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives
//!           the battle, it performs any security checks it normally would.)
//!         [All Turns] When another Digimon is deleted, gain 1 memory for each Digimon deleted.
//! Inherited: (none)
//! Security: (none)
//!
//! References: §16-7, §4-3-1.

use crate::cards::prelude::*;

fn when_other_deleted_gain_memory(ctx: &Ctx) -> RunResult {
    if ctx.self_iid.clone().is_none() {
        return Ok(Outcome::Nothing);
    }
    if !ctx.event.deletions().iter().any(|m| {
        ctx.self_iid.clone() != Some(m.iid.clone())
            && m.facts.as_ref().is_some_and(|f| f.is_digimon)
    }) {
        return Ok(Outcome::Nothing);
    }

    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-092",
    name: "ベリアルヴァンデモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(5),
        cost: 5,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::DEMON_LORD],
    properties: &[Property::Piercing],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns]",
            "【お互いのターン】",
            "【雙方回合】",
            "【双方的回合】",
        )),
        text: PromptText::new(
            "[All Turns] When another Digimon is deleted, gain 1 memory for each Digimon deleted.",
            "【お互いのターン】他の自分のデジモンか、相手のデジモンが消滅したとき、消滅したデジモン1体ごとに、メモリーを+1する。",
            "【雙方回合】我方其他的數碼寶貝，或對方的數碼寶貝消滅時，每消滅1隻數碼寶貝，記憶體+1。",
            "【双方的回合】我方的其它数码宝贝或对方的数码宝贝被消灭时，每有1只被消灭的数码宝贝，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::OnAnyDeletion,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_other_deleted_gain_memory(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // The Lv.5 purple base MaloMyotismon digivolves from.
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static ATK: CardDef = CardDef {
        number: "T-ATK",
        name: "Atkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [All Turns]: when ANOTHER Digimon (here an opponent's) is deleted, MaloMyotismon's controller
    // gains 1 memory. A friendly 7000 attacks a suspended 2000 → the 2000 dies → +1 memory.
    #[test]
    fn another_digimon_deleted_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &BASE, &ATK, &WEAK]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT3-092"], false)); // MaloMyotismon (observer)
        g.players[0].battle.push(inst(2, &["T-ATK"], false)); // 7000 attacker
        g.players[1].battle.push(inst(3, &["T-WEAK"], true)); // 2000 suspended (dies)
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(3),
            }),
            StepResult::Idle
        );
        assert_eq!(
            e.committed().memory,
            1,
            "+1 memory when another Digimon is deleted"
        );
    }

    // The deletion of THIS very instance (self) does NOT pay out — "another Digimon". MaloMyotismon
    // (the observer) attacks a bigger suspended Digimon and is itself deleted by the battle; its own
    // death must not gain memory.
    #[test]
    fn self_deletion_gains_nothing() {
        let reg = Registry::new(vec![&CARD, &BASE, &ATK, &WEAK]);
        let mut g = Game::new();
        g.turn = 0; // MaloMyotismon's controller's turn
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0;
        g.players[0].battle.push(inst(1, &["BT3-092"], false)); // 12000 attacker (the observer)
        // A suspended opponent buffed above 12000 so MaloMyotismon LOSES and is deleted.
        let mut big = inst(2, &["T-ATK"], true);
        big.buffs_mut().push(Buff::rule(
            BuffKind::Dp(20000),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(big);
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(2),
            }),
            StepResult::Idle
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "MaloMyotismon deleted"
        );
        assert_eq!(
            c.memory, 0,
            "self deletion is not 'another Digimon' → no memory"
        );
    }
}
