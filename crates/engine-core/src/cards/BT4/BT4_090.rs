//! BT4-090 Chaosmon（カオスモン） — White Digimon, Lv.7, DP 14000, play cost 15, Mega, [Unique], Vaccine.
//! Digivolve: cost 6 from a Lv.6 green OR black source.
//! Effect: ＜Piercing＞ (When this Digimon attacks and deletes an opponent's Digimon and survives the
//!           battle, it performs any security checks it normally would.)
//!         [When Digivolving] Unsuspend this Digimon. Then, it can attack your opponent's Digimon.
//!           This effect allows you to attack unsuspended Digimon as well.
//! Inherited: (none)
//! Security: (none)
//!
//! - Unsuspend first, then offer an optional Digimon-only effect attack on the actual board.
//!   Q1240 allows this attack after memory crosses zero; Q1241 still applies sickness.
//!   Q1243's unsuspended-target permission belongs only to this effect attack, never the turn.
//!
//! References: Q2965.

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid: me.clone() }],
        move |_, _| {
            Ok(Outcome::Sequence(vec![Op::OptionalDigimonAttack {
                attacker: me,
                scope: OptionalAttackScope::DigimonIncludingUnsuspended,
                end_of_turn: false,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT4-090",
    name: "カオスモン",
    card_type: CardType::Digimon,
    colors: &[Color::White],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(7),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(15),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(6),
            cost: 6,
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
            colors: &[Color::Black],
            level: Some(6),
            cost: 6,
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
    traits: &[crate::TypeTrait::UNIQUE],
    properties: &[Property::Piercing],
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
            "[When Digivolving] Unsuspend this Digimon. Then, it can attack your opponent's Digimon. This effect allows you to attack unsuspended Digimon as well.",
            "【進化時】このデジモンをアクティブにする。その後、このデジモンは相手のデジモンにアタックできる。この効果では、アクティブ状態の相手のデジモンにもアタックできる。",
            "【進化時】此數碼寶貝置為活動狀態。之後，此數碼寶貝可攻擊對方的數碼寶貝。以此效果也可攻擊對方活動狀態的數碼寶貝。",
            "【进化时】将此数码宝贝转换为活跃状态。此后，此数码宝贝可以攻击对方的数码宝贝。通过此效果也可以攻击对方处于活跃状态的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN_BLACK_L6: CardDef = CardDef {
        number: "T-GB6",
        name: "GreenBlack6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static GREEN_ONLY_L6: CardDef = CardDef {
        number: "T-G6",
        name: "Green6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static BLACK_ONLY_L6: CardDef = CardDef {
        number: "T-B6",
        name: "Black6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static RED_ONLY_L6: CardDef = CardDef {
        number: "T-R6",
        name: "Red6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // M12 (Q2965): a colour list in ONE requirement slot is an OR, so a mono-green Lv.6
    // OR a mono-black Lv.6 source EACH satisfy the line on their own; a Lv.6 source with neither
    // colour does not. (A green+black source also qualifies — trivially, through either branch.)
    #[test]
    fn multi_color_digivolve_is_an_or_either_colour_alone_qualifies() {
        let reg = Registry::new(vec![
            &CARD,
            &GREEN_BLACK_L6,
            &GREEN_ONLY_L6,
            &BLACK_ONLY_L6,
            &RED_ONLY_L6,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 8;
        g.players[0].battle.push(stack_of(1, &["T-GB6"])); // green+black ⇒ qualifies
        g.players[0].battle.push(stack_of(2, &["T-G6"])); // green only ⇒ qualifies (OR)
        g.players[0].battle.push(stack_of(3, &["T-B6"])); // black only ⇒ qualifies (OR)
        g.players[0].battle.push(stack_of(4, &["T-R6"])); // neither colour ⇒ no
        g.players[0].hand = vec!["BT4-090".into()];
        let sim = crate::sim::Reader::new(&g, &reg);
        assert!(
            sim.can_digivolve(0, 0, 1),
            "green+black source satisfies the line"
        );
        assert!(
            sim.can_digivolve(0, 0, 2),
            "green-only source qualifies on its own (OR, Q2965)"
        );
        assert!(
            sim.can_digivolve(0, 0, 3),
            "black-only source qualifies on its own (OR, Q2965)"
        );
        assert!(
            !sim.can_digivolve(0, 0, 4),
            "a source with neither green nor black does not qualify"
        );
    }

    // M8 [When Digivolving]: unsuspend self + the granted attack hits an UNSUSPENDED opponent Digimon.
    #[test]
    fn digivolving_attacks_unsuspended_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &GREEN_BLACK_L6, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 8;
        g.next_iid = 30;
        // The source entered earlier (no summoning sickness on the digivolved Chaosmon, Q1241).
        let mut src = stack_of(1, &["T-GB6"]);
        src.entered_turn = 1;
        g.players[0].battle.push(src);
        g.players[0].hand = vec!["BT4-090".into()];
        g.players[0].deck = vec!["T-OPP".into()]; // §8-1-3 draw
        // An UNSUSPENDED opponent Digimon — reachable only via the granted permission.
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        // The optional Digimon-only attack offers iid 10 (or decline).
        assert_eq!(r, StepResult::AwaitDecision);
        r = e.answer_choice(Answer::Iids(vec![10])); // attack it
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "14000 Chaosmon deleted it"
        );
        // ＜Piercing＞: Chaosmon deletes the opponent Digimon and survives, so it performs the
        // security check it normally would — the lone security card is removed (1 → 0).
        assert_eq!(
            c.players[1].security.len(),
            0,
            "＜Piercing＞ security check after the deletion"
        );
    }
    #[test]
    fn effect_attack_crosses_memory_without_lending_ordinary_target_permission() {
        let reg = Registry::new(vec![&CARD, &GREEN_BLACK_L6, &OPP]);
        for memory in [3, 8] {
            let mut g = Game::new();
            g.phase = Phase::Main;
            g.turn_count = 3;
            g.memory = memory;
            let mut host = stack_of(1, &["T-GB6"]);
            host.suspended = true;
            g.players[0].battle.push(host);
            g.players[0].hand.push(CARD.number.into());
            g.players[0].deck = vec![OPP.number.into(); 2];
            g.players[1].battle.push(stack_of(2, &[OPP.number]));
            g.players[1].security = vec![OPP.number.into(); 2];
            let mut engine = Engine::new(g, &reg);
            assert_eq!(
                engine.act(Action::Digivolve {
                    player: 0,
                    hand_idx: 0,
                    target: 1
                }),
                StepResult::AwaitDecision
            );
            assert!(!engine.game().players[0].battle[0].suspended);
            assert!(matches!(&engine.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { options, .. } if options == &[2]));
            assert_eq!(engine.answer_choice(Answer::Iids(vec![])), StepResult::Idle);
            assert!(
                !crate::sim::Reader::new(engine.committed(), &reg)
                    .can_attack(1, crate::AttackTargetData::Digimon(2)),
                "declining never lends the permission to an ordinary attack"
            );
            assert!(
                engine.committed().players[1]
                    .battle
                    .iter()
                    .any(|i| i.iid == 2)
            );
        }
    }
}
