//! EX4-057 Antylamon（アンティラモン） — Digimon / Purple·Green / Lv.5 / DP 8000 / play 8 / Ultimate / Virus /
//!   [Holy Beast].
//! Digivolve: Purple/Green Lv.4: Cost 4. [Special Digivolution Condition] [Digivolve] 3 from Lv.4
//!   2-color w/green.
//! [Effect]
//!   ＜Alliance＞ (When this Digimon attacks, by suspending 1 of your other Digimon, this Digimon adds
//!     the suspended Digimon's DP and gains ＜Security Attack +1＞ for the attack.)
//!   [End of Attack] You may play 1 green level 3 Digimon card from your trash without paying the cost.
//! [Inherited]
//!   [End of Attack][Once Per Turn] If you have another suspended Digimon in play, return 1 green
//!     Digimon card from your trash to your hand.
//! [Security] (none)
//! (no official Q&A)
//!
//! - inherited `[End of Attack][OPT]`: if another suspended Digimon is in play, return 1 green Digimon
//!   card from the trash to hand (mandatory when a candidate exists).
//!
//! References: Q1728, Q2226, §4-24.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex4_057::PLAY_GATE;
use crate::decision::prompt::catalog::ex4_057::RETURN_PICK;

/// A green level-3 Digimon card (the `[End of Attack]` trash-play candidate).
fn green_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Green)
        && d.printed_level().equal_to(3)
}

/// A green Digimon card (the inherited return candidate).
fn green_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon && d.printed_colors().contains(&Color::Green)
}

fn end_of_attack_play_green_lv3(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], green_lv3_digimon, &PLAY_GATE)
}

fn inherited_end_of_attack_return_green(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "If you have another suspended Digimon in play".
    if ctx
        .all_digimons(Filter::your_digimon().suspended(true).exclude(Some(me)))
        .is_empty()
    {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    let cands: Vec<(usize, CardId)> = ctx
        .game
        .trash(p)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(green_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
    let Some(&pos) = ctx
        .pick_from_cards_prompt(opts, 1, 1, &RETURN_PICK)?
        .first()
    else {
        return Ok(Outcome::Nothing);
    };
    let Some((idx, _)) = cands.get(pos) else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::MoveToHand {
        player: p,
        zone: CardZone::Trash,
        indices: vec![*idx],
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "EX4-057",
    name: "アンティラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Green],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Green],
            level: Some(4),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
    ],
    // [Special Digivolution Condition] Lv.4 2-color w/green: Cost 3 — the colour half asks the
    // source AS IT STANDS (printed ∪ AddColor), which a `DigivolveReq` cannot.
    conditional_digivolve_from: &[ConditionalDigivolveFrom {
        from_pred: Some(|d| d.is_level(4) && source_is_two_colour_with_green(d)),
        cost: 3,
        ..ConditionalDigivolveFrom::CONDITION
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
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
                "[End of Attack] You may play 1 green level 3 Digimon card from your trash without paying the cost.",
                "【アタック終了時】自分のトラッシュから、緑のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊結束時】從我方廢卡區中，1張綠色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击结束时】可以从我方的废弃区中，不支付费用登场1张Lv.3的绿色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Attack][Once Per Turn]",
                "【アタック終了時】[ターンに1回]",
                "【攻擊結束時】［每回合1次］",
                "【攻击结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Attack][Once Per Turn] If you have another suspended Digimon in play, return 1 green Digimon card from your trash to your hand.",
                "【アタック終了時】[ターンに1回]他のレスト状態の自分のデジモンがいるなら、自分のトラッシュから緑のデジモンカード1枚を手札に戻す。",
                "【攻擊結束時】［每回合1次］若場上存在我方其他休息狀態的數碼寶貝，從我方廢卡區中，將1張綠色數碼寶貝卡放回手牌。",
                "【攻击结束时】[每回合1次]若我方场上存在其它处于休息状态的数码宝贝，则从我方的废弃区中将1张绿色数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| end_of_attack_play_green_lv3(ctx),
            },
        ),
        Effect::new(
            When::EndOfAttack,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_end_of_attack_return_green(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static GREEN3: CardDef = CardDef {
        number: "T-G3",
        name: "Green3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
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
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [End of Attack]: after Antylamon attacks, play a green Lv.3 Digimon from the trash for free.
    #[test]
    fn end_of_attack_plays_green_lv3_from_trash() {
        let reg = Registry::new(vec![&CARD, &GREEN3, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        let mut atk = inst(1, &["EX4-057"], false);
        atk.entered_turn = 1; // may attack
        g.players[0].battle.push(atk);
        g.players[0].trash = vec!["T-G3".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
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
                .any(|i| i.stack() == vec!["T-G3".to_string()]),
            "the green Lv.3 was played from trash"
        );
    }

    // Inherited [End of Attack][OPT]: with another suspended Digimon, return a green Digimon from trash.
    #[test]
    fn inherited_returns_green_from_trash_with_suspended() {
        let reg = Registry::new(vec![&CARD, &GREEN4, &OTHER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 20;
        // The carrier: a Digimon with Antylamon buried (an inherited box source), the attacker.
        let mut atk = inst(1, &["EX4-057", "T-OTH"], false);
        atk.entered_turn = 1;
        g.players[0].battle.push(atk);
        g.players[0].battle.push(inst(2, &["T-OTH"], true)); // another SUSPENDED Digimon
        g.players[0].trash = vec!["T-G4".into()];
        g.players[1].security = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-G4"),
            "the inherited box returned the green Digimon from trash to hand"
        );
    }

    // ── : "[Digivolve] 3 from Lv.4 2-color w/green" ──────────────────────────────────────

    static MONO_PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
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
    static GREEN_PURPLE_RED4: CardDef = CardDef {
        number: "T-GPR4",
        name: "Threecolourfour",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple, Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static GREEN_PURPLE3: CardDef = CardDef {
        number: "T-GP3",
        name: "Greenpurplethree",
        card_type: CardType::Digimon,
        colors: &[Color::Green, Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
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
    // Q1728's shape: PRINTED mono-green, an effect treats it as purple too.
    fn also_purple(_pctx: &PersistentCtx) -> Vec<Modifier> {
        vec![Modifier::AddColor(Color::Purple)]
    }
    static GREEN_ALSO_PURPLE4: CardDef = CardDef {
        number: "T-G4P",
        name: "Greenalsopurplefour",
        card_type: CardType::Digimon,
        colors: &[Color::Green],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(also_purple),
        }],
        ..CardDef::EMPTY
    };

    /// A real `Action::Digivolve` of EX4-057 from hand onto a battle-area source whose top is
    /// `source`. Returns the memory the engine charged — the SDC line is the only cost-3 line and
    /// the printed lines cost 4, so the number says which line was taken — or `None` when no line
    /// accepts the source (the action is not even legal). With two distinct costs offered the
    /// script takes the cheapest, as a player would.
    fn memory_paid_from(source: &'static CardDef) -> Option<i32> {
        let reg = Registry::new(vec![&CARD, source]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &[source.number], false));
        g.players[0].hand = vec!["EX4-057".into()];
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
                .any(|i| i.iid == 1 && i.stack_top().is_some_and(|t| t == "EX4-057")),
            "the digivolve completed: EX4-057 is the source's new top"
        );
        Some(10 - c.memory)
    }

    // The bug this spec fixes: the line used to be a plain "green Lv.4", so a MONO-green source was
    // sold the cost-3 SDC. Revert to that line and this reads Some(3).
    #[test]
    fn sdc_refuses_a_mono_green_source() {
        assert_eq!(
            memory_paid_from(&GREEN4),
            Some(4),
            "mono-green Lv.4: only the printed green line (4) — the 2-color SDC is not offered"
        );
    }

    #[test]
    fn sdc_accepts_a_two_colour_source_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_PURPLE4),
            Some(3),
            "green+purple Lv.4: the SDC (3) is offered beside the printed lines (4)"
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
            memory_paid_from(&GREEN_ALSO_PURPLE4),
            Some(3),
            "printed mono-green + AddColor(Purple) Lv.4 is a 2-color source with green"
        );
    }

    // "2-color" is exactly two: BT12-090 Q2226 refuses a 3-color Digimon that contains the pair
    // ("No, you can't"), so Q1729's three-colour state is refused here.
    #[test]
    fn sdc_refuses_three_colours_with_green() {
        assert_eq!(
            memory_paid_from(&GREEN_PURPLE_RED4),
            Some(4),
            "green+purple+red Lv.4: printed lines only (4), the SDC is not offered"
        );
    }

    #[test]
    fn sdc_refuses_the_wrong_level() {
        assert_eq!(memory_paid_from(&GREEN_PURPLE3), None, "Lv.3");
        assert_eq!(memory_paid_from(&GREEN_PURPLE5), None, "Lv.5");
    }

    // The printed requirement circles are untouched by the move.
    #[test]
    fn printed_purple_line_unchanged() {
        assert_eq!(
            memory_paid_from(&MONO_PURPLE4),
            Some(4),
            "mono-purple Lv.4: the printed purple line (4)"
        );
    }
}
