//! EX4-059 Cherubimon（ケルビモン） — Digimon / Purple·Green / Lv.6 / DP 12000 / play 12 / Mega / Vaccine /
//!   [Cherub].
//! Digivolve: Purple/Green Lv.5: Cost 4. [Special Digivolution Condition] [Digivolve] 3 from Lv.5
//!   2-color w/green.
//! [Effect]
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon adds
//!     the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//!   [When Digivolving] Until the end of your opponent's turn, this Digimon and 1 of your level 5 or
//!     lower Digimon gain "[On Deletion] You may play this card without paying the cost."
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q3500 — a Digimon granted the "[On Deletion] play this card for free" box that LATER
//!   digivolves to Lv.6+ STILL fires it on deletion (the grant is installed on the instance).
//!
//! References: Q1728, Q2226, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_059::GRANT_PICK;
use crate::decision::prompt::catalog::ex4_059::PLAY_GATE;

/// `[When Digivolving]`: grant the `[On Deletion]` self-play box to THIS Digimon + 1 chosen Lv≤5
/// your-Digimon, until the end of the opponent's turn.
fn when_digivolving_grant(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let mut targets = vec![me.clone()];
    // "1 of your level 5 or lower Digimon" — a different Digimon (Cherubimon is Lv.6). Mandatory
    // when one exists; only self is granted when there are none.
    if let Some(other) = ctx.pick_digimon_prompt(
        Filter::your_digimon().max_level(5).exclude(Some(me)),
        false,
        &GRANT_PICK,
    )? {
        targets.push(other);
    }
    Ok(Outcome::Sequence(vec![Op::GrantEffect {
        targets,
        source: "EX4-059".to_string(),
        effect_idx: 1, // the granted [On Deletion] body below
        expires: until_their_turn_end(ctx),
    }]))
}

/// The GRANTED `[On Deletion]` body: "you may play this card without paying the cost" — replay the
/// deleted top from its owner's trash for free.
fn granted_on_deletion_play(ctx: &ActivationCtx) -> RunResult {
    let Some(Deletion { top, owner, .. }) = ctx.event.single_deletion() else {
        return Ok(Outcome::Nothing);
    };
    if ctx
        .registry
        .get(top)
        .is_none_or(|d| d.printed_card_type() != CardType::Digimon)
    {
        return Ok(Outcome::Nothing);
    }
    let Some(idx) = ctx.deleted_card_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    if !ctx.activation_gate(&PLAY_GATE)? {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::PlayCardFromZone {
        player: *owner,
        zone: Zone::Trash,
        index: idx,
        payment: Payment::WithoutPaying,
        trigger_on_play: true,
        then_grant: None,
        enters_suspended: false,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-059",
    name: "ケルビモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] Lv.5 2-color w/green: Cost 3 — the colour half asks the
    // source AS IT STANDS (printed ∪ AddColor), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_pred: Some(|d| d.is_level(5) && source_is_two_colour_with_green(d)),
        cost: 3,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[crate::TypeTrait::CHERUB],
    properties: &[Property::Alliance],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] Until the end of your opponent's turn, this Digimon and 1 of your level 5 or lower Digimon gain \"[On Deletion] You may play this card without paying the cost.\"",
                "【進化時】次の相手のターン終了まで、このデジモンとLv.5以下の自分のデジモン1体は「【消滅時】このカードをコストを支払わずに登場できる。」の効果を得る。",
                "【進化時】在下一個對方回合結束前，此數碼寶貝和我方1隻Lv.5以下的數碼寶貝獲得「【消滅時】此卡片不需耗費消耗值即可登場。」的效果。",
                "【进化时】直到下个对方的回合结束为止，此数码宝贝和我方1只等级不高于Lv.5的数码宝贝获得“【消灭时】可以不支付费用登场此卡牌。”效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "granted-1",
            registrations: &[1],
            section: EffectSection::Granted,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play this card without paying the cost.",
                "【消滅時】このカードをコストを支払わずに登場できる。",
                "【消滅時】此卡片不需耗費消耗值即可登場。",
                "【消灭时】可以不支付费用登场此卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving_grant(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Granted,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| granted_on_deletion_play(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    // A Lv.4 grantee that will be deleted the same turn.
    static WEAK4: CardDef = CardDef {
        number: "T-W4",
        name: "Weak4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving] grants the [On Deletion] box; a granted Lv.4 that is then deleted in battle
    // replays itself from the trash for free (proving the grant + granted body).
    #[test]
    fn grant_then_deleted_grantee_replays_from_trash() {
        static STRONG: CardDef = CardDef {
            number: "T-STR",
            name: "Strongmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SRC5, &WEAK4, &FILLER, &STRONG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC5"], false)); // Cherubimon digivolve source
        g.players[0].battle.push(inst(2, &["T-W4"], false)); // the Lv.4 grantee (attacks + dies)
        g.players[0].hand = vec!["EX4-059".into()];
        g.players[0].deck = vec!["T-FILL".into(); 2]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-STR"], true)); // a suspended 9000 wall
        let mut e = Engine::new(g, &reg);
        // Digivolve into Cherubimon → [When Digivolving] grants the box (pick the Lv.4 grantee).
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                // A MONO-green Lv.5 source takes the printed green line alone (the
                // 2-color SDC refuses it), so no cost pick is raised here any more.
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        // The Lv.4 attacks the 9000 wall and dies → granted [On Deletion] replays it for free.
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    let prompt = &e.decision().unwrap().prompt;
                    assert_eq!(prompt.source.as_deref(), Some("T-W4"));
                    assert_eq!(prompt.cause.as_deref(), Some("EX4-059"));
                    assert!(prompt.cause_granted);
                    assert_eq!(prompt.effect_ref.as_ref().unwrap().card, "EX4-059");
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-W4".to_string()]),
            "the granted Lv.4 replayed itself from the trash for free"
        );
        assert!(!c.players[0].trash.iter().any(|x| x == "T-W4"));
    }

    // ── : "[Digivolve] 3 from Lv.5 2-color w/green" ──────────────────────────────────────

    static MONO_PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_PURPLE5: CardDef = CardDef {
        number: "T-GP5",
        name: "Greenpurplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED_BLUE5: CardDef = CardDef {
        number: "T-RB5",
        name: "Redbluefive",
        card_type: CardType::Digimon,
        colors: &[Color::Red, Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_PURPLE_RED5: CardDef = CardDef {
        number: "T-GPR5",
        name: "Threecolourfive",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple, Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static GREEN_PURPLE4: CardDef = CardDef {
        number: "T-GP4",
        name: "Greenpurplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_PURPLE6: CardDef = CardDef {
        number: "T-GP6",
        name: "Greenpurplesix",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    // Q1728's shape: PRINTED mono-green, an effect treats it as purple too.
    fn also_purple(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Purple)]
    }
    static GREEN_ALSO_PURPLE5: CardDef = CardDef {
        number: "T-G5P",
        name: "Greenalsopurplefive",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_purple),
        }],
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of EX4-059 from hand onto a battle-area source whose top is
    /// `source`. Returns the memory the engine charged — the SDC line is the only cost-3 line and
    /// the printed lines cost 4, so the number says which line was taken — or `None` when no line
    /// accepts the source (the action is not even legal). With two distinct costs offered the
    /// script takes the cheapest, as a player would. The source is the only Digimon, so the
    /// `[When Digivolving]` grant finds no second Lv.≤5 target and asks nothing.
    fn memory_paid_from(source: &'static CardDef) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[source.number], false));
        g.players[0].hand = vec!["EX4-059".into()];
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
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "EX4-059")),
            "the digivolve completed: EX4-059 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The bug this spec fixes: the line used to be a plain "green Lv.5", so a MONO-green source was
    // sold the cost-3 SDC. Revert to that line and this reads Some(3).
    #[test]
    fn sdc_refuses_a_mono_green_source() {
        assert_eq!(
            memory_paid_from(&SRC5),
            Some(4),
            "mono-green Lv.5: only the printed green line (4) — the 2-color SDC is not offered"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_source_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_PURPLE5),
            Some(3),
            "green+purple Lv.5: the SDC (3) is offered beside the printed lines (4)"
        );
    }

    #[test]
    fn sdc_refuses_two_colours_without_green() {
        assert_eq!(
            memory_paid_from(&RED_BLUE5),
            None,
            "red+blue Lv.5: neither the SDC nor a printed line accepts it"
        );
    }

    // Q1728 (BT8-040): a colour an effect added makes the Digimon "treated as having two colors".
    #[test]
    fn sdc_counts_a_colour_an_effect_added() {
        assert_eq!(
            memory_paid_from(&GREEN_ALSO_PURPLE5),
            Some(3),
            "printed mono-green + AddColor(Purple) Lv.5 is a 2-color source with green"
        );
    }

    // "2-color" is exactly two: BT12-090 Q2226 refuses a 3-color Digimon that contains the pair
    // ("No, you can't"), so Q1729's three-colour state is refused here.
    #[test]
    fn sdc_refuses_three_colours_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_PURPLE_RED5),
            Some(4),
            "green+purple+red Lv.5: printed lines only (4), the SDC is not offered"
        );
    }

    #[test]
    fn sdc_refuses_the_wrong_level() {
        assert_eq!(memory_paid_from(&GREEN_PURPLE4), None, "Lv.4");
        assert_eq!(memory_paid_from(&GREEN_PURPLE6), None, "Lv.6");
    }

    // The printed requirement circles are untouched by the move.
    #[test]
    fn printed_purple_line_unchanged() {
        assert_eq!(
            memory_paid_from(&MONO_PURPLE5),
            Some(4),
            "mono-purple Lv.5: the printed purple line (4)"
        );
    }
}
