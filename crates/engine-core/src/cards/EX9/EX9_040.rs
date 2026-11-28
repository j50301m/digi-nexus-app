//! EX9-040 Parasaurmon（パラサウモン） — Green Digimon, Lv.4, DP 5000, play cost 5, Champion, Dinosaur/WG, Virus.
//! Digivolve: Green cost 2 from Lv.3.
//! [Special Digivolution Condition] [Digivolve] Lv.3 w/[WG] trait: Cost 2.
//! Effect: ＜Blocker＞
//!         [All Turns] [Once Per Turn] When this Digimon suspends, suspend 1 of your opponent's
//!         Digimon.
//! Inherited: [All Turns] This Digimon gets +1000 DP.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex9_040::SUSPEND_PICK;

/// `[All Turns][Once Per Turn]` `When::WhenSuspended`: when THIS Digimon suspends, suspend 1
/// opponent Digimon.
fn on_self_suspended(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members.iter().any(|member| member.iid == me) {
        return Ok(Outcome::Nothing); // "when THIS Digimon suspends"
    }
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Suspend { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX9-040",
    name: "パラサウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green],
    attribute: Attribute::Virus,
    form: Form::Champion,
    level: CardNumber::new(4),
    dp: CardNumber::new(5000),
    play_cost: CardNumber::new(5),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] Lv.3 w/[WG] trait: Cost 2.
        DigivolveReq {
            level: Some(3),
            cost: 2,
            traits: &["WG"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::DINOSAUR, crate::TypeTrait::WG],
    properties: &[Property::Blocker],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-2",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[All Turns] [Once Per Turn]",
            "【お互いのターン】[ターンに1回]",
            "【雙方回合】［每回合1次］",
            "【双方的回合】[每回合1次]",
        )),
        text: PromptText::new(
            "[All Turns] [Once Per Turn] When this Digimon suspends, suspend 1 of your opponent's Digimon.",
            "【お互いのターン】[ターンに1回]このデジモンがレストしたとき、相手のデジモン1体をレストさせる。",
            "【雙方回合】［每回合1次］此數碼寶貝休息時，使對方1隻數碼寶貝休息。",
            "【双方的回合】[每回合1次]当此数码宝贝转换为休息状态时，将对方的1只数码宝贝转换为休息状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenSuspended,
        EffectBox {
            turn: TurnScope::Always,
            active_at: EffectLocation::Top,
            uses_per_turn: 1,
            condition: None,
            run: |ctx| on_self_suspended(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A non-Digimon security filler: keeps the §13 check alive without risking a §13-1-8-3
    // Security-Digimon battle (a Digimon-type security card would fight the attacker on DP).
    static SEC_FILLER: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Printed ＜Blocker＞.
    #[test]
    fn printed_blocker() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-040"]));
        assert!(crate::has_keyword(&g, &reg, 1, Property::Blocker));
    }

    // [All Turns]: declaring an attack suspends the attacker (§11-2) — the real trigger for
    // `Event::Suspended{iid: self}` — which fires the box → suspend 1 opponent Digimon.
    #[test]
    fn self_suspend_via_attack_declare_suspends_opponent() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5; // favours p0 (the attacker's own turn)
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX9-040"]));
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        g.players[1].security = vec!["T-SEC".into()]; // keep the security check alive
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[Answer::Iids(vec![10])],
        );
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("the opponent Digimon is still on the board");
        assert!(opp.suspended, "the chosen opponent Digimon was suspended");
    }

    // [All Turns]: a DIFFERENT Digimon suspending does NOT fire the box (iid != me) — no opponent
    // Digimon gets suspended just because EX9-040 sits idle while another Digimon attacks.
    // The opponent MUST own a Digimon here: `Event::Suspended` reaches EX9-040 either way, and with
    // an empty opponent board the pick would find no candidate and do nothing regardless — so the
    // self-scope guard would be untestable and deleting it would leave this green. iid 10 is the
    // single variable: it is a legal suspend target, and it is what must stay unsuspended.
    // REVERT-PROOF: delete the `if iid != me` early return and the box fires off the OTHER Digimon's
    // declaration, raising a ChooseDigimon pause this empty script has no answer for.
    #[test]
    fn other_digimon_suspending_does_not_trigger() {
        let reg = Registry::new(vec![&CARD, &OPP, &SEC_FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 30;
        // EX9-040 sits idle; a DIFFERENT p0 Digimon (T-OPP, reused as a generic body) attacks and
        // suspends itself instead.
        g.players[0].battle.push(inst(1, &["EX9-040"]));
        g.players[0].battle.push(inst(2, &["T-OPP"]));
        g.players[1].battle.push(inst(10, &["T-OPP"])); // a live suspend target for the box
        g.players[1].security = vec!["T-SEC".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .expect("the attacker is still on the board")
                .suspended,
            "the attacker itself suspended from the declaration"
        );
        assert!(
            !c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("EX9-040 is still on the board")
                .suspended,
            "EX9-040 itself never suspended, so its box never fired"
        );
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .expect("the opponent Digimon is still on the board")
                .suspended,
            "…so the opponent's Digimon was never suspended either"
        );
    }

    // Inherited [All Turns] +1000 DP on either turn.
    #[test]
    fn inherited_all_turns_dp_1000() {
        static HOST: CardDef = CardDef {
            number: "T-HOST",
            name: "Hostmon",
            card_type: CardType::Digimon,
            colors: &[Color::Green],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX9-040", "T-HOST"]));
        g.turn = 0;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 1000);
        g.turn = 1;
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 7000 + 1000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 7000 + 1000);
    }
}
