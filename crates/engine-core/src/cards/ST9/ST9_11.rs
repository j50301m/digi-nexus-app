//! ST9-11 Dinobeemon（ディノビーモン） — Green/Blue Digimon, Lv.5, DP 8000, play cost 8, Ultimate, [Mutant], Free.
//! Digivolve: cost 4 from a Lv.4 Green or Blue.
//! Effect: [Special Digivolution Condition] [DNA Digivolve] 0 from green Lv.4 + blue Lv.4.
//!         [When Digivolving] Suspend 1 of your opponent's Digimon. When DNA digivolving, that
//!         Digimon doesn't unsuspend during its owner's next unsuspend phase.
//! Inherited: [Your Turn] This Digimon gets +1000 DP for each of its colors.
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::st9_11::SUSPEND_OPP;

fn when_digivolving_suspend(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SUSPEND_OPP)?
    else {
        return Ok(Outcome::Nothing);
    };
    let mut ops = vec![Op::Suspend {
        iid: target.clone(),
    }];
    if matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        ops.push(Op::SkipNextUnsuspend { iid: target });
    }
    Ok(Outcome::Sequence(ops))
}

pub static CARD: CardDef = CardDef {
    number: "ST9-11",
    name: "ディノビーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Green, Color::Blue],
    attribute: Attribute::Free,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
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
            level: Some(4),
            cost: 4,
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
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Green),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Blue),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::MUTANT],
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
            "[When Digivolving] Suspend 1 of your opponent's Digimon. When DNA digivolving, that Digimon doesn't unsuspend during its owner's next unsuspend phase.",
            "【進化時】相手のデジモン1体をレストさせる。ジョグレス進化していたとき、次の相手のアクティブフェイズでは、そのデジモンはアクティブにならない。",
            "【進化時】使對方1隻數碼寶貝休息。合體進化時，在對方下一個活動階段，該數碼寶貝無法為活動狀態。",
            "【进化时】将对方的1只数码宝贝转换为休息状态。当进行了合步进化时，下个对方的激活阶段中，该数码宝贝将无法转换为活跃状态。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_suspend(ctx),
        },
    )],
    persistent: &[Persistent {
        // [Your Turn] +1000 DP per colour of the carrying Digimon (the top card).
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Counted {
            count: |pctx| {
                pctx.count_colors(
                    &pctx
                        .self_iid
                        .clone()
                        .as_ref()
                        .map_or_else(Vec::new, |iid| pctx.effective_colors(iid)),
                )
                .nonzero()
            },
            grants: &[CountedModifier::Dp(1000)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Green4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE4: CardDef = CardDef {
        number: "T-B4",
        name: "Blue4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A dual blue/green host (2 colours) and a mono host (1 colour) for the inherited persistent.
    static DUAL_HOST: CardDef = CardDef {
        number: "T-DUAL",
        name: "Dualmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue, Color::Green],
        level: CardNumber::new(6),
        dp: CardNumber::new(10000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillermon",
        card_type: CardType::Option,
        colors: &[Color::Green],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn has_skip(inst: &Instance) -> bool {
        inst.buffs()
            .iter()
            .any(|b| matches!(b.kind, BuffKind::SkipUnsuspend))
    }

    #[test]
    fn dna_digivolving_suspends_and_marks_skip_unsuspend() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &BLUE4, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-G4"])); // green Lv.4
        g.players[0].battle.push(stack_of(2, &["T-B4"])); // blue Lv.4
        g.players[0].hand = vec!["ST9-11".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-2-3 draw
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::DnaDigivolve {
                player: 0,
                hand_idx: 0,
                sources: [1, 2],
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced suspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(opp.suspended);
        assert!(has_skip(opp)); // DNA ⇒ marked
    }

    #[test]
    fn normal_digivolving_suspends_but_does_not_mark() {
        // Reverting D's `dna` flag would mark on a normal digivolve too ⇒ this fails.
        let reg = Registry::new(vec![&CARD, &GREEN4, &OPP, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10; // headroom for the cost-4 normal digivolve
        g.players[0].battle.push(stack_of(1, &["T-G4"])); // a Lv.4 green to digivolve from
        g.players[0].hand = vec!["ST9-11".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle.push(stack_of(10, &["T-OPP"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        // Sole opponent Digimon (iid 10) is the forced suspend target.
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let opp = e.committed().players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert!(opp.suspended); // still suspended
        assert!(!has_skip(opp)); // but NOT marked (not a DNA digivolve)
    }

    /// F gate (direct): a `SkipUnsuspend`-marked Digimon stays suspended through its owner's
    /// unsuspend phase and the marker is consumed; an unmarked one unsuspends normally.
    /// Reverting the unsuspend-loop gate makes the marked Digimon wrongly unsuspend.
    #[test]
    fn unsuspend_phase_skips_a_marked_digimon_once() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1; // p1's turn beginning at the Unsuspend phase
        g.phase = Phase::Unsuspend;
        g.turn_count = 2;
        let mut marked = stack_of(10, &["T-OPP"]);
        marked.suspended = true;
        marked.buffs_mut().push(Buff::rule(
            BuffKind::SkipUnsuspend,
            crate::DurationData::Permanent,
        ));
        let mut plain = stack_of(11, &["T-OPP"]);
        plain.suspended = true;
        g.players[1].battle.push(marked);
        g.players[1].battle.push(plain);
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle); // runs the Unsuspend phase
        let c = e.committed();
        let m = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("marked");
        let p = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .expect("plain");
        assert!(m.suspended); // skipped this unsuspend
        assert!(!has_skip(m)); // marker consumed (one-shot)
        assert!(!p.suspended); // unmarked one unsuspended normally
    }

    #[test]
    fn inherited_plus_1000_per_color_of_the_host() {
        let reg = Registry::new(vec![&CARD, &DUAL_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        // Dinobeemon inherited under a 2-colour (blue/green) host (10000).
        g.players[0].battle.push(stack_of(1, &["ST9-11", "T-DUAL"]));
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 12000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 12000); // 10000 + 1000*2
    }

    // Regression: "per colour of this Digimon" counts its CURRENT colours. A colour
    // gained by effect (§2-2, Q1728) is a third colour → +3000. (The printed read counted 2.)
    #[test]
    fn inherited_counts_a_colour_gained_by_effect() {
        let reg = Registry::new(vec![&CARD, &DUAL_HOST]);
        let mut g = Game::new();
        g.turn = 0;
        let mut host = stack_of(1, &["ST9-11", "T-DUAL"]); // printed blue/green
        host.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(host);
        crate::persistent_test_support::assert_dp_zero_boundary(&g, &reg, 1, 13000);
        assert_eq!(crate::effective_dp(&g, &reg, 1), 13000); // 10000 + 1000*3
    }
}
