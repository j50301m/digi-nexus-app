//! ST5-12 Machinedramon（ムゲンドラモン） — Black Digimon, Lv.6, DP 11000, play cost 10, Mega, [Machine], Virus.
//! Digivolve: cost 3 from a Lv.5 Black.
//! Effect: [When Digivolving] Up to 2 of your Digimon gain ＜Reboot＞ (Unsuspend this Digimon
//!   during your opponent's unsuspend phase) until the end of your opponent's next turn.
//! Inherited: (none)
//! Security: (none)
//!
//! `[When Digivolving]` grants ＜Reboot＞ (§16-11) to up to two chosen friendly Digimon for the
//! A3 "until the end of your opponent's next turn" window (`Op::GrantKeyword` +
//! `Duration::UntilEndOfOpponentsNextTurn`). "Up to 2" = `pick_digimons(0, 2)`.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st5_12::REBOOT_PICK;

pub static CARD: CardDef = CardDef {
    number: "ST5-12",
    name: "ムゲンドラモン",
    card_type: CardType::Digimon,
    attribute: Attribute::Virus,
    form: Form::Mega,
    colors: &[Color::Black],
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(10),
    digivolve: &[DigivolveReq {
        colors: &[Color::Black],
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
    traits: &[crate::TypeTrait::MACHINE],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] Up to 2 of your Digimon gain ＜Reboot＞ (Unsuspend this Digimon during your opponent's unsuspend phase) until the end of your opponent's next turn.",
            "【進化時】次の相手のターン終了時まで、自分のデジモン2体までは≪再起動≫（相手のアクティブフェイズに、このデジモンをアクティブにする）を得る。",
            "【進化時】在下一個對方回合結束前，我方至多2隻數碼寶貝獲得《再起動》（在對方的活動階段，此數碼寶貝置為活動狀態）。",
            "【进化时】直到下个对方的回合结束时为止，我方的最多2只数码宝贝获得《重启》（在对方的激活阶段中，将此数码宝贝转换为活跃状态）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                let targets =
                    ctx.pick_digimons_prompt(Filter::your_digimon(), 0, 2, &REBOOT_PICK)?;
                if targets.is_empty() {
                    return Ok(Outcome::Nothing);
                }
                Ok(Outcome::Sequence(vec![Op::GrantKeyword {
                    targets,
                    keyword: Kw::Reboot,
                    duration: Duration::UntilEndOfOpponentsNextTurn,
                }]))
            },
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LV5: CardDef = CardDef {
        number: "T-LV5",
        name: "Lv5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static SECOPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, card: &str) -> Instance {
        Instance::new(iid, vec![card.to_string()])
    }

    #[test]
    fn when_digivolving_grants_reboot_to_two_digimon() {
        let reg = Registry::new(vec![&CARD, &LV5, &OTHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-LV5")); // digivolve source
        g.players[0].battle.push(on_field(2, "T-OTH"));
        g.players[0].hand.push("ST5-12".into());
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // pick both friendly Digimon (the Machinedramon stack #1 and OTHER #2).
        assert_eq!(e.answer_choice(Answer::Iids(vec![1, 2])), StepResult::Idle);
        let c = e.committed();
        assert!(crate::has_keyword(c, &reg, 1, Property::Reboot));
        assert!(crate::has_keyword(c, &reg, 2, Property::Reboot));
    }

    #[test]
    fn granted_reboot_unsuspends_during_opponents_unsuspend_phase() {
        // End-to-end §16-11: a Machinedramon-granted <Reboot> Digimon, suspended on its own
        // turn, unsuspends during the OPPONENT's unsuspend phase (the grant is meaningful,
        // not just a flag).
        let reg = Registry::new(vec![&CARD, &LV5, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(on_field(1, "T-LV5"));
        g.players[0].hand.push("ST5-12".into());
        g.players[1].security = vec!["T-OPT".into()]; // so p0's attack doesn't win outright
        let mut e = Engine::new(g, &reg);
        // digivolve Machinedramon onto iid1 and grant it <Reboot> (sole friendly Digimon).
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        // iid1 attacks → suspends as the §11-2 declaration cost.
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::Idle
        );
        assert!(e.committed().players[0].battle[0].suspended);
        // p0 passes → p1's turn; during p1's Unsuspend phase the <Reboot> Digimon unsuspends.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 1); // now the opponent's turn
        assert!(!c.players[0].battle[0].suspended); // §16-11 unsuspended it on the opp's turn
    }

    #[test]
    fn non_reboot_digimon_stays_suspended_on_opponents_turn() {
        // Control: WITHOUT the grant, a suspended Digimon stays suspended through the
        // opponent's unsuspend phase — proving the Reboot grant is what frees it above.
        let reg = Registry::new(vec![&CARD, &LV5, &SECOPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        let mut atk = on_field(1, "T-LV5");
        atk.suspended = true; // already suspended, no Reboot
        g.players[0].battle.push(atk);
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert!(c.players[0].battle[0].suspended); // stays suspended (no <Reboot>)
    }
}
