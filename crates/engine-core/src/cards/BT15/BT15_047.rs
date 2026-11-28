//! BT15-047 Kabuterimon（カブテリモン） — Digimon / Green / Lv.4 / DP 5000 / play 5 / digivolve Green 2 from Lv.3
//!   / Champion / Vaccine
//! Traits: Insectoid
//! [Effect]
//!   [All Turns] While this Digimon is suspended, it isn't affected by the effects of your
//!     opponent's Digimon.
//! [Inherited Effect]
//!   [All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, gain 1
//!     memory.
//! [Security] (none)
//! Q&A: Q2525 — once suspended it's immediately no longer affected by opponent effects, so an
//!   opponent "can't unsuspend" lock is negated and it can unsuspend. Q2526 — [Security] effects on
//!   the opponent's Security Digimon are Digimon effects, so they too are blocked while suspended.

use crate::cards::prelude::*;

/// `[All Turns]` while THIS Digimon is suspended → immune to opponent Digimon effects (Q2525/Q2526).
/// Reads only the static `suspended` flag, so it can't recurse → `DpAndKeyword`.
fn while_suspended_immune_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

/// Inherited `[All Turns][Once Per Turn]`: this Digimon won a battle (deleted the opponent's
/// battling Digimon) → +1 memory. `When::WhenWinningBattle` self-scopes to the surviving winner.
fn inherited_battle_win_memory(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-047",
    name: "カブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[DigivolveReq {
        colors: &[Color::Green],
        level: Some(3),
        cost: 2,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::INSECTOID],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】［ターンに1回］",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon deletes an opponent's Digimon in battle, gain 1 memory.",
            "【お互いのターン】［ターンに1回］このデジモンがバトルで相手のデジモンを消滅させたとき、メモリー+1。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，記憶體+1。",
            "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，内存值+1。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_battle_win_memory(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_suspended_immune_condition,
            grants: &[Modifier::Immune(Immunity::OpponentDigimonEffects)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [All Turns]: immune to opponent Digimon effects ONLY while suspended.
    #[test]
    fn immune_only_while_suspended() {
        let reg = Registry::new(vec![&CARD, &LV3]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0]
            .battle
            .push(inst(1, &["T-LV3", "BT15-047"], false)); // unsuspended
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, false);
        let unsusp = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !unsusp.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "unsuspended → not immune"
        );
        g.players[0].battle[0].suspended = true;
        crate::persistent_test_support::assert_removal_immunity(&g, &reg, 1, false, true);
        let susp = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            susp.contains(&Modifier::Immune(Immunity::OpponentDigimonEffects)),
            "suspended → immune to opponent Digimon effects"
        );
    }

    static CARRIER: CardDef = CardDef {
        number: "T-CARRY",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // Inherited [All Turns][Once Per Turn]: the carrier deletes an opponent's Digimon in battle
    // (7000 beats 3000) → its buried Kabuterimon grants the controller 1 memory.
    #[test]
    fn inherited_battle_win_gains_one_memory() {
        let reg = Registry::new(vec![&CARD, &LV3, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        // Kabuterimon sits UNDER the attacker, so only its inherited box is live.
        g.players[0]
            .battle
            .push(inst(1, &["BT15-047", "T-CARRY"], false));
        g.players[1].battle.push(inst(10, &["T-LV3"], true));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the 3000 defender lost the battle"
        );
        assert_eq!(c.memory, 3, "inherited box gained p0 1 memory");
    }

    // The same board without the battle win: an attack the carrier LOSES leaves memory alone
    // (the box is keyed on deleting the opponent's Digimon, not on attacking).
    #[test]
    fn inherited_silent_when_the_carrier_loses() {
        let reg = Registry::new(vec![&CARD, &LV3, &CARRIER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 2;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["BT15-047", "T-LV3"], false)); // 3000 attacker
        g.players[1].battle.push(inst(10, &["T-CARRY"], true)); // 7000 defender
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the 3000 attacker lost the battle"
        );
        assert_eq!(c.memory, 2, "no battle win → no memory");
    }
}
