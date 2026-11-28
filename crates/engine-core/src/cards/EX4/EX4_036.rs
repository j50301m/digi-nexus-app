//! EX4-036 BlackRapidmon（ブラックラピッドモン） — Digimon / Green·Black / Lv.5 / DP 8000 / play cost 8 / Ultimate /
//!   Vaccine / [Cyborg]. Digivolve: Green/Black 4 from Lv.4.
//! [Effect]
//!   [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/[Gargomon] in name or 2-color w/green
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon
//!     adds the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//!   [End of Attack] ＜De-Digivolve 1＞ (Trash 1 card from the top of 1 of your opponent's Digimon.
//!     Stop trashing when you would trash a level 3 card or the Digimon's last card) 1 of your
//!     opponent's Digimon.
//! [Inherited]
//!   [Your Turn] [Once Per Turn] When an effect suspends another Digimon, this Digimon gains
//!     ＜Piercing＞ for the turn.
//! [Security] (none)
//! Q&A: Q3482 — the ＜De-Digivolve 1＞ targets 1 of your opponent's Digimon. Q3483 — the inherited
//!   ＜Piercing＞ grant does NOT enable a security check when only this Digimon survives a battle in
//!   which an effect suspended another Digimon. Q3484 — "3 from Lv.4
//!   w/[Gargomon] in name or 2-color w/green" accepts a Lv.4 source that is EITHER (both require Lv.4).
//!
//! References: Q1728, Q2226.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_036::DEDIGI_PICK;

/// Top `[End of Attack]`: ＜De-Digivolve 1＞ 1 opponent Digimon.
fn end_of_attack_dedigivolve(ctx: &Ctx) -> RunResult {
    match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGI_PICK)? {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::DeDigivolve { iid, max: 1 }])),
        None => Ok(Outcome::Nothing),
    }
}

/// Inherited `[Your Turn][Once Per Turn]`: an effect suspended ANOTHER Digimon → the host gains
/// ＜Piercing＞ for the turn.
fn inherited_on_other_suspended(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [Your Turn]
    }
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Suspended { members } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if !members
        .iter()
        .any(|m| m.iid != me && m.by_effect && m.facts.is_digimon)
    {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![me],
        keyword: Kw::Piercing,
        duration: Duration::ThisTurn,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-036",
    name: "ブラックラピッドモン",
    card_type: CardType::Digimon,
    colors: &[Color::Green, Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // Special (a): Lv.4 w/[Gargomon] in name → cost 3.
        DigivolveReq {
            name: Some("ガルゴモン"),
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    // Special (b): Lv.4 2-color w/green — the colour half asks the source INSTANCE (printed ∪
    // AddColor), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_pred: Some(|d| d.is_level(4) && source_is_two_colour_with_green(d)),
        cost: 3,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[crate::TypeTrait::CYBORG],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Attack]",
                "【アタック終了時】",
                "【攻擊結束時】",
                "【攻击结束时】",
            )),
            text: PromptText::new(
                "[End of Attack] ＜De-Digivolve 1＞ (Trash 1 card from the top of 1 of your opponent's Digimon. Stop trashing when you would trash a level 3 card or the Digimon's last card) 1 of your opponent's Digimon.",
                "【アタック終了時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）。",
                "【攻擊結束時】《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）",
                "【攻击结束时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Your Turn][Once Per Turn]",
                "【自分のターン】[ターンに1回]",
                "【我方回合】［每回合1次］",
                "【我方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Your Turn][Once Per Turn] When an effect suspends another Digimon, this Digimon gains ＜Piercing＞ for the turn.",
                "【自分のターン】[ターンに1回]他のデジモンが効果でレストしたとき、このターンの間、このデジモンは≪貫通≫を得る。",
                "【我方回合】［每回合1次］其他數碼寶貝因效果而休息時，在這個回合，此數碼寶貝獲得《貫通》。",
                "【我方的回合】[每回合1次]当其它数码宝贝因效果转换为休息状态时，本回合中，此数码宝贝获得《贯通》效果。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| end_of_attack_dedigivolve(ctx),
            },
        ),
        Effect::new(
            When::WhenSuspended,
            EffectBox {
                turn: TurnScope::YourTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_on_other_suspended(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GARGO: CardDef = CardDef {
        number: "T-GARGO",
        name: "ガルゴモン",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static U3: CardDef = CardDef {
        number: "T-U3",
        name: "Underthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static SUSPENDER: CardDef = CardDef {
        number: "T-SUS",
        name: "Suspendermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let t = ctx
                        .pick_digimon(crate::FilterData::your_digimon().suspended(false), false)?;
                    Ok(match t {
                        Some(iid) => crate::OutcomeData::Sequence(vec![crate::OpData::Suspend {
                            iid: ctx.game.test_reference(iid),
                        }]),
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    #[test]
    fn has_printed_alliance() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["EX4-036"], false));
        let e = Engine::new(g, &reg);
        assert!(crate::has_keyword(
            e.committed(),
            &reg,
            1,
            Property::Alliance
        ));
    }

    // Top [End of Attack]: ＜De-Digivolve 1＞ peels the opponent's top digivolution card.
    #[test]
    fn end_of_attack_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &GARGO, &U3, &OPP4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["EX4-036"], false)); // attacker DP 8000
        // The attacked suspended Digimon (DP 5000 < 8000 → deleted in the battle). [End of Attack]
        // resolves AFTER battle deletion, so the De-Digivolve target must be a SURVIVING opponent.
        g.players[1].battle.push(inst(2, &["T-OPP4"], true));
        // A second opponent Digimon (not the battle target) whose stack the ＜De-Digivolve 1＞ peels:
        // Lv.4 over Lv.4 over Lv.3 → De-Digivolve trashes the Lv.4 top, keeping the Lv.4 below.
        g.players[1]
            .battle
            .push(inst(3, &["T-U3", "T-OPP4", "T-OPP4"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(2),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&3) => {
                    e.answer_choice(Answer::Iids(vec![3]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("the De-Digivolve target survives");
        assert_eq!(
            opp.stack().len(),
            2,
            "＜De-Digivolve 1＞ trashed the top digivolution card"
        );
    }

    // Inherited [Your Turn][OPT]: an effect suspends another Digimon → the host gains ＜Piercing＞.
    #[test]
    fn inherited_grants_piercing_on_other_effect_suspend() {
        let reg = Registry::new(vec![&CARD, &HOST, &SUSPENDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["EX4-036", "T-HOST"], false)); // host (EX4-036 buried → inherited live)
        g.players[0].battle.push(inst(2, &["T-HOST"], false)); // other Digimon to suspend
        g.players[0].battle.push(inst(3, &["T-SUS"], false)); // the suspender
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Piercing),
            "the host gained ＜Piercing＞ when another Digimon was effect-suspended"
        );
    }

    // ── : "[Digivolve] 3 from Lv.4 … or 2-color w/green" ────────────────────────────────

    static MONO_GREEN4: CardDef = CardDef {
        number: "T-G4",
        name: "Greenfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static MONO_BLACK4: CardDef = CardDef {
        number: "T-K4",
        name: "Blackfour",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK4: CardDef = CardDef {
        number: "T-GK4",
        name: "Greenblackfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static RED_BLUE4: CardDef = CardDef {
        number: "T-RB4",
        name: "Redbluefour",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK_RED4: CardDef = CardDef {
        number: "T-GKR4",
        name: "Threecolourfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK3: CardDef = CardDef {
        number: "T-GK3",
        name: "Greenblackthree",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static GREEN_BLACK5: CardDef = CardDef {
        number: "T-GK5",
        name: "Greenblackfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // Q1728's shape: PRINTED mono-green, an effect treats it as black too.
    fn also_black(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Black)]
    }
    static GREEN_ALSO_BLACK4: CardDef = CardDef {
        number: "T-G4K",
        name: "Greenalsoblackfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_black),
        }],
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of EX4-036 from hand onto a battle-area source whose top is
    /// `source`. Returns the memory the engine charged — both special branches cost 3 and the
    /// printed lines cost 4, so the number says whether a special line was taken — or `None` when
    /// no line accepts the source (the action is not even legal). With two distinct costs offered
    /// the script takes the cheapest, as a player would.
    fn memory_paid_from(source: &'static CardDef) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[source.number], false));
        g.players[0].hand = vec!["EX4-036".into()];
        g.players[0].deck = vec![source.number.into()]; // the §8-1-3 draw
        let action = Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        };
        if !crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&action)
        {
            return None;
        }
        let preview = crate::action_costs(&g, &reg, std::slice::from_ref(&action))
            .expect("board query settles")
            .first()
            .copied()
            .flatten()
            .expect("a digivolve previews a cost");
        let script: Vec<Answer> = if preview.min < preview.max {
            vec![Answer::Number(0)] // the cheapest of the offered lines
        } else {
            Vec::new()
        };
        let mut e = Engine::new(g, &reg);
        act_scripted(&mut e, action, &script);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "EX4-036")),
            "the digivolve completed: EX4-036 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The bug this spec fixes: branch (b) used to be a plain "green Lv.4", so a MONO-green source
    // (not named Gargomon) was sold the cost-3 SDC. Revert to that line and this reads Some(3).
    #[test]
    fn sdc_refuses_a_mono_green_source() {
        assert_eq!(
            memory_paid_from(&MONO_GREEN4),
            Some(4),
            "mono-green Lv.4: only the printed green line (4) — the 2-color SDC is not offered"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_source_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_BLACK4),
            Some(3),
            "green+black Lv.4: the SDC (3) is offered beside the printed lines (4)"
        );
    }

    #[test]
    fn sdc_refuses_two_colours_without_green() {
        assert_eq!(
            memory_paid_from(&RED_BLUE4),
            None,
            "red+blue Lv.4: neither the SDC nor a printed line accepts it"
        );
    }

    // Q1728 (BT8-040): a colour an effect added makes the Digimon "treated as having two colors".
    #[test]
    fn sdc_counts_a_colour_an_effect_added() {
        assert_eq!(
            memory_paid_from(&GREEN_ALSO_BLACK4),
            Some(3),
            "printed mono-green + AddColor(Black) Lv.4 is a 2-color source with green"
        );
    }

    // "2-color" is exactly two: BT12-090 Q2226 refuses a 3-color Digimon that contains the pair
    // ("No, you can't"), so Q1729's three-colour state is refused here.
    #[test]
    fn sdc_refuses_three_colours_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_BLACK_RED4),
            Some(4),
            "green+black+red Lv.4: printed lines only (4), the SDC is not offered"
        );
    }

    #[test]
    fn sdc_refuses_the_wrong_level() {
        assert_eq!(memory_paid_from(&GREEN_BLACK3), None, "Lv.3");
        assert_eq!(memory_paid_from(&GREEN_BLACK5), None, "Lv.5");
    }

    // The printed lines and branch (a) are untouched by the move: a mono-green Lv.4 NAMED
    // [Gargomon] still gets cost 3 through the name line, a mono-black Lv.4 the printed 4.
    #[test]
    fn printed_and_gargomon_lines_unchanged() {
        assert_eq!(
            memory_paid_from(&GARGO),
            Some(3),
            "Lv.4 w/[Gargomon] in name: 3"
        );
        assert_eq!(
            memory_paid_from(&MONO_BLACK4),
            Some(4),
            "mono-black Lv.4: 4"
        );
    }
}
