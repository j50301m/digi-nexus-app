//! EX8-042 MegaKabuterimon（アトラーカブテリモン） — Digimon / Green / Lv.5 / DP 7000 / play cost 7 / Ultimate / Data /
//!   [Insectoid]/[NSp].
//! Digivolve: Green Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] Lv.4 w/[NSp] trait: Cost 3.
//! [Effect]
//!   ＜Fortitude＞
//!   [All Turns] While this Digimon is suspended, it gets +3000 DP.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash
//!     their top security card.
//! [Security] (none)
//!
//! Q&A references: Q3927.

use crate::cards::prelude::*;

/// `[All Turns]` while THIS Digimon is suspended → +3000 DP (static suspended read, recursion-safe).
fn while_suspended_plus_3000_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_instance()
        .is_some_and(|instance| instance.suspended())
}

/// Inherited `[All Turns][Once Per Turn]` `When::WhenWinningBattle`: on a battle where the carrier
/// deleted an opponent's Digimon AND survived, trash the opponent's top security card. The winner is
/// the carrier's controller, so the security to trash is the OTHER player's (`1 - controller`).
fn inherited_battle_win_trash_security(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: 1 - ctx.controller,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX8-042",
    name: "アトラーカブテリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Data,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.4 w/[NSp] trait: Cost 3 (trait-scoped, no colour gate).
        DigivolveReq {
            level: Some(4),
            cost: 3,
            traits: &["NSp"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::INSECTOID, crate::TypeTrait::NSP],
    properties: &[Property::Fortitude],
    effect_texts: &[EffectText {
        passive: &[],
        id: "inherited-1",
        registrations: &[0],
        section: EffectSection::Inherited,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon deletes your opponent's Digimon in battle, trash their top security card.",
            "【お互いのターン】[ターンに1回]このデジモンがバトルで相手のデジモンを消滅させたとき、相手のセキュリティを上から1枚破棄する。",
            "【雙方回合】［每回合1次］此數碼寶貝在對戰中消滅對方的數碼寶貝時，從對方安全區最上面廢除1張卡片。",
            "【双方的回合】[每回合1次]当此数码宝贝通过战斗消灭对方的数码宝贝时，丢弃对方安防区最上方的1张卡牌。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenWinningBattle,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Inherited,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| inherited_battle_win_trash_security(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: while_suspended_plus_3000_condition,
            grants: &[Modifier::Dp(3000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A weak suspended opponent for the inherited battle-win test.
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // An equal-DP target for the double-KO case (carrier must NOT survive → Q3927). MegaKabuterimon
    // suspends itself on attack declaration, so its `[All Turns] while suspended +3000` makes it a
    // 10000-DP battler — the target must be 10000 DP to force a genuine §14-2-1 tie / double KO.
    static EQUAL: CardDef = CardDef {
        number: "T-EQ",
        name: "Equalmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [All Turns]: +3000 DP applies ONLY while this Digimon is suspended.
    #[test]
    fn plus_3000_dp_only_while_suspended() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.players[0].battle.push(inst(1, &["EX8-042"], false));
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            7000,
            "unsuspended = base 7000 DP"
        );
        g.players[0].battle[0].suspended = true;
        assert_eq!(
            crate::effective_dp(&g, &reg, 1),
            10000,
            "suspended = 7000 + 3000"
        );
    }

    // Inherited [All Turns][Once Per Turn]: winning a battle trashes the opponent's top security.
    #[test]
    fn winning_a_battle_trashes_opponent_security_top() {
        let reg = Registry::new(vec![&CARD, &WEAK, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        // p0 attacker: MegaKabuterimon (inherited under a top). Use its own printed 7000 DP as the top
        // by placing a copy on top so the inherited box is live and it out-DPs the 4000 target.
        g.players[0]
            .battle
            .push(inst(1, &["EX8-042", "EX8-042"], false)); // 7000 top over the inherited
        g.players[1].battle.push(inst(10, &["T-WEAK"], true)); // suspended 4000 target
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30);
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "target deleted"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "winner survives"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the inherited effect trashed the top security card"
        );
    }

    // Q3927: an equal-DP double-KO ⇒ the carrier (iid 1) does NOT survive the battle as the same
    // instance ⇒ NO win-battle trigger ⇒ no security trashed. The attack suspends MegaKabuterimon, so
    // its `[All Turns] while suspended +3000` puts it at 10000 DP in battle — matched by the 10000-DP
    // T-EQ for a genuine tie. (＜Fortitude＞ then replays it as a FRESH single-card instance, but the
    // original iid 1 is gone, so the trigger — which requires the winner still on field — never fires.)
    #[test]
    fn equal_dp_double_ko_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &EQUAL, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.next_iid = 30; // so ＜Fortitude＞'s replay mints a fresh iid (not a coincidental re-use of 1)
        g.players[0]
            .battle
            .push(inst(1, &["EX8-042", "EX8-042"], false)); // 7000 → 10000 once suspended
        g.players[1].battle.push(inst(10, &["T-EQ"], true)); // 10000 suspended target
        g.players[1].security = vec!["T-OPT".into(), "T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision {
            guard += 1;
            assert!(guard < 30);
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        // The original carrier (iid 1, a two-card stack) died in the §14-2-1 tie; ＜Fortitude＞ replays
        // its top as a FRESH single-card instance (new iid), so iid 1 is gone.
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "the carrier (iid 1) died in the tie"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the equal-DP target died too"
        );
        // The KEY Q3927 behaviour: because the winner wasn't on the field (both died in the tie), the
        // inherited win-battle effect never fired ⇒ no security trashed.
        assert_eq!(
            c.players[1].security.len(),
            2,
            "no trash — the carrier didn't survive (Q3927)"
        );
    }
}
